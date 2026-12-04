//! Control Center (port of ControlCenter.cs): connectivity, appearance, power mode, display, sound and now playing.

use std::sync::{Arc, Mutex};

use tiny_skia::Pixmap;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Playback,
};
use windows::Storage::Streams::DataReader;

use crate::fly_wifi::{self, spawn};
use crate::flyout::{white, Cmd, Content, Ui, ACCENT4};
use crate::i18n::t;
use crate::menubar::net;
use crate::sysctl;

const ID_WIFI_DOT: u32 = 1;
const ID_WIFI_TEXT: u32 = 2;
const ID_BT_DOT: u32 = 3;
const ID_BT_TEXT: u32 = 4;
const ID_DARK: u32 = 5;
const ID_POWER_DOT: u32 = 6;
const ID_POWER_TEXT: u32 = 7;
const ID_BRIGHT: u32 = 8;
const ID_VOL: u32 = 9;
const ID_PREV: u32 = 10;
const ID_PLAY: u32 = 11;
const ID_NEXT: u32 = 12;
const ID_VOL_MIXER: u32 = 13;

static MANAGER: Mutex<Option<Manager>> = Mutex::new(None);
/// what the slow reads said last time (Energy Saver ~90 ms, the Wi-Fi name ~30 ms), shown while they run again
static LAST_SAVER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LAST_WIFI: Mutex<String> = Mutex::new(String::new());

pub(crate) fn session() -> Option<Session> {
    let mut m = MANAGER.lock().unwrap();
    if m.is_none() {
        *m = Manager::RequestAsync().and_then(|o| o.get()).ok();
    }
    m.as_ref()?.GetCurrentSession().ok()
}

struct Media {
    title: String,
    artist: String,
    playing: bool,
    art: Option<Arc<Pixmap>>,
}

#[derive(Default)]
struct State {
    wifi_on: bool,
    wifi_sub: String,
    bt: Option<bool>, // None = no radio
    bt_looked: bool,
    brightness: Option<f32>,
    volume: Option<f32>,
    media: Option<Media>,
    /// Energy Saver holding the power mode, once read on the worker
    saver: Option<bool>,
}

/// (pending value, worker running)
type Job<T> = Arc<Mutex<(Option<T>, bool)>>;

pub struct ControlCenter {
    hwnd: isize,
    st: Arc<Mutex<State>>,
    dark: bool,
    power: usize,
    /// Energy Saver holds the system at Efficiency over `power`
    saver: bool,
    /// slider values while dragging (the worker's reads must not fight the mouse)
    drag: Option<(u32, f32)>,
    bright_job: Job<u8>,
    vol_job: Job<f32>,
}

fn wifi_sub(on: bool) -> String {
    if !on {
        return "Off".into();
    }
    match net::current() {
        Some((ssid, _)) => ssid,
        None if net::wired() => "Not connected · using Ethernet".into(),
        None => "Not connected".into(),
    }
}

/// The Wi-Fi line is mostly an SSID, which must be shown as is; only the states we wrote are translated.
fn wifi_state(s: &str) -> String {
    match s {
        "Off" | "Turning on…" | "Not connected" | "Not connected · using Ethernet" => t(s).to_string(),
        _ => s.to_string(),
    }
}

fn read_media(st: &Mutex<State>) {
    let read = || -> Option<Media> {
        let s = session()?;
        let p = s.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
        let title = p.Title().ok()?.to_string();
        if title.is_empty() {
            return None;
        }
        let mut artist = p.Artist().map(|a| a.to_string()).unwrap_or_default();
        let source = s.SourceAppUserModelId().map(|a| a.to_string()).unwrap_or_default();
        if artist.is_empty() {
            artist = crate::shell::friendly_name(None, Some(&source), &source);
        }
        let playing = s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|x| x == Playback::Playing);
        // keep the old art while the song is the same
        let same = st.lock().unwrap().media.as_ref().is_some_and(|m| m.title == title && m.artist == artist);
        let art = if same {
            st.lock().unwrap().media.as_mut().and_then(|m| m.art.take())
        } else {
            (|| -> Option<Arc<Pixmap>> {
                let stream = p.Thumbnail().ok()?.OpenReadAsync().ok()?.get().ok()?;
                let size = stream.Size().ok()? as u32;
                if size == 0 || size > 8 << 20 {
                    return None;
                }
                let r = DataReader::CreateDataReader(&stream).ok()?;
                r.LoadAsync(size).ok()?.get().ok()?;
                let mut buf = vec![0u8; size as usize];
                r.ReadBytes(&mut buf).ok()?;
                crate::gfx::image_bytes(&buf, 120).map(Arc::new)
            })()
        };
        // NetEase's session has no thumbnail; fall back to its public cover search. The result is
        // cached by media_art, so the 2 s tick does not keep querying the service.
        let art = art.or_else(|| {
            let src = source.to_ascii_lowercase();
            (src.contains("cloudmusic") || src.contains("netease") || src.contains("orpheus") || source.contains("网易云"))
                .then(|| crate::media_art::netease_cover(&title, &artist))
                .flatten()
        });
        Some(Media { title, artist, playing, art })
    };
    let m = read();
    st.lock().unwrap().media = m;
}

