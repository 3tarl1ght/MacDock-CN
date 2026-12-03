//! Double-clicking empty desktop wallpaper toggles Show Desktop, like macOS' "click wallpaper to reveal
//! desktop". The low-level hook only observes; the decision (empty area? second click?) happens on a worker
//! thread, so a slow query never stalls the input path.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::OnceLock;

use windows::core::w;
use windows::Win32::Foundation::{BOOL, CloseHandle, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{
    VirtualAllocEx, VirtualFreeEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE,
};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{
    GetCurrentThreadId, OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetDoubleClickTime, VK_CONTROL, VK_MENU, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, EnumWindows, FindWindowExW, GetAncestor, GetClassNameW, GetForegroundWindow,
    GetMessageW, GetShellWindow, GetSystemMetrics, GetWindowLongW, GetWindowRect, GetWindowTextLengthW,
    GetWindowThreadProcessId, IsHungAppWindow, IsIconic, IsWindow, IsWindowVisible, PeekMessageW, PostThreadMessageW,
    SendMessageTimeoutW, SendMessageW, SetForegroundWindow, SetWindowsHookExW, ShowWindowAsync, TranslateMessage,
    UnhookWindowsHookEx, WindowFromPoint, GA_ROOT, GWL_EXSTYLE, HC_ACTION, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE,
    SM_CXDOUBLECLK, SM_CYDOUBLECLK, SMTO_ABORTIFHUNG, SW_MINIMIZE, SW_RESTORE, WH_MOUSE_LL, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_QUIT, WS_EX_TOOLWINDOW,
};

/// LVM_HITTEST (LVM_FIRST + 18): fills LVHITTESTINFO.iItem, -1 when the point is not on an icon.
const LVM_HITTEST: u32 = 0x1012;
/// LVM_GETITEMCOUNT; used when the hit test itself cannot be answered.
const LVM_GETITEMCOUNT: u32 = 0x1004;
/// POINT + flags + iItem + iSubItem + iGroup (+ the Vista cColumns / puColumns tail); 64 bytes is plenty.
const HITTEST_SIZE: usize = 64;
/// offset of LVHITTESTINFO.iItem
const HITTEST_ITEM: usize = 12;

/// The setting is off by default; the hook only exists while it is on.
static ENABLED: AtomicBool = AtomicBool::new(false);
static HOOK_RUNNING: AtomicBool = AtomicBool::new(false);
static HOOK_THREAD: AtomicU32 = AtomicU32::new(0);
static CLICKS: OnceLock<Sender<Click>> = OnceLock::new();

#[derive(Clone, Copy)]
struct Click {
    x: i32,
    y: i32,
    tick: u64,
}

/// Windows the double-click minimized, and what had focus, so the second double-click can put them back.
struct Desk {
    wins: Vec<isize>,
    fg: isize,
}

struct EnumCtx {
    wins: Vec<isize>,
    include_own: bool,
}

thread_local! {
    static DOWN: std::cell::Cell<Option<(i32, i32, u64)>> = std::cell::Cell::new(None);
    static MOVED: std::cell::Cell<bool> = std::cell::Cell::new(false);
}

pub fn set_enabled(on: bool) {
    let was = ENABLED.swap(on, Ordering::Relaxed);
    if on && !was {
        start();
    } else if !on && was {
        stop();
    }
}

fn start() {
    if HOOK_RUNNING.swap(true, Ordering::Relaxed) {
        return;
    }
    CLICKS.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("desktop-click".into())
            .spawn(move || worker(rx));
        tx
    });
    let _ = std::thread::Builder::new().name("desktop-click-hook".into()).spawn(|| unsafe {
        let tid = GetCurrentThreadId();
        HOOK_THREAD.store(tid, Ordering::Relaxed);
        // make sure the thread has a message queue before anyone posts WM_QUIT to it
        let mut msg = MSG::default();
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
        let hook = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(hook_proc),
            HINSTANCE::from(GetModuleHandleW(None).unwrap_or_default()),
            0,
        );
        if let Ok(hook) = hook {
            if !ENABLED.load(Ordering::Relaxed) {
                let _ = UnhookWindowsHookEx(hook);
                HOOK_THREAD.store(0, Ordering::Relaxed);
                HOOK_RUNNING.store(false, Ordering::Relaxed);
                return;
            }
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let _ = UnhookWindowsHookEx(hook);
        }
        HOOK_THREAD.store(0, Ordering::Relaxed);
        HOOK_RUNNING.store(false, Ordering::Relaxed);
    });
}

