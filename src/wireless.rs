//! Batteries of wireless devices (mice, keyboards, headsets) for the dock's Batteries tile, in the spirit of
//! AirBattery on macOS.
//!
//! One background thread reads every source once a minute (two on battery power) and publishes a list with a
//! generation number; the dock compares the number on its refresh tick and redraws the tile only when it moved.
//! Sources:
//!   * 2.4 GHz receivers that speak a vendor protocol over HID. EWEADN (前行者) receivers 089D:062F answer a
//!     33-byte "device info" request (cmd 0x30) with the mouse id, a charging flag and the level. The protocol is
//!     from HeyOkay/HaloBattery (providers/eweadn.py, MIT); Jay's receiver exposes it on the FF02 vendor
//!     collection (33-byte reports), not on FF01:0010 as written there, so any vendor collection with 33-byte
//!     input and output reports on that receiver is used. A sleeping mouse makes the receiver answer cmd 0x02:
//!     the last level is kept and shown as asleep.
//!   * Bluetooth devices whose level Windows already knows (the number Settings › Bluetooth shows): the
//!     DEVPKEY_Bluetooth_Battery property on their BTHENUM / BTHLE nodes, as in iKineticate/BlueGauge
//!     (src/bluetooth/pnp_battery.rs, MIT). Only connected devices are listed.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, Once};
use std::time::{Duration, Instant};

use tiny_skia::{Color, FillRule, GradientStop, LineCap, LinearGradient, Paint, PathBuilder, Pixmap, PixmapPaint, Point, SpreadMode, Stroke, Transform};
use windows::core::{GUID, PCWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::HumanInterfaceDevice::*;
use windows::Win32::Devices::Properties::{DEVPROPKEY, DEVPROPTYPE, DEVPROP_TYPE_BYTE, DEVPROP_TYPE_STRING};
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};

use crate::gfx::{self, Font};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Mouse,
    Keyboard,
    Headset,
    Gamepad,
}

impl Kind {
    /// Segoe Fluent Icons glyph
    fn glyph(self) -> char {
        match self {
            Kind::Mouse => '\u{E962}',
            Kind::Keyboard => '\u{E765}',
            Kind::Headset => '\u{E7F6}',
            Kind::Gamepad => '\u{E7FC}',
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    /// 0..=100
    pub level: u8,
    pub charging: bool,
    /// the device sleeps (or is out of reach): level is the last one read
    pub asleep: bool,
    /// false: never read yet (the mouse slept since MacDock started and nothing was saved): no level to show
    pub known: bool,
}

impl Device {
    /// "96%", "96% · charging", "96% · asleep"
    pub fn status(&self) -> String {
        if !self.known {
            return crate::i18n::t("asleep").to_string();
        }
        let mut s = format!("{}%", self.level);
        if self.charging {
            s.push_str(" · ");
            s.push_str(crate::i18n::t("charging"));
        } else if self.asleep {
            s.push_str(" · ");
            s.push_str(crate::i18n::t("asleep"));
        }
        s
    }
}

static DEVICES: Mutex<Vec<Device>> = Mutex::new(Vec::new());
static GEN: AtomicU64 = AtomicU64::new(0);
static WANTED: AtomicBool = AtomicBool::new(false);
static START: Once = Once::new();

/// Read in the background while the dock shows the tile; the thread starts on the first call.
pub fn want(on: bool) {
    WANTED.store(on, Ordering::Relaxed);
    if on {
        START.call_once(|| {
            let _ = std::thread::Builder::new().name("wireless".into()).spawn(worker);
        });
    }
}

/// The devices found at the last read and a number that changes whenever the list does.
pub fn devices() -> (Vec<Device>, u64) {
    let d = DEVICES.lock().map(|d| d.clone()).unwrap_or_default();
    (d, GEN.load(Ordering::Relaxed))
}

fn on_battery() -> bool {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.ACLineStatus == 0
}

fn worker() {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
    }
    let mut eweadn = Eweadn::default();
    let mut last_read: Option<Instant> = None;
    loop {
        if !WANTED.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        let period = if on_battery() { 120 } else { 60 };
        // a mouse that slept at the last read is asked again sooner, so the tile wakes with it
        let asleep = DEVICES.lock().map(|d| d.iter().any(|x| x.asleep)).unwrap_or(false);
        let due = last_read.map_or(true, |t| t.elapsed() >= Duration::from_secs(if asleep { 20 } else { period }));
        if due {
            last_read = Some(Instant::now());
            let mut found = eweadn.read();
            found.extend(bluetooth());
            found.sort_by(|a, b| (a.kind as u8, &a.name).cmp(&(b.kind as u8, &b.name)));
            if let Ok(mut d) = DEVICES.lock() {
                if *d != found {
                    *d = found;
                    GEN.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

// ------------------------------------------------------------------ HID plumbing

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Paths of the present HID collections whose path contains `needle` (lower case, e.g. "vid_089d&pid_062f").
fn hid_paths(needle: &str) -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let guid = HidD_GetHidGuid();
        let Ok(set) = SetupDiGetClassDevsW(Some(&guid), PCWSTR::null(), HWND::default(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE) else { return out };
        for i in 0.. {
            let mut ifd = SP_DEVICE_INTERFACE_DATA { cbSize: std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32, ..Default::default() };
            if SetupDiEnumDeviceInterfaces(set, None, &guid, i, &mut ifd).is_err() {
                break;
            }
            let mut need = 0u32;
            let _ = SetupDiGetDeviceInterfaceDetailW(set, &ifd, None, 0, Some(&mut need), None);
            if need < 8 {
                continue;
            }
            let mut buf = vec![0u64; (need as usize).div_ceil(8)];
            let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            (*detail).cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            if SetupDiGetDeviceInterfaceDetailW(set, &ifd, Some(detail), need, None, None).is_err() {
                continue;
            }
            let p = std::ptr::addr_of!((*detail).DevicePath) as *const u16;
            let len = (0..).take_while(|&k| *p.add(k) != 0).count();
            let path = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
            if path.to_lowercase().contains(needle) {
                out.push(path);
            }
        }
        let _ = SetupDiDestroyDeviceInfoList(set);
    }
    out
}

struct Hid(HANDLE);

impl Drop for Hid {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

impl Hid {
    fn open(path: &str) -> Option<Hid> {
        let w = wide(path);
        let h = unsafe {
            CreateFileW(
                PCWSTR(w.as_ptr()),
                (GENERIC_READ | GENERIC_WRITE).0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                HANDLE::default(),
            )
        }
        .ok()?;
        Some(Hid(h))
    }

    /// (usage page, input report bytes, output report bytes), report id included
    fn caps(&self) -> Option<(u16, u16, u16)> {
        unsafe {
            let mut pp = PHIDP_PREPARSED_DATA::default();
            if !HidD_GetPreparsedData(self.0, &mut pp).as_bool() {
                return None;
            }
            let mut c = HIDP_CAPS::default();
            let st = HidP_GetCaps(pp, &mut c);
            let _ = HidD_FreePreparsedData(pp);
            (st == HIDP_STATUS_SUCCESS).then_some((c.UsagePage, c.InputReportByteLength, c.OutputReportByteLength))
        }
    }

    /// One overlapped read or write, abandoned after `ms`.
    fn io(&self, buf: &mut [u8], write: bool, ms: u32) -> Option<usize> {
        unsafe {
            let ev = CreateEventW(None, true, false, PCWSTR::null()).ok()?;
            let mut ov = OVERLAPPED { hEvent: ev, ..Default::default() };
            let started = if write {
                WriteFile(self.0, Some(buf), None, Some(&mut ov))
            } else {
                ReadFile(self.0, Some(buf), None, Some(&mut ov))
            };
            let pending = match started {
                Ok(()) => true,
                Err(e) => e.code() == ERROR_IO_PENDING.to_hresult(),
            };
            let mut n = 0u32;
            let done = pending && (WaitForSingleObject(ev, ms) == WAIT_OBJECT_0) && GetOverlappedResult(self.0, &ov, &mut n, false).is_ok();
            if !done {
                let _ = CancelIoEx(self.0, Some(&ov));
                let _ = GetOverlappedResult(self.0, &ov, &mut n, true);
            }
            let _ = CloseHandle(ev);
            done.then_some(n as usize)
        }
    }
}

// ------------------------------------------------------------------ EWEADN receivers

const EWEADN_NEEDLE: &str = "vid_089d&pid_062f";
const CMD_INFO: u8 = 0x30;
const CMD_ASLEEP: u8 = 0x02;

struct Eweadn {
    /// the vendor collection that answered last time
    path: Option<String>,
    last: Option<Device>,
}

impl Default for Eweadn {
    fn default() -> Eweadn {
        Eweadn { path: None, last: load_last() }
    }
}

/// The last level read, kept across restarts: a sleeping mouse still shows where it was.
fn last_path() -> String {
    format!("{}\\MacDock\\batteries.json", std::env::var("LOCALAPPDATA").unwrap_or_default())
}

fn load_last() -> Option<Device> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(last_path()).ok()?).ok()?;
    let id = v["Id"].as_str()?.to_string();
    let level = v["Level"].as_u64().filter(|l| *l <= 100)? as u8;
    Some(Device { id, name: v["Name"].as_str()?.to_string(), kind: Kind::Mouse, level, charging: false, asleep: true, known: true })
}

fn save_last(d: &Device) {
    let v = serde_json::json!({ "Id": d.id, "Name": d.name, "Level": d.level });
    let _ = std::fs::create_dir_all(format!("{}\\MacDock", std::env::var("LOCALAPPDATA").unwrap_or_default()));
    let _ = std::fs::write(last_path(), v.to_string());
}

/// The 33-byte request: report id 0, the command, zeros, and sum(bytes 5..=31) as the last byte.
fn eweadn_request(cmd: u8) -> [u8; 33] {
    let mut f = [0u8; 33];
    f[1] = cmd;
    f[32] = f[5..32].iter().fold(0u8, |a, b| a.wrapping_add(*b));
    f
}

enum Answer {
    Info { id: String, charging: bool, level: u8 },
    Asleep,
}

/// `r` is a report as ReadFile hands it over: report id 0 first.
fn eweadn_parse(r: &[u8]) -> Option<Answer> {
    let r = r.get(1..)?;
    if r.len() < 15 {
        return None;
    }
    if r[0] == CMD_INFO && r[1] == CMD_ASLEEP || r[0] == CMD_ASLEEP {
        return Some(Answer::Asleep);
    }
    if r[0] != CMD_INFO || r[1] != 0 || r[13] > 100 {
        return None;
    }
    let id: String = r[4..8].iter().filter(|b| (32..127).contains(*b)).map(|&b| b as char).collect();
    Some(Answer::Info { id: id.trim().to_string(), charging: r[12] != 0, level: r[13] })
}

fn eweadn_name(id: &str) -> String {
    match id {
        "M156" => "EWEADN S9".into(),
        "M302" => "EWEADN H2".into(),
        "" => "EWEADN mouse".into(),
        _ => format!("EWEADN {id}"),
    }
}

impl Eweadn {
    fn ask(path: &str) -> Option<Answer> {
        let h = Hid::open(path)?;
        let (page, inp, out) = h.caps()?;
        if page < 0xFF00 || inp != 33 || out != 33 {
            return None;
        }
        for _ in 0..3 {
            let mut req = eweadn_request(CMD_INFO);
            h.io(&mut req, true, 300)?;
            let t = Instant::now();
            while t.elapsed() < Duration::from_millis(400) {
                let mut buf = [0u8; 33];
                let Some(n) = h.io(&mut buf, false, 150) else { break };
                match eweadn_parse(&buf[..n]) {
                    Some(Answer::Asleep) => return Some(Answer::Asleep),
                    Some(a) => return Some(a),
                    None => {} // a pushed status report or another answer: keep reading
                }
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        None
    }

    fn read(&mut self) -> Vec<Device> {
        let paths = hid_paths(EWEADN_NEEDLE);
        if paths.is_empty() {
            self.path = None;
            self.last = None;
            return Vec::new();
        }
        // the collection that answered before first, then the others
        let mut order: Vec<&String> = paths.iter().filter(|p| Some(*p) == self.path.as_ref()).collect();
        order.extend(paths.iter().filter(|p| Some(*p) != self.path.as_ref()));
        for p in order {
            match Self::ask(p) {
                Some(Answer::Info { id, charging, level }) => {
                    self.path = Some(p.clone());
                    let d = Device { id: format!("eweadn:{id}"), name: eweadn_name(&id), kind: Kind::Mouse, level, charging, asleep: false, known: true };
                    if self.last.as_ref().map(|l| (&l.id, l.level)) != Some((&d.id, d.level)) {
                        save_last(&d);
                    }
                    self.last = Some(d.clone());
                    return vec![d];
                }
                Some(Answer::Asleep) => {
                    self.path = Some(p.clone());
                    break;
                }
                None => {}
            }
        }
        // asleep or silent: the last level, greyed (or just the mouse, when no level was ever read)
        let d = self.last.clone().unwrap_or_else(|| Device {
            id: "eweadn:".into(), name: eweadn_name(""), kind: Kind::Mouse, level: 0, charging: false, asleep: true, known: false,
        });
        vec![Device { asleep: true, charging: false, ..d }]
    }
}

// ------------------------------------------------------------------ Bluetooth (what Windows already knows)

const DEVPKEY_BLUETOOTH_BATTERY: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x104EA319_6EE2_4701_BD47_8DDBF425BBE5), pid: 2 };
const DEVPKEY_BLUETOOTH_ADDRESS: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x2BD67D8B_8BEB_48D5_87E0_6CDA3428040A), pid: 1 };
/// DEVPKEY_Device_FriendlyName
const DEVPKEY_FRIENDLY_NAME: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0xA45C254E_DF1C_4EFD_8020_67D146A850E0), pid: 14 };

fn prop(set: HDEVINFO, info: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<(DEVPROPTYPE, Vec<u8>)> {
    unsafe {
        let mut t = DEVPROPTYPE(0);
        let mut need = 0u32;
        let _ = SetupDiGetDevicePropertyW(set, info, key, &mut t, None, Some(&mut need), 0);
        if need == 0 || need > 4096 {
            return None;
        }
        let mut buf = vec![0u8; need as usize];
        SetupDiGetDevicePropertyW(set, info, key, &mut t, Some(&mut buf), None, 0).ok()?;
        Some((t, buf))
    }
}

fn prop_str(set: HDEVINFO, info: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<String> {
    let (t, b) = prop(set, info, key)?;
    if t != DEVPROP_TYPE_STRING {
        return None;
    }
    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
    Some(String::from_utf16_lossy(&u))
}

fn instance_id(set: HDEVINFO, info: &SP_DEVINFO_DATA) -> Option<String> {
    let mut buf = [0u16; 512];
    let mut need = 0u32;
    unsafe { SetupDiGetDeviceInstanceIdW(set, info, Some(&mut buf), Some(&mut need)) }.ok()?;
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// "Jabra Elite Hands-Free AG" → "Jabra Elite"
fn clean_bt_name(s: &str) -> String {
    let mut s = s.trim().to_string();
    for suffix in [" Hands-Free AG Audio", " Hands-Free AG", " Hands-Free", " Stereo", " Avrcp Transport", " Headset"] {
        if s.len() > suffix.len() && s.ends_with(suffix) {
            s.truncate(s.len() - suffix.len());
        }
    }
    s
}

fn bt_kind(name: &str) -> Kind {
    let n = name.to_lowercase();
    if ["mouse", "mx master", "mx anywhere", "trackpad"].iter().any(|k| n.contains(k)) {
        Kind::Mouse
    } else if n.contains("keyboard") || n.contains("keys") {
        Kind::Keyboard
    } else if ["controller", "gamepad", "xbox", "dualsense", "dualshock", "joy-con", "8bitdo"].iter().any(|k| n.contains(k)) {
        Kind::Gamepad
    } else {
        Kind::Headset
    }
}

fn bt_connected(addr: u64) -> Option<(bool, String)> {
    use windows::Devices::Bluetooth::{BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice};
    if let Ok(d) = BluetoothDevice::FromBluetoothAddressAsync(addr).and_then(|op| op.get()) {
        let on = d.ConnectionStatus().is_ok_and(|s| s == BluetoothConnectionStatus::Connected);
        return Some((on, d.Name().map(|n| n.to_string()).unwrap_or_default()));
    }
    if let Ok(d) = BluetoothLEDevice::FromBluetoothAddressAsync(addr).and_then(|op| op.get()) {
        let on = d.ConnectionStatus().is_ok_and(|s| s == BluetoothConnectionStatus::Connected);
        return Some((on, d.Name().map(|n| n.to_string()).unwrap_or_default()));
    }
    None
}

fn bluetooth() -> Vec<Device> {
    let mut out: Vec<Device> = Vec::new();
    unsafe {
        let Ok(set) = SetupDiGetClassDevsW(None, PCWSTR::null(), HWND::default(), DIGCF_PRESENT | DIGCF_ALLCLASSES) else { return out };
        for i in 0.. {
            let mut info = SP_DEVINFO_DATA { cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32, ..Default::default() };
            if SetupDiEnumDeviceInfo(set, i, &mut info).is_err() {
                break;
            }
            let Some(iid) = instance_id(set, &info) else { continue };
            let up = iid.to_uppercase();
            if !up.starts_with("BTHENUM\\") && !up.starts_with("BTHLE\\") && !up.starts_with("BTHLEDEVICE\\") {
                continue;
            }
            let Some((t, b)) = prop(set, &info, &DEVPKEY_BLUETOOTH_BATTERY) else { continue };
            if t != DEVPROP_TYPE_BYTE || b.is_empty() || b[0] > 100 {
                continue;
            }
            let Some(addr) = prop_str(set, &info, &DEVPKEY_BLUETOOTH_ADDRESS).and_then(|a| u64::from_str_radix(a.trim(), 16).ok()) else { continue };
            let id = format!("bt:{addr:012x}");
            if out.iter().any(|d| d.id == id) {
                continue;
            }
            let Some((connected, bt_name)) = bt_connected(addr) else { continue };
            if !connected {
                continue;
            }
            let name = if bt_name.trim().is_empty() {
                prop_str(set, &info, &DEVPKEY_FRIENDLY_NAME).map(|n| clean_bt_name(&n)).unwrap_or_else(|| "Bluetooth device".into())
            } else {
                bt_name.trim().to_string()
            };
            out.push(Device { id, kind: bt_kind(&name), name, level: b[0], charging: false, asleep: false, known: true });
        }
        let _ = SetupDiDestroyDeviceInfoList(set);
    }
    out
}

// ------------------------------------------------------------------ the dock tile

type Rgb = (u8, u8, u8);

fn col(c: Rgb, a: u8) -> Color {
    // surfaces are BGRA
    Color::from_rgba8(c.2, c.1, c.0, a)
}

fn paint(c: Rgb, a: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(col(c, a));
    p.anti_alias = true;
    p
}

/// The ring's colour: green, orange at 20% or less, red at 10% or less; grey while asleep.
pub fn level_rgb(d: &Device) -> (Rgb, u8) {
    if d.asleep {
        ((0xFF, 0xFF, 0xFF), 0x8C)
    } else if d.charging || d.level > 20 {
        ((0x30, 0xD1, 0x58), 0xFF)
    } else if d.level > 10 {
        ((0xFF, 0x9F, 0x0A), 0xFF)
    } else {
        ((0xFF, 0x45, 0x3A), 0xFF)
    }
}

fn arc(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, from: f32, to: f32, width: f32, p: &Paint) {
    let steps = (((to - from).abs() / std::f32::consts::TAU) * 96.0).ceil().max(2.0) as i32;
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let a = from + (to - from) * i as f32 / steps as f32;
        let (x, y) = (cx + a.sin() * r, cy - a.cos() * r);
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    if let Some(path) = pb.finish() {
        pm.stroke_path(&path, p, &Stroke { width, line_cap: LineCap::Round, ..Default::default() }, Transform::identity(), None);
    }
}

fn glyph(pm: &mut Pixmap, g: char, px: f32, c: Rgb, a: u8, cx: f32, cy: f32) {
    let f = Font { face: gfx::ICONS, px: px.round().max(1.0) as i32, weight: 400 };
    let Some(t) = gfx::text_ex(&g.to_string(), f, c) else { return };
    let p = PixmapPaint { opacity: a as f32 / 255.0, ..Default::default() };
    let (x, y) = (cx - t.width() as f32 / 2.0, cy - t.height() as f32 / 2.0);
    pm.draw_pixmap(x.round() as i32, y.round() as i32, t.as_ref(), &p, Transform::identity(), None);
}

/// How many icon widths the Batteries widget takes: one device = ring + big number, more = one row each.
pub fn card_wide(n: usize) -> f64 {
    if n <= 1 { 2.6 } else { 3.6 }
}

fn text_px(s: &str, px: f32, weight: i32) -> Font {
    let _ = s;
    Font { face: gfx::UI, px: px.round().max(1.0) as i32, weight }
}

/// White text with a soft dark shadow under it, so it reads on light glass too. Anchor 0 left, 2 right; y = centre.
#[allow(clippy::too_many_arguments)]
fn label_at(pm: &mut Pixmap, s: &str, px: f32, weight: i32, a: u8, x: f32, cy: f32, anchor: u8) -> f32 {
    let f = text_px(s, px, weight);
    let Some(t) = gfx::text_ex(s, Font { ..f }, (255, 255, 255)) else { return 0.0 };
    let sh = gfx::text_ex(s, text_px(s, px, weight), (0, 0, 0));
    let w = t.width() as f32;
    let x = if anchor == 2 { x - w } else { x };
    let y = cy - t.height() as f32 / 2.0;
    if let Some(sh) = sh {
        let p = PixmapPaint { opacity: a as f32 / 255.0 * 0.35, ..Default::default() };
        pm.draw_pixmap(x.round() as i32, (y + (px / 14.0).max(1.0)).round() as i32, sh.as_ref(), &p, Transform::identity(), None);
    }
    let p = PixmapPaint { opacity: a as f32 / 255.0, ..Default::default() };
    pm.draw_pixmap(x.round() as i32, y.round() as i32, t.as_ref(), &p, Transform::identity(), None);
    w
}

/// `s` cut with an ellipsis to fit `max_w` px.
fn fit(s: &str, px: f32, weight: i32, max_w: f32) -> String {
    if gfx::measure(s, text_px(s, px, weight)).0 as f32 <= max_w {
        return s.to_string();
    }
    let mut cs: Vec<char> = s.chars().collect();
    while !cs.is_empty() {
        cs.pop();
        let t: String = cs.iter().collect::<String>() + "…";
        if gfx::measure(&t, text_px(&t, px, weight)).0 as f32 <= max_w {
            return t;
        }
    }
    String::new()
}

fn pct_text(d: &Device) -> String {
    if d.known { format!("{}%", d.level) } else { "–".into() }
}

/// The Batteries dock widget, `px` tall and card_wide(n) icon widths long, in MacDock's own Liquid Glass: a light
/// frosted chip with a top-lit rim. One device: its battery ring with the device glyph, then the name over a big
/// percentage. Several (up to three): one row each, glyph, name, a level bar and the percentage.
pub fn card(px: u32, devs: &[Device]) -> Option<Pixmap> {
    let s = px as f32;
    let wpx = (s * card_wide(devs.len()) as f32).round() as u32;
    let wf = wpx as f32;
    let mut pm = Pixmap::new(wpx, px)?;
    let inset = s * 0.02;
    let body = gfx::rrect(inset, inset, wf - 2.0 * inset, s - 2.0 * inset, s * 0.26)?;
    pm.fill_path(&body, &paint((0x10, 0x14, 0x1C), 0x26), FillRule::Winding, Transform::identity(), None);
    let mut veil = Paint::default();
    veil.anti_alias = true;
    veil.shader = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(0.0, s),
        vec![GradientStop::new(0.0, col((255, 255, 255), 0x5A)), GradientStop::new(0.55, col((255, 255, 255), 0x26)), GradientStop::new(1.0, col((255, 255, 255), 0x34))],
        SpreadMode::Pad,
        Transform::identity(),
    )?;
    pm.fill_path(&body, &veil, FillRule::Winding, Transform::identity(), None);
    let mut rim = Paint::default();
    rim.anti_alias = true;
    rim.shader = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(0.0, s),
        vec![GradientStop::new(0.0, col((255, 255, 255), 0xE0)), GradientStop::new(0.4, col((255, 255, 255), 0x30)), GradientStop::new(1.0, col((255, 255, 255), 0x70))],
        SpreadMode::Pad,
        Transform::identity(),
    )?;
    pm.stroke_path(&body, &rim, &Stroke { width: (s / 48.0).max(1.0), ..Default::default() }, Transform::identity(), None);

    let pad = s * 0.14;
    match devs {
        [] => {
            glyph(&mut pm, '\u{E83F}', s * 0.42, (255, 255, 255), 0xD0, s / 2.0, s / 2.0);
        }
        [d] => {
            // ring with the glyph on the left, name and big number on the right
            let rr = s * 0.31;
            let (cx, cy) = (pad + rr, s / 2.0);
            let w = rr * 0.22;
            let track = PathBuilder::from_circle(cx, cy, rr)?;
            pm.stroke_path(&track, &paint((255, 255, 255), 0x48), &Stroke { width: w, ..Default::default() }, Transform::identity(), None);
            let (c, a) = level_rgb(d);
            let v = if d.known { (d.level as f32 / 100.0).clamp(0.0, 1.0) } else { 0.0 };
            if v > 0.0 {
                arc(&mut pm, cx, cy, rr, 0.0, v * std::f32::consts::TAU, w, &paint(c, a));
            }
            glyph(&mut pm, d.kind.glyph(), rr * 1.0, (255, 255, 255), if d.asleep { 0x90 } else { 0xF2 }, cx, cy);
            if d.charging {
                glyph(&mut pm, '\u{E945}', rr * 0.55, (0x30, 0xD1, 0x58), 0xFF, cx, cy - rr);
            }
            let x0 = cx + rr + s * 0.13;
            let max_w = wf - x0 - pad;
            let name = fit(&d.name, s * 0.2, 600, max_w);
            label_at(&mut pm, &name, s * 0.2, 600, 0xE0, x0, s * 0.31, 0);
            let big = pct_text(d);
            let bw = label_at(&mut pm, &big, s * 0.38, 700, if d.asleep { 0xA8 } else { 0xFF }, x0, s * 0.63, 0);
            if d.asleep {
                label_at(&mut pm, crate::i18n::t("asleep"), s * 0.17, 600, 0xB0, x0 + bw + s * 0.07, s * 0.67, 0);
            }
        }
        _ => {
            let rows: Vec<&Device> = devs.iter().take(3).collect();
            let n = rows.len() as f32;
            let row_h = (s - 2.0 * pad * 0.8) / n.max(2.0);
            let top = (s - row_h * n) / 2.0;
            let fs = (row_h * 0.6).min(s * 0.21);
            let x_glyph = pad + fs * 0.6;
            let x_name = pad + fs * 1.5;
            let pct_w = gfx::measure("100%", text_px("100%", fs, 700)).0 as f32;
            let x_pct = wf - pad;
            let name_w = fs * 7.0;
            let bar_x0 = x_name + name_w + s * 0.06;
            let bar_x1 = x_pct - pct_w - s * 0.1;
            for (i, d) in rows.iter().enumerate() {
                let cy = top + row_h * (i as f32 + 0.5);
                let a = if d.asleep { 0xA8 } else { 0xFF };
                glyph(&mut pm, d.kind.glyph(), fs * 1.05, (255, 255, 255), a, x_glyph, cy);
                let name = fit(&d.name, fs, 600, name_w);
                label_at(&mut pm, &name, fs, 600, a, x_name, cy, 0);
                if bar_x1 > bar_x0 + 4.0 {
                    let bh = (fs * 0.32).max(2.0);
                    let bw = bar_x1 - bar_x0;
                    if let Some(t) = gfx::rrect(bar_x0, cy - bh / 2.0, bw, bh, bh / 2.0) {
                        pm.fill_path(&t, &paint((255, 255, 255), 0x40), FillRule::Winding, Transform::identity(), None);
                    }
                    let v = if d.known { (d.level as f32 / 100.0).clamp(0.0, 1.0) } else { 0.0 };
                    if v > 0.0 {
                        let (c, ca) = level_rgb(d);
                        if let Some(t) = gfx::rrect(bar_x0, cy - bh / 2.0, (bw * v).max(bh), bh, bh / 2.0) {
                            pm.fill_path(&t, &paint(c, ca), FillRule::Winding, Transform::identity(), None);
                        }
                    }
                }
                let pt = if d.charging { format!("⚡{}", pct_text(d)) } else { pct_text(d) };
                label_at(&mut pm, &pt, fs, 700, a, x_pct, cy, 2);
            }
        }
    }
    Some(pm)
}

/// The hover label: "EWEADN M300 · 96%" for one device, "Batteries · M300 96%, …" for several.
pub fn label(devs: &[Device]) -> String {
    match devs {
        [] => crate::i18n::t("Batteries").to_string(),
        [d] => format!("{} · {}", d.name, d.status()),
        _ => format!("{} · {}", crate::i18n::t("Batteries"), devs.iter().map(|d| format!("{} {}", d.name, d.status())).collect::<Vec<_>>().join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_and_answer() {
        let r = eweadn_request(0x30);
        assert_eq!((r[0], r[1], r[32], r.len()), (0, 0x30, 0, 33));
        // Jay's receiver, 2 Dec 2026: M300 at 96%, not charging (report id 0 first, as ReadFile gives it)
        let mut a = vec![0u8];
        a.extend([0x30, 0x00, 0x01, 0x0b, 0x4d, 0x33, 0x30, 0x30, 0x01, 0x12, 0x11, 0xaa, 0x00, 0x60, 0x01]);
        a.resize(33, 0);
        match eweadn_parse(&a) {
            Some(Answer::Info { id, charging, level }) => assert_eq!((id.as_str(), charging, level), ("M300", false, 96)),
            _ => panic!("not parsed"),
        }
        let mut asleep = vec![0u8, 0x30, 0x02];
        asleep.resize(33, 0);
        assert!(matches!(eweadn_parse(&asleep), Some(Answer::Asleep)));
        assert_eq!(eweadn_name("M300"), "EWEADN M300");
        assert_eq!(clean_bt_name("Jabra Elite Hands-Free AG"), "Jabra Elite");
    }

    /// Reads the real devices once and writes the tile to target/batteries.png.
    #[test]
    #[ignore]
    fn batteries_live() {
        let mut e = Eweadn::default();
        let mut d = e.read();
        d.extend(bluetooth());
        println!("{d:#?}");
        let demo = vec![Device { id: "x".into(), name: "Demo".into(), kind: Kind::Mouse, level: 96, charging: false, asleep: false, known: true }];
        for (n, name) in [(1usize, "batteries"), (2, "batteries2"), (3, "batteries4")] {
            let mut v: Vec<Device> = demo.iter().cycle().take(n).cloned().collect();
            v[0].name = "EWEADN M300".into();
            if n > 1 {
                v[1].kind = Kind::Headset;
                v[1].level = 18;
            }
            if n > 2 {
                v[2].kind = Kind::Keyboard;
                v[2].charging = true;
                v[2].level = 55;

            }
            let t = card(96, &v).unwrap();
            gfx::save_png(&format!("target/{name}.png"), t.width(), t.height(), t.data());
        }
    }
}