impl ControlCenter {
    pub fn new() -> ControlCenter {
        // only cheap reads here: the panel opens at once and the worker fills in the rest
        let st = State { wifi_on: true, wifi_sub: LAST_WIFI.lock().unwrap().clone(), bt: None, ..Default::default() };
        ControlCenter {
            hwnd: 0, st: Arc::new(Mutex::new(st)), dark: sysctl::dark(), power: sysctl::power_mode(),
            saver: LAST_SAVER.load(std::sync::atomic::Ordering::Relaxed), drag: None,
            bright_job: Arc::new(Mutex::new((None, false))), vol_job: Arc::new(Mutex::new((None, false))),
        }
    }

    fn work(&self, f: impl FnOnce(&Mutex<State>) + Send + 'static) {
        let st = self.st.clone();
        spawn(self.hwnd, move || f(&st));
    }

    /// Latest-value-wins setter: one worker drains the slot so a fast drag never queues a backlog.
    fn push_job<T: Send + 'static + Copy>(&self, slot: &Job<T>, v: T, apply: fn(T)) {
        let start = {
            let mut s = slot.lock().unwrap();
            s.0 = Some(v);
            !std::mem::replace(&mut s.1, true)
        };
        if start {
            let slot = slot.clone();
            std::thread::spawn(move || {
                unsafe {
                    let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
                }
                loop {
                    let next = {
                        let mut s = slot.lock().unwrap();
                        let n = s.0.take();
                        if n.is_none() {
                            s.1 = false;
                        }
                        n
                    };
                    match next {
                        Some(v) => apply(v),
                        None => break,
                    }
                }
            });
        }
    }

    fn slider_value(&self, id: u32, fx: f32, _w: f32) -> f32 {
        let _ = id;
        fx.clamp(0.0, 1.0)
    }

    fn set_slider(&mut self, id: u32, v: f32) {
        self.drag = Some((id, v));
        if id == ID_VOL {
            self.st.lock().unwrap().volume = Some(v);
            self.push_job(&self.vol_job.clone(), v, sysctl::set_volume);
        } else {
            self.st.lock().unwrap().brightness = Some(v);
            self.push_job(&self.bright_job.clone(), (v * 100.0).round() as u8, sysctl::set_brightness);
        }
    }

    fn media_cmd(&self, id: u32) {
        self.work(move |st| {
            if let Some(s) = session() {
                let _ = match id {
                    ID_PREV => s.TrySkipPreviousAsync(),
                    ID_NEXT => s.TrySkipNextAsync(),
                    _ => s.TryTogglePlayPauseAsync(),
                }
                .and_then(|o| o.get());
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
            read_media(st);
        });
    }
}

const SLIDER_W: f32 = 330.0 - 26.0 - 20.0 - 20.0;

impl Content for ControlCenter {
    fn width(&self) -> f32 {
        330.0
    }
    fn padding(&self) -> (f32, f32) {
        (10.0, 10.0)
    }
    fn paper(&self) -> bool {
        false
    }
    fn floating(&self) -> bool {
        true
    }
    fn period_ms(&self) -> u32 {
        2000
    }
    fn opened(&mut self, hwnd: isize) {
        self.hwnd = hwnd;
        self.work(|st| {
            let on = fly_wifi::is_on();
            let sub = wifi_sub(on);
            *LAST_WIFI.lock().unwrap() = sub.clone();
            {
                let mut s = st.lock().unwrap();
                s.wifi_on = on;
                s.wifi_sub = sub;
                s.volume = sysctl::volume();
            }
            let saver = sysctl::power_saver();
            LAST_SAVER.store(saver, std::sync::atomic::Ordering::Relaxed);
            st.lock().unwrap().saver = Some(saver);
            read_media(st);
            let bt = sysctl::bluetooth().map(|r| r.State().is_ok_and(|x| x == windows::Devices::Radios::RadioState::On));
            {
                let mut s = st.lock().unwrap();
                s.bt = bt;
                s.bt_looked = true;
            }
            let b = sysctl::brightness();
            st.lock().unwrap().brightness = b.map(|b| b as f32 / 100.0);
        });
    }
    fn tick(&mut self) {
        self.work(read_media);
    }

    fn press(&mut self, id: u32, fx: f32) {
        if id == ID_BRIGHT || id == ID_VOL {
            let v = self.slider_value(id, fx, SLIDER_W);
            self.set_slider(id, v);
        }
    }
    fn drag(&mut self, id: u32, fx: f32) {
        if id == ID_BRIGHT || id == ID_VOL {
            let v = self.slider_value(id, fx, SLIDER_W);
            self.set_slider(id, v);
        }
    }
    fn release(&mut self, _id: u32, _fx: f32) {
        self.drag = None;
    }

    fn click(&mut self, id: u32, _fx: f32) -> Cmd {
        match id {
            ID_WIFI_DOT => {
                let on = {
                    let mut s = self.st.lock().unwrap();
                    s.wifi_on = !s.wifi_on;
                    s.wifi_sub = if s.wifi_on { "Turning on…".into() } else { "Off".into() };
                    s.wifi_on
                };
                self.work(move |st| {
                    fly_wifi::set_on(on);
                    std::thread::sleep(std::time::Duration::from_millis(if on { 3000 } else { 100 }));
                    st.lock().unwrap().wifi_sub = wifi_sub(on);
                });
            }
            ID_WIFI_TEXT => return Cmd::OpenWifi,
            ID_BT_DOT => {
                let on = {
                    let mut s = self.st.lock().unwrap();
                    let Some(b) = s.bt else { return Cmd::None };
                    s.bt = Some(!b);
                    !b
                };
                self.work(move |_| {
                    if let Some(r) = sysctl::bluetooth() {
                        sysctl::set_radio(&r, on);
                    }
                });
            }
            ID_BT_TEXT => return Cmd::Launch("ms-settings:bluetooth".into()),
            ID_DARK => {
                self.dark = !self.dark;
                let d = self.dark;
                std::thread::spawn(move || sysctl::set_dark(d));
            }
            ID_POWER_DOT => {
                self.power = (sysctl::power_mode() + 1) % 3;
                sysctl::set_power_mode(self.power);
                self.power = sysctl::power_mode();
                self.work(|st| {
                    let saver = sysctl::power_saver();
                    LAST_SAVER.store(saver, std::sync::atomic::Ordering::Relaxed);
                    st.lock().unwrap().saver = Some(saver);
                });
            }
            ID_POWER_TEXT => return Cmd::Launch("ms-settings:powersleep".into()),
            ID_VOL_MIXER => return Cmd::Launch("ms-settings:apps-volume".into()),
            ID_PREV | ID_PLAY | ID_NEXT => self.media_cmd(id),
            _ => {}
        }
        Cmd::None
    }

    fn draw(&mut self, ui: &mut Ui) -> f32 {
        let w = ui.w;
        let st = self.st.lock().unwrap();
        let gap = 8.0;
        let col = (w - gap) / 2.0;
        let row_h = 52.0;

        // Four floating glass capsules: connectivity on the left, appearance/power on the right.
        let wifi_sub = wifi_state(&st.wifi_sub);
        module(ui, 0.0, 0.0, col, row_h, (0x5A, 0x9B, 0xF0));
        toggle(ui, 12.0, 6.0, col - 24.0, '\u{E701}', t("Wi-Fi"), &wifi_sub, st.wifi_on, ID_WIFI_DOT, ID_WIFI_TEXT);
        let bt_sub = match st.bt {
            None if st.bt_looked => t("Unavailable"),
            None => "",
            Some(true) => t("On"),
            Some(false) => t("Off"),
        };
        module(ui, 0.0, row_h + gap, col, row_h, (0x5A, 0x9B, 0xF0));
        toggle(ui, 12.0, row_h + gap + 6.0, col - 24.0, '\u{E702}', t("Bluetooth"), bt_sub, st.bt == Some(true), ID_BT_DOT, ID_BT_TEXT);

        let rx = col + gap;
        module(ui, rx, 0.0, col, row_h, (0x98, 0x86, 0xE8));
        toggle(ui, rx + 12.0, 6.0, col - 24.0, '\u{E708}', t("Dark Mode"), if self.dark { t("On") } else { t("Off") }, self.dark, ID_DARK, ID_DARK);
        module(ui, rx, row_h + gap, col, row_h, (0xD8, 0x94, 0x58));
        let mode = t(sysctl::POWER_MODES[self.power].0);
        let saver = st.saver.unwrap_or(self.saver);
        let power_sub = if saver { format!("{mode} · {}", t("Saver")) } else { mode.to_string() };
        let pg = match self.power {
            0 => '\u{EC0A}',
            _ => '\u{E945}',
        };
        toggle(ui, rx + 12.0, row_h + gap + 6.0, col - 24.0, pg, t("Power Mode"), &power_sub, self.power != 1 || saver, ID_POWER_DOT, ID_POWER_TEXT);
        let mut y = 2.0 * row_h + gap + 10.0;

        // display and sound
        let title_h = ui.line_h(12.5, 600);
        for (id, title, v) in [(ID_BRIGHT, t("Display"), st.brightness), (ID_VOL, t("Sound"), st.volume)] {
            if id == ID_BRIGHT && v.is_none() && st.bt_looked {
                continue; // no adjustable panel (desktop monitor)
            }
            let h = 10.0 + title_h + 8.0 + 28.0 + 10.0;
            module(ui, 0.0, y, w, h, (0xA8, 0xBC, 0xD8));
            ui.text(14.0, y + 10.0, title, 12.5, 600, ui.ink(0xFF), w - 68.0);
            if id == ID_VOL {
                // only this top-right button opens the Windows mixer; the title and the speaker icon are inert
                let hov = ui.hit(ID_VOL_MIXER, w - 52.0, y + 1.0, 44.0, 38.0);
                let (cx, cy) = (w - 29.0, y + 20.0);
                ui.circle(cx, cy, 16.0, ui.ink(if hov { 0x4A } else { 0x28 }));
                // a drawn chevron, not a font glyph: the old 14 px mark read as a speck
                ui.line(cx - 3.5, cy - 7.5, cx + 4.0, cy, 2.2, ui.ink(0xFF));
                ui.line(cx + 4.0, cy, cx - 3.5, cy + 7.5, 2.2, ui.ink(0xFF));
            }
            let sy = y + 10.0 + title_h + 8.0;
            let v = self.drag.filter(|d| d.0 == id).map(|d| d.1).or(v).unwrap_or(0.0);
            let g = if id == ID_BRIGHT {
                '\u{E706}'
            } else if v <= 0.001 {
                '\u{E74F}'
            } else if v < 0.34 {
                '\u{E993}'
            } else if v < 0.67 {
                '\u{E994}'
            } else {
                '\u{E995}'
            };
            slider(ui, id, 12.0, sy, SLIDER_W, v, g);
            y += h + gap;
        }

        // now playing
        if let Some(m) = &st.media {
            let h = 68.0;
            module(ui, 0.0, y, w, h, (0xC4, 0xD2, 0xE8));
            let (ax, ay) = (12.0, y + 12.0);
            ui.fill(ax, ay, 44.0, 44.0, 9.0, ui.ink(0x12));
            if let Some(a) = &m.art {
                // square-crop the art into the rounded box
                let side = a.width().min(a.height()) as f32;
                let (sw, sh) = (44.0 * a.width() as f32 / side, 44.0 * a.height() as f32 / side);
                ui.image_rounded(a, ax - (sw - 44.0) / 2.0, ay - (sh - 44.0) / 2.0, sw, sh, (ax, ay, 44.0, 44.0), 9.0);
            }
            let ctrl_w = 3.0 * 30.0;
            let tx = ax + 44.0 + 11.0;
            let tw = (w - tx - ctrl_w - 12.0 - 4.0).max(24.0);
            let (h1, h2) = (ui.line_h(13.0, 600), ui.line_h(11.5, 400));
            let ty = y + (h - h1 - h2) / 2.0;
            ui.text(tx, ty, &m.title, 13.0, 600, ui.ink(0xF0), tw);
            ui.text(tx, ty + h1, &m.artist, 11.5, 400, ui.ink(0xA8), tw);
            let mut bx = w - 12.0 - ctrl_w;
            for (id, g, size) in [
                (ID_PREV, '\u{E892}', 13.0),
                (ID_PLAY, if m.playing { '\u{E769}' } else { '\u{E768}' }, 15.0),
                (ID_NEXT, '\u{E893}', 13.0),
            ] {
                let by = y + (h - 30.0) / 2.0;
                let hov = ui.hit(id, bx, by, 30.0, 30.0);
                // macOS 27 transport controls are bare glyphs, no round button chrome
                ui.glyph(bx + 15.0, by + 15.0, g, size, ui.ink(if hov { 0xFF } else { 0xE0 }));
                bx += 30.0;
            }
            y += h + 8.0;
        }
        y - 8.0
    }
}

fn module(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, tint: (u8, u8, u8)) {
    ui.glass_tile(x, y, w, h, 16.0, tint);
}

/// Round icon button (toggles) and title/subtitle beside it (opens more).
#[allow(clippy::too_many_arguments)]
fn toggle(ui: &mut Ui, x: f32, y: f32, w: f32, g: char, title: &str, sub: &str, on: bool, dot_id: u32, text_id: u32) {
    let row_h = 40.0;
    let cy = y + row_h / 2.0;
    ui.hit(text_id, x, y, w, row_h);
    ui.hit(dot_id, x, cy - 15.0, 30.0, 30.0);
    ui.circle(x + 15.0, cy, 15.0, if on { white(0xF8) } else { ui.ink(0x18) });
    ui.glyph(x + 15.0, cy, g, 14.0, if on { ACCENT4 } else { ui.ink(0xC8) });
    let tx = x + 30.0 + 9.0;
    let (h1, h2) = (ui.line_h(12.5, 600), ui.line_h(11.0, 400));
    let ty = cy - (h1 + h2) / 2.0;
    ui.text(tx, ty, title, 12.5, 600, ui.ink(0xF0), w - (tx - x));
    ui.text(tx, ty + h1, sub, 11.0, 400, ui.ink(0xA8), w - (tx - x));
}

/// macOS 27 slider: a thin translucent track with a white round knob; the speaker icon sits before it.
fn slider(ui: &mut Ui, id: u32, x: f32, y: f32, w: f32, v: f32, g: char) {
    let h = 28.0;
    let (tx, tw) = (x + 20.0, w - 40.0);
    let cy = y + h / 2.0;
    ui.hit(id, tx, y, tw, h);
    ui.fill(tx, cy - 2.5, tw, 5.0, 2.5, ui.ink(0x22));
    let fw = tw * v.clamp(0.0, 1.0);
    ui.fill(tx, cy - 2.5, fw, 5.0, 2.5, ui.ink(0x38));
    ui.circle(tx + fw, cy, 9.5, ui.ink(0xFF));
    ui.glyph(x + 9.0, cy, g, 12.0, ui.ink(0xB0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_volume_entry_button_opens_the_mixer() {
        let mut f = ControlCenter::new();
        // the slider itself must stay a volume control, not a mixer shortcut
        assert!(matches!(f.click(ID_VOL, 0.5), Cmd::None));
        match f.click(ID_VOL_MIXER, 0.5) {
            Cmd::Launch(url) => assert_eq!(url, "ms-settings:apps-volume"),
            _ => panic!("volume mixer click did not launch the Windows mixer"),
        }
    }

    /// The panel in Chinese and English: target/cc_zh.png, target/cc_en.png
    /// (cargo test cc_snapshot -- --ignored).
    #[test]
    #[ignore]
    fn cc_snapshot() {
        for (lang, file) in [("zh", "cc_zh"), ("en", "cc_en")] {
            crate::i18n::set(lang);
            let mut f = ControlCenter::new();
            {
                let mut s = f.st.lock().unwrap();
                s.wifi_on = true;
                s.wifi_sub = "Home 5G".into();
                s.bt = Some(true);
                s.bt_looked = true;
                s.brightness = Some(0.7);
                s.volume = Some(0.45);
                s.media = Some(Media {
                    title: if lang == "zh" { "晴天".into() } else { "Sunny Day".into() },
                    artist: if lang == "zh" { "周杰伦".into() } else { "Jay Chou".into() },
                    playing: true,
                    art: None,
                });
            }
            let (w, h, px) = crate::flyout::snapshot(&mut f, 1.25);
            let path = format!(r"{}\target\{file}.png", env!("CARGO_MANIFEST_DIR"));
            assert!(crate::gfx::save_png(&path, w, h, &px));
        }
        crate::i18n::set("en");
    }
}