fn stop() {
    let tid = HOOK_THREAD.load(Ordering::Relaxed);
    if tid != 0 {
        unsafe {
            let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

/// A click is only a candidate when it did not turn into a drag, was short, and no modifier was held.
unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let ms = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        match wparam.0 as u32 {
            WM_LBUTTONDOWN => {
                DOWN.with(|d| d.set(Some((ms.pt.x, ms.pt.y, GetTickCount64()))));
                MOVED.with(|m| m.set(false));
            }
            WM_MOUSEMOVE => {
                if let Some((x, y, _)) = DOWN.with(|d| d.get()) {
                    if (ms.pt.x - x).abs() > 4 || (ms.pt.y - y).abs() > 4 {
                        MOVED.with(|m| m.set(true));
                    }
                }
            }
            WM_LBUTTONUP => {
                let down = DOWN.with(|d| d.replace(None));
                if let Some((x, y, tick)) = down {
                    let now = GetTickCount64();
                    let clean = !MOVED.with(|m| m.get())
                        && now.saturating_sub(tick) <= 450
                        && (ms.pt.x - x).abs() <= 4
                        && (ms.pt.y - y).abs() <= 4;
                    if clean && ENABLED.load(Ordering::Relaxed) && !modifiers_down() {
                        if let Some(tx) = CLICKS.get() {
                            let _ = tx.send(Click { x: ms.pt.x, y: ms.pt.y, tick: now });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

fn modifiers_down() -> bool {
    unsafe {
        [VK_CONTROL, VK_MENU, VK_SHIFT]
            .iter()
            .any(|k| (GetAsyncKeyState(k.0 as i32) as u16 & 0x8000) != 0)
    }
}

fn trace(msg: &str) {
    if std::env::var_os("MACDOCK_DESKTOP_CLICK_LOG").is_none() {
        return;
    }
    use std::io::Write;
    let path = std::env::temp_dir().join("macdock-desktop-click.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{msg}");
    }
}

fn worker(rx: Receiver<Click>) {
    let mut last: Option<Click> = None;
    let mut desk: Option<Desk> = None;
    while let Ok(click) = rx.recv() {
        if !ENABLED.load(Ordering::Relaxed) {
            last = None;
            continue;
        }
        trace(&format!("click {},{}", click.x, click.y));
        if !unsafe { desktop_empty(click.x, click.y) } {
            trace("  not empty desktop");
            last = None;
            continue;
        }
        let double_click_ms = unsafe { GetDoubleClickTime() } as u64;
        let cx = unsafe { GetSystemMetrics(SM_CXDOUBLECLK) } / 2;
        let cy = unsafe { GetSystemMetrics(SM_CYDOUBLECLK) } / 2;
        if let Some(prev) = last {
            if click.tick.saturating_sub(prev.tick) <= double_click_ms
                && (click.x - prev.x).abs() <= cx
                && (click.y - prev.y).abs() <= cy
            {
                match desk.take() {
                    Some(d) => {
                        trace("  double, restoring");
                        unsafe { restore_desktop(&d) };
                    }
                    None => {
                        trace("  double, minimizing");
                        unsafe { crate::genie::show_desktop_animation() };
                        let d = unsafe { minimize_desktop(false) };
                        if !d.wins.is_empty() {
                            desk = Some(d);
                        }
                    }
                }
                last = None;
                continue;
            }
        }
        last = Some(click);
    }
}

/// True when the click landed on desktop wallpaper rather than on an icon or an app window.
unsafe fn desktop_empty(x: i32, y: i32) -> bool {
    // Ask what is under the pointer instead of trusting the foreground window: after Show Desktop the
    // foreground can stay on the app that was active before, while the desktop is what is now on screen.
    let under = WindowFromPoint(POINT { x, y });
    if under.0.is_null() {
        return false;
    }
    let root = GetAncestor(under, GA_ROOT);
    trace(&format!("  root={}", class_name(root)));
    if !matches!(class_name(root).as_str(), "Progman" | "WorkerW") {
        return false;
    }
    let Some(list) = desktop_listview() else { return false };
    if !inside_window(list, POINT { x, y }) {
        return false;
    }
    match icon_at(list, POINT { x, y }) {
        Some(false) => true,
        Some(true) => false,
        None => SendMessageW(list, LVM_GETITEMCOUNT, WPARAM(0), LPARAM(0)).0 == 0,
    }
}

/// The icon list under Progman's SHELLDLL_DefView (or under a WorkerW when Explorer parks it there).
unsafe fn desktop_listview() -> Option<HWND> {
    let progman = GetShellWindow();
    if !progman.0.is_null() {
        if let Some(list) = listview_under(progman) {
            return Some(list);
        }
    }
    let mut after = HWND::default();
    while let Ok(worker) = FindWindowExW(None, after, w!("WorkerW"), None) {
        if let Some(list) = listview_under(worker) {
            return Some(list);
        }
        after = worker;
    }
    None
}

unsafe fn listview_under(parent: HWND) -> Option<HWND> {
    let defview = FindWindowExW(parent, None, w!("SHELLDLL_DefView"), None).ok()?;
    FindWindowExW(defview, None, w!("SysListView32"), None).ok()
}

unsafe fn inside_window(hwnd: HWND, pt: POINT) -> bool {
    let mut rect = RECT::default();
    if GetWindowRect(hwnd, &mut rect).is_err() {
        return false;
    }
    pt.x >= rect.left && pt.x < rect.right && pt.y >= rect.top && pt.y < rect.bottom
}

/// Some(true) = an icon is there, Some(false) = empty wallpaper, None = could not ask.
unsafe fn icon_at(hwnd: HWND, screen: POINT) -> Option<bool> {
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 {
        return None;
    }
    let process = OpenProcess(
        PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_QUERY_INFORMATION,
        false,
        pid,
    )
    .ok()?;
    let remote = VirtualAllocEx(process, None, HITTEST_SIZE, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if remote.is_null() {
        let _ = CloseHandle(process);
        return None;
    }
    let mut pt = screen;
    let _ = ScreenToClient(hwnd, &mut pt);
    let mut result = None;
    if WriteProcessMemory(process, remote, &pt as *const POINT as *const _, std::mem::size_of::<POINT>(), None).is_ok() {
        let mut hit = 0usize;
        let sent = SendMessageTimeoutW(hwnd, LVM_HITTEST, WPARAM(0), LPARAM(remote as isize), SMTO_ABORTIFHUNG, 120, Some(&mut hit));
        let mut item: i32 = -1;
        if sent.0 != 0
            && ReadProcessMemory(process, remote.add(HITTEST_ITEM), &mut item as *mut i32 as *mut _, 4, None).is_ok()
        {
            result = Some(item >= 0);
        }
    }
    let _ = VirtualFreeEx(process, remote, 0, MEM_RELEASE);
    let _ = CloseHandle(process);
    result
}

unsafe fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = GetClassNameW(hwnd, &mut buf) as usize;
    String::from_utf16_lossy(&buf[..n])
}

/// Minimizes every ordinary top-level window that is on screen, which is what Show Desktop looks like, and
/// remembers them. The shell's `ToggleDesktop` (and `Win+D` on this build) only minimizes and does not bring
/// the windows back, so the second double-click restores this list instead of calling the shell again.
unsafe fn minimize_desktop(include_own: bool) -> Desk {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let ctx = &mut *(l.0 as *mut EnumCtx);
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return true.into();
        }
        if IsHungAppWindow(h).as_bool() {
            return true.into(); // GetWindowTextLengthW would wait for it
        }
        if (GetWindowLongW(h, GWL_EXSTYLE) as u32) & WS_EX_TOOLWINDOW.0 != 0 {
            return true.into();
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if (!ctx.include_own && pid == std::process::id()) || GetWindowTextLengthW(h) == 0 {
            return true.into();
        }
        if matches!(class_name(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return true.into();
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
        if cloaked != 0 {
            return true.into(); // a suspended UWP app, not something the user can see
        }
        ctx.wins.push(h.0 as isize);
        true.into()
    }
    let mut ctx = EnumCtx { wins: Vec::new(), include_own };
    let _ = EnumWindows(Some(each), LPARAM(&mut ctx as *mut _ as isize));
    let fg = GetForegroundWindow().0 as isize;
    for &h in &ctx.wins {
        let _ = ShowWindowAsync(HWND(h as *mut _), SW_MINIMIZE);
    }
    trace(&format!("  minimized {}", ctx.wins.len()));
    Desk { wins: ctx.wins, fg }
}

unsafe fn restore_desktop(d: &Desk) {
    crate::genie::show_desktop_animation();
    for &h in &d.wins {
        let hwnd = HWND(h as *mut _);
        if IsWindow(hwnd).as_bool() && IsIconic(hwnd).as_bool() {
            let _ = ShowWindowAsync(hwnd, SW_RESTORE);
        }
    }
    if d.fg != 0 {
        let _ = SetForegroundWindow(HWND(d.fg as *mut _));
    }
    trace(&format!("  restored {}", d.wins.len()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use windows::core::w;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::Graphics::Gdi::UpdateWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, IsIconic, RegisterClassW, ShowWindow, SW_SHOW,
        WINDOW_EX_STYLE, WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE, PM_REMOVE,
    };

    unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        DefWindowProcW(h, m, w, l)
    }

    unsafe fn pump(ms: u64) {
        let end = std::time::Instant::now() + Duration::from_millis(ms);
        let mut msg = MSG::default();
        while std::time::Instant::now() < end {
            while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// cargo test --release toggle_restores -- --ignored --nocapture
    #[test]
    #[ignore]
    fn toggle_restores() {
        unsafe {
            let hinst = GetModuleHandleW(None).unwrap();
            let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hinst.into(), lpszClassName: w!("MacDockToggleTest"), ..Default::default() };
            assert_ne!(RegisterClassW(&wc), 0);
            let h = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("MacDockToggleTest"),
                w!("MacDockToggleTest"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                80,
                80,
                420,
                300,
                None,
                None,
                HINSTANCE(hinst.0),
                None,
            )
            .unwrap();
            let _ = ShowWindow(h, SW_SHOW);
            let _ = UpdateWindow(h);
            std::thread::sleep(Duration::from_millis(400));
            assert!(!IsIconic(h).as_bool());
            let d = minimize_desktop(true);
            pump(1200);
            let first = IsIconic(h).as_bool();
            restore_desktop(&d);
            pump(1200);
            let second = IsIconic(h).as_bool();
            eprintln!("first={first} second={second}");
            let _ = DestroyWindow(h);
            assert!(first, "the test window did not minimize");
            assert!(!second, "restore_desktop did not restore the window");
        }
    }
}