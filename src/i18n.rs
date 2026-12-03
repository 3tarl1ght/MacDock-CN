//! Interface language: English (the source strings), Indonesian or Simplified Chinese. Strings stay English in
//! the code and go through `t` where they are shown; anything missing from the table shows in English.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Id,
    Zh,
}

/// `Lang::En as u8` is 0, so the unset state needs its own value.
static LANG: AtomicU8 = AtomicU8::new(u8::MAX);

/// Config value ("auto", "en", "id", "zh") → the language to show. Auto follows the Windows display language.
pub fn resolve(setting: &str) -> Lang {
    match setting {
        "id" => Lang::Id,
        "zh" => Lang::Zh,
        "en" => Lang::En,
        _ => {
            let ui = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
            match ui & 0x3FF {
                0x21 => Lang::Id, // LANG_INDONESIAN
                0x04 => Lang::Zh, // LANG_CHINESE
                _ => Lang::En,
            }
        }
    }
}

pub fn set(setting: &str) {
    LANG.store(resolve(setting) as u8, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        // Nothing set yet: tests, or the first paint before the config is read. Follow Windows, like "auto".
        u8::MAX => {
            let l = resolve("auto");
            LANG.store(l as u8, Ordering::Relaxed);
            l
        }
        1 => Lang::Id,
        2 => Lang::Zh,
        _ => Lang::En,
    }
}

/// `s` in the interface language.
pub fn t(s: &str) -> &str {
    match lang() {
        Lang::En => s,
        Lang::Id => id(s).unwrap_or(s),
        Lang::Zh => zh(s).unwrap_or(s),
    }
}

/// A template with one `{}` (e.g. "Hide {}"), translated, then filled in.
pub fn fill(template: &str, v: &str) -> String {
    t(template).replacen("{}", v, 1)
}

/// A template with any number of `{}`, translated, then filled left to right.
pub fn fill_all(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len() + 24);
    let mut rest = t(template);
    for v in args {
        match rest.find("{}") {
            Some(i) => {
                out.push_str(&rest[..i]);
                out.push_str(v);
                rest = &rest[i + 2..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out
}

pub fn is_zh() -> bool {
    lang() == Lang::Zh
}

/// Full month name, 1-based.
pub fn month_name(m: u32) -> &'static str {
    const EN: [&str; 12] = [
        "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
    ];
    const ZH: [&str; 12] = [
        "一月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "十一月", "十二月",
    ];
    let i = (m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Zh => ZH[i],
        _ => EN[i],
    }
}

/// Short month name, 1-based.
pub fn month_abbr(m: u32) -> &'static str {
    const EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    const ZH: [&str; 12] = [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ];
    let i = (m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Zh => ZH[i],
        _ => EN[i],
    }
}

/// Weekday name, 0 = Sunday.
pub fn weekday_name(w: u32) -> &'static str {
    const EN: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    const ZH: [&str; 7] = ["星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六"];
    match lang() {
        Lang::Zh => ZH[w as usize % 7],
        _ => EN[w as usize % 7],
    }
}

/// Short weekday name, 0 = Sunday.
pub fn weekday_abbr(w: u32) -> &'static str {
    const EN: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const ZH: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
    match lang() {
        Lang::Zh => ZH[w as usize % 7],
        _ => EN[w as usize % 7],
    }
}

/// The seven weekday column heads.
pub fn weekday_heads() -> [&'static str; 7] {
    const EN: [&str; 7] = ["S", "M", "T", "W", "T", "F", "S"];
    const ZH: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];
    match lang() {
        Lang::Zh => ZH,
        _ => EN,
    }
}

/// Weekday in the shouty style the widgets use, 0 = Sunday.
pub fn weekday_upper(w: u32) -> &'static str {
    const EN: [&str; 7] = ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"];
    const ZH: [&str; 7] = ["星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六"];
    match lang() {
        Lang::Zh => ZH[w as usize % 7],
        _ => EN[w as usize % 7],
    }
}

/// "2 December" / "12月2日".
pub fn day_month(d: u32, m: u32) -> String {
    if is_zh() {
        format!("{}月{}日", m, d)
    } else {
        format!("{} {}", d, month_name(m))
    }
}

/// "December 2026" / "2026年12月".
pub fn month_year(y: i32, m: u32) -> String {
    if is_zh() {
        format!("{}年{}月", y, m)
    } else {
        format!("{} {}", month_name(m), y)
    }
}

fn id(s: &str) -> Option<&'static str> {
    Some(match s {
        // menu bar
        "File" => "File",
        "Edit" => "Edit",
        "View" => "Tampilan",
        "Window" => "Jendela",
        "Help" => "Bantuan",
        "Hide {}" => "Sembunyikan {}",
        "Quit {}" => "Keluar dari {}",
        "{} Help" => "Bantuan {}",
        "Update Available: MacDock {}…" => "Pembaruan Tersedia: MacDock {}…",
        "About This PC" => "Tentang PC Ini",
        "Check for MacDock Updates…" => "Periksa Pembaruan MacDock…",
        "System Settings…" => "Pengaturan Sistem…",
        "MacDock Settings…" => "Pengaturan MacDock…",
        "Force Quit…" => "Paksa Keluar…",
        "Sleep" => "Tidur",
        "Restart…" => "Mulai Ulang…",
        "Shut Down…" => "Matikan…",
        "Lock Screen" => "Kunci Layar",
        "Quit MacDock" => "Keluar dari MacDock",
        "Open MacDock at Login" => "Buka MacDock saat Login",
        "Automatically Hide Dock" => "Sembunyikan Dock Otomatis",
        "Show AI Usage" => "Tampilkan Pemakaian AI",
        "Show Battery Percentage" => "Tampilkan Persentase Baterai",
        "Show Tray Icons" => "Tampilkan Ikon Tray",
        "Hide Others" => "Sembunyikan Lainnya",
        "New Window" => "Jendela Baru",
        "New Tab" => "Tab Baru",
        "Open…" => "Buka…",
        "Open" => "Buka",
        "Save" => "Simpan",
        "Save As…" => "Simpan Sebagai…",
        "Print…" => "Cetak…",
        "Close Window" => "Tutup Jendela",
        "Undo" => "Urungkan",
        "Redo" => "Ulangi",
        "Cut" => "Potong",
        "Copy" => "Salin",
        "Paste" => "Tempel",
        "Select All" => "Pilih Semua",
        "Find…" => "Cari…",
        "Emoji & Symbols" => "Emoji & Simbol",
        "Zoom In" => "Perbesar",
        "Zoom Out" => "Perkecil",
        "Actual Size" => "Ukuran Asli",
        "Enter Full Screen" => "Masuk Layar Penuh",
        "Minimize" => "Minimalkan",
        "Zoom" => "Zoom",
        "Move to Left Half" => "Pindah ke Separuh Kiri",
        "Move to Right Half" => "Pindah ke Separuh Kanan",
        "Windows Tips" => "Tips Windows",
        // dock
        "Turn Hiding On" => "Nyalakan Sembunyi Otomatis",
        "Turn Hiding Off" => "Matikan Sembunyi Otomatis",
        "Show Recent Apps" => "Tampilkan App Terbaru",
        "Show Downloads Stack" => "Tampilkan Tumpukan Unduhan",
        "Dock Settings…" => "Pengaturan Dock…",
        "Keep in Dock" => "Simpan di Dock",
        "Remove from Dock" => "Hapus dari Dock",
        "Remove from Recents" => "Hapus dari Terbaru",
        "Change Icon…" => "Ubah Ikon…",
        "Reset Icon" => "Kembalikan Ikon",
        "Quit" => "Keluar",
        "Open in Explorer" => "Buka di Explorer",
        "Show in Explorer" => "Tampilkan di Explorer",
        "Open Downloads" => "Buka Unduhan",
        "No files" => "Tidak ada file",
        "Empty Recycle Bin" => "Kosongkan Recycle Bin",
        "Batteries" => "Baterai",
        "charging" => "mengisi daya",
        "asleep" => "tidur",
        "Show Batteries" => "Tampilkan Baterai",
        "Bluetooth & devices…" => "Bluetooth & perangkat…",
        "No wireless devices found" => "Tidak ada perangkat nirkabel",
        "Wireless device batteries" => "Baterai perangkat nirkabel",
        "Rain likely at" => "Kemungkinan hujan pukul",
        "Heavier at" => "Lebih deras pukul",
        "Clearing up soon" => "Segera reda",
        "Light Drizzle" => "Gerimis ringan",
        "Freezing Drizzle" => "Gerimis beku",
        "Light Rain" => "Hujan ringan",
        "Heavy Rain" => "Hujan lebat",
        "Freezing Rain" => "Hujan beku",
        "Light Showers" => "Hujan lokal ringan",
        "Heavy Showers" => "Hujan lokal lebat",
        "Vivid" => "Cerah",
        // launchpad
        "Search" => "Cari",
        "Loading apps…" => "Memuat app…",
        "No Results" => "Tidak Ada Hasil",
        // the Apps window and its categories
        "Applications" => "Aplikasi",
        "Apps" => "Apps",
        "Spotlight Search" => "Cari dengan Spotlight",
        "Application" => "Aplikasi",
        "Search the Web for" => "Cari di web",
        "Utilities" => "Utilitas",
        "Productivity & Finance" => "Produktivitas & Keuangan",
        "Entertainment" => "Hiburan",
        "Information & Reading" => "Informasi & Bacaan",
        "Social" => "Sosial",
        "Creativity" => "Kreativitas",
        "Developer Tools" => "Alat Developer",
        "Games" => "Game",
        "Other" => "Lainnya",
        "All" => "Semua",
        "All apps" => "Semua app",
        "Apps window" => "Jendela Apps",
        "Full screen" => "Layar penuh",
        // settings
        "MacDock Settings" => "Pengaturan MacDock",
        "Dock" => "Dock",
        "Size" => "Ukuran",
        "Magnification" => "Pembesaran",
        "Off" => "Mati",
        "Automatically hide the dock" => "Sembunyikan dock otomatis",
        "Show recent apps" => "Tampilkan app terbaru",
        "Show Downloads stack" => "Tampilkan tumpukan Unduhan",
        "Icons on rounded tiles" => "Ikon di atas kotak bulat",
        "Notification badges" => "Lencana notifikasi",
        "Menu Bar & Desktop" => "Menu Bar & Desktop",
        "Hide the Windows taskbar" => "Sembunyikan taskbar Windows",
        "Menu bar" => "Menu bar",
        "Battery percentage" => "Persentase baterai",
        "Docks on secondary monitors" => "Dock di monitor sekunder",
        "AI usage in the menu bar" => "Pemakaian AI di menu bar",
        "Claude limits from your Claude login" => "Batas Claude dari login Claude",
        "Tray icons in the menu bar" => "Ikon tray di menu bar",
        "Desktop widgets" => "Widget desktop",
        "Mac-style Alt+Tab" => "Alt+Tab ala Mac",
        "restart" => "restart",
        "Animation" => "Animasi",
        "Genie effect when minimizing" => "Efek Genie saat minimize",
        "Minimize duration" => "Durasi minimize",
        "Magnification speed" => "Kecepatan pembesaran",
        "Dock show / hide speed" => "Kecepatan muncul dock",
        "Hide delay" => "Jeda sembunyi",
        "Reduce motion" => "Kurangi gerakan",
        "Reduce motion snaps the dock instead of animating it. Turn the Genie effect off to minimize with the Windows animation." => "Kurangi gerakan membuat dock langsung berubah tanpa animasi. Matikan efek Genie untuk memakai animasi minimize bawaan Windows.",
        "Language" => "Bahasa",
        "Auto" => "Otomatis",
        "General" => "Umum",
        "Restart MacDock to apply the menu bar, widgets and Alt+Tab changes." => "Restart MacDock untuk menerapkan perubahan menu bar, widget dan Alt+Tab.",
        "Changes apply right away and are saved to config.json." => "Perubahan langsung berlaku dan tersimpan di config.json.",
        "Restart MacDock" => "Restart MacDock",
        "Reset Animations" => "Reset Animasi",
        "Reset to Defaults" => "Reset ke Default",
        "Click again to reset" => "Klik lagi untuk reset",
        "Fan out windows on hover" => "Kipas jendela saat hover",
        "Windows key opens Spotlight" => "Tombol Windows membuka Spotlight",
        "Double-click desktop to show it" => "Klik dua kali desktop untuk menampilkannya",
        // Wi-Fi
        "Wi-Fi is off" => "Wi-Fi mati",
        "Searching…" => "Mencari…",
        "No networks found" => "Tidak ada jaringan",
        "Other Networks" => "Jaringan Lain",
        "Wi-Fi Settings…" => "Pengaturan Wi-Fi…",
        "Connected" => "Terhubung",
        "Password" => "Kata sandi",
        "Join" => "Gabung",
        "Wrong password." => "Kata sandi salah.",
        "Not connected · using Ethernet" => "Tidak terhubung · memakai Ethernet",
        "Not connected" => "Tidak terhubung",
        "Dark Mode" => "Mode Gelap",
        "Power Mode" => "Mode Daya",
        "Display" => "Layar",
        "Sound" => "Suara",
        "Unavailable" => "Tidak tersedia",
        "Turning on…" => "Menyalakan…",
        "Efficiency" => "Efisiensi",
        "Balanced" => "Seimbang",
        "Performance" => "Performa",
        "Saver" => "Hemat",
        "Background apps" => "Aplikasi latar belakang",
        "The notification area could not be hosted." => "Area notifikasi tidak dapat dihosting.",
        "Nothing running in the background." => "Tidak ada yang berjalan di latar belakang.",
        "Open config.json" => "Buka config.json",
        // Christmas
        "Christmas theme" => "Tema Natal",
        "December" => "Desember",
        "On" => "Nyala",
        "Snow in the menu bar" => "Salju di menu bar",
        "days until Christmas" => "hari lagi menuju Natal",
        "1 day until Christmas" => "Besok Natal",
        "Merry Christmas!" => "Selamat Natal!",
        _ => return None,
    })
}

/// Simplified Chinese (zh-Hans).
fn zh(s: &str) -> Option<&'static str> {
    Some(match s {
        // menu bar
        "File" => "文件",
        "Edit" => "编辑",
        "View" => "显示",
        "Window" => "窗口",
        "Help" => "帮助",
        "Hide {}" => "隐藏 {}",
        "Quit {}" => "退出 {}",
        "{} Help" => "{} 帮助",
        "Update Available: MacDock {}…" => "有可用更新：MacDock {}…",
        "About This PC" => "关于本机",
        "Check for MacDock Updates…" => "检查 MacDock 更新…",
        "System Settings…" => "系统设置…",
        "MacDock Settings…" => "MacDock 设置…",
        "Force Quit…" => "强制退出…",
        "Sleep" => "睡眠",
        "Restart…" => "重新启动…",
        "Shut Down…" => "关机…",
        "Lock Screen" => "锁定屏幕",
        "Quit MacDock" => "退出 MacDock",
        "Open MacDock at Login" => "登录时打开 MacDock",
        "Automatically Hide Dock" => "自动隐藏程序坞",
        "Show AI Usage" => "显示 AI 用量",
        "Show Battery Percentage" => "显示电池百分比",
        "Show Tray Icons" => "显示托盘图标",
        "Hide Others" => "隐藏其他",
        "New Window" => "新建窗口",
        "New Tab" => "新建标签页",
        "Open…" => "打开…",
        "Open" => "打开",
        "Save" => "保存",
        "Save As…" => "另存为…",
        "Print…" => "打印…",
        "Close Window" => "关闭窗口",
        "Undo" => "撤销",
        "Redo" => "重做",
        "Cut" => "剪切",
        "Copy" => "拷贝",
        "Paste" => "粘贴",
        "Select All" => "全选",
        "Find…" => "查找…",
        "Emoji & Symbols" => "表情与符号",
        "Zoom In" => "放大",
        "Zoom Out" => "缩小",
        "Actual Size" => "实际大小",
        "Enter Full Screen" => "进入全屏幕",
        "Minimize" => "最小化",
        "Zoom" => "缩放",
        "Move to Left Half" => "移到左半屏",
        "Move to Right Half" => "移到右半屏",
        "Windows Tips" => "Windows 使用技巧",
        // dock
        "Turn Hiding On" => "开启自动隐藏",
        "Turn Hiding Off" => "关闭自动隐藏",
        "Show Recent Apps" => "显示最近使用的应用",
        "Show Downloads Stack" => "显示下载堆栈",
        "Dock Settings…" => "程序坞设置…",
        "Keep in Dock" => "保留在程序坞",
        "Remove from Dock" => "从程序坞移除",
        "Remove from Recents" => "从最近使用中移除",
        "Change Icon…" => "更改图标…",
        "Reset Icon" => "恢复图标",
        "Quit" => "退出",
        "Open in Explorer" => "在资源管理器中打开",
        "Show in Explorer" => "在资源管理器中显示",
        "Open Downloads" => "打开下载文件夹",
        "No files" => "没有文件",
        "Empty Recycle Bin" => "清空回收站",
        // launchpad
        "Search" => "搜索",
        "Loading apps…" => "正在加载应用…",
        "No Results" => "无结果",
        // the Apps window and its categories
        "Applications" => "应用程序",
        "Apps" => "应用",
        "Spotlight Search" => "聚焦搜索",
        "Application" => "应用程序",
        "Search the Web for" => "在网络上搜索",
        "Utilities" => "实用工具",
        "Productivity & Finance" => "效率与财务",
        "Entertainment" => "娱乐",
        "Information & Reading" => "信息与阅读",
        "Social" => "社交",
        "Creativity" => "创意",
        "Developer Tools" => "开发者工具",
        "Games" => "游戏",
        "Other" => "其他",
        "All" => "全部",
        "All apps" => "所有应用",
        "Apps window" => "应用窗口",
        "Full screen" => "全屏幕",
        // settings
        "MacDock Settings" => "MacDock 设置",
        "Dock" => "程序坞",
        "Size" => "大小",
        "Magnification" => "放大效果",
        "Off" => "关闭",
        "Automatically hide the dock" => "自动隐藏程序坞",
        "Show recent apps" => "显示最近使用的应用",
        "Show Downloads stack" => "显示下载堆栈",
        "Icons on rounded tiles" => "图标使用圆角底板",
        "Notification badges" => "通知标记",
        "Menu Bar & Desktop" => "菜单栏与桌面",
        "Hide the Windows taskbar" => "隐藏 Windows 任务栏",
        "Menu bar" => "菜单栏",
        "Battery percentage" => "电池百分比",
        "Docks on secondary monitors" => "在副显示器上显示程序坞",
        "AI usage in the menu bar" => "菜单栏显示 AI 用量",
        "Claude limits from your Claude login" => "用 Claude 登录信息读取额度",
        "Tray icons in the menu bar" => "菜单栏显示托盘图标",
        "Desktop widgets" => "桌面小组件",
        "Mac-style Alt+Tab" => "Mac 风格 Alt+Tab",
        "restart" => "需重启",
        "Animation" => "动画",
        "Genie effect when minimizing" => "最小化时的 Genie 效果",
        "Minimize duration" => "最小化时长",
        "Magnification speed" => "放大速度",
        "Dock show / hide speed" => "程序坞显示与隐藏速度",
        "Hide delay" => "隐藏延迟",
        "Reduce motion" => "减弱动态效果",
        "Reduce motion snaps the dock instead of animating it. Turn the Genie effect off to minimize with the Windows animation." => "减弱动态效果会让程序坞直接跳变而不播放动画。关闭 Genie 效果即可改用 Windows 自带的最小化动画。",
        "Language" => "语言",
        "Auto" => "自动",
        "General" => "通用",
        "Restart MacDock to apply the menu bar, widgets and Alt+Tab changes." => "重新启动 MacDock 后，菜单栏、小组件和 Alt+Tab 的更改才会生效。",
        "Changes apply right away and are saved to config.json." => "更改立即生效，并保存到 config.json。",
        "Restart MacDock" => "重新启动 MacDock",
        "Reset Animations" => "重置动画",
        "Reset to Defaults" => "恢复默认设置",
        "Click again to reset" => "再次点击以重置",
        "Fan out windows on hover" => "悬停时展开窗口",
        "Windows key opens Spotlight" => "Windows 键打开聚焦搜索",
        "Double-click desktop to show it" => "双击桌面空白处显示桌面",
        // Wi-Fi
        "Wi-Fi is off" => "Wi-Fi 已关闭",
        "Searching…" => "正在搜索…",
        "No networks found" => "未找到网络",
        "Other Networks" => "其他网络",
        "Wi-Fi Settings…" => "Wi-Fi 设置…",
        "Connected" => "已连接",
        "Password" => "密码",
        "Join" => "加入",
        "Wrong password." => "密码错误。",
        "Not connected · using Ethernet" => "未连接 · 正在使用以太网",
        "Not connected" => "未连接",
        "Bluetooth" => "蓝牙",
        "Dark Mode" => "深色模式",
        "Power Mode" => "电源模式",
        "Display" => "显示器",
        "Sound" => "声音",
        "Unavailable" => "不可用",
        "Turning on…" => "正在开启…",
        "Efficiency" => "最佳能效",
        "Balanced" => "平衡",
        "Performance" => "最佳性能",
        "Saver" => "节能模式",
        "Background apps" => "后台应用",
        "The notification area could not be hosted." => "无法承载通知区域。",
        "Nothing running in the background." => "后台没有正在运行的应用。",
        "Open config.json" => "打开 config.json",
        // calendar
        "Notifications" => "通知",
        "Date & Time Settings…" => "日期与时间设置…",
        "Today" => "今天",
        "day to go" => "天后",
        "day ago" => "天前",
        "days to go" => "天后",
        "days ago" => "天前",
        // widgets (0.6.1)
        "AI Usage" => "AI 用量",
        "Batteries" => "电池",
        "Battery" => "电池",
        "Charging" => "充电中",
        "Plugged In" => "已接通电源",
        "charging" => "充电中",
        "asleep" => "休眠",
        "Can't get the weather" => "无法获取天气",
        "City not found" => "未找到该城市",
        "NetEase Cloud Music" => "网易云音乐",
        "Clearing up soon" => "即将转晴",
        "Rain likely at" => "预计下雨",
        "Loading…" => "正在加载…",
        "Weather" => "天气",
        "Notes" => "备忘录",
        "Click to write a note" => "点击写笔记",
        "Tasks" => "任务",
        "Click to add tasks" => "点击添加任务",
        "Done" => "已完成",
        "more" => "项",
        "Countdown" => "倒计时",
        "Christmas" => "圣诞节",
        "No date counts down to Christmas. MM-DD comes back every year." => "没有日期可倒计时到圣诞。MM-DD 每年循环。",
        "Set a date in Edit Widgets" => "在「编辑小组件」中设置日期",
        "Set a city in Edit Widgets" => "在「编辑小组件」中设置城市",
        "Now Playing" => "正在播放",
        "Not Playing" => "未在播放",
        "System" => "系统",
        "tokens today" => "今日 tokens",
        "Turn on AI usage in the menu bar settings" => "在菜单栏设置中开启 AI 用量",
        "Edit Widgets" => "编辑小组件",
        "Edit Widgets…" => "编辑小组件…",
        "Colour" => "颜色",
        "Moved by hand" => "手动移动",
        "No widgets yet. Add one below." => "还没有小组件，在下方添加。",
        "Pick a widget on the left to set its colour and options." => "在左侧选择小组件，设置它的颜色与选项。",
        "Reset Widgets" => "重置小组件",
        "Open in Notepad" => "用记事本打开",
        // Christmas
        "Christmas theme" => "圣诞主题",
        "December" => "十二月",
        "On" => "开启",
        "Snow in the menu bar" => "菜单栏飘雪",
        "days until Christmas" => "天后就是圣诞节",
        "1 day until Christmas" => "明天就是圣诞节",
        "Merry Christmas!" => "圣诞快乐！",
        // AI usage flyout
        "Burning" => "活跃",
        "Idle" => "空闲",
        "Sessions" => "会话",
        "active now" => "活跃中",
        "{} ago" => "{}前",
        "Limits: {}" => "限额：{}",
        "5-hour block  ·  {} tokens  ·  ends in {}" => "5 小时时段  ·  {} token  ·  还剩 {}",
        "5 min" => "5 分钟",
        "30 min" => "30 分钟",
        "{} tok/s" => "{} tok/s",
        "{} tok" => "{} token",
        "{} working  ·  {} in 30 min" => "{} 个在跑  ·  30 分钟内 {} 个",
        "{} in 30 min" => "30 分钟内 {} 个",
        "idle {}" => "空闲 {}",
        "+{} more" => "还有 {} 个",
        "{} limit" => "{}限额",
        "{} / 5 min  ·  {} / 30 min" => "{} / 5 分钟  ·  {} / 30 分钟",
        "  ·  resets in {}" => "  ·  {} 后重置",
        "At this pace it lasts until the reset" => "按当前速度能撑到重置",
        "At this pace the limit is hit in {}" => "按当前速度 {} 后撞线",
        "last 5 min  ·  30-min average {} tok/s" => "最近 5 分钟  ·  30 分钟平均 {} tok/s",
        "peak {} tok/h" => "峰值 {} token/时",
        "24 h ago" => "24 小时前",
        "now" => "现在",
        "No Claude Code or Codex logs from the last 7 days." => "最近 7 天没有 Claude Code 或 Codex 的日志。",
        "Read from local logs. Claude Code logs no limit: turn on ClaudeUsageOAuth in config.json for its real 5-hour and weekly limits, or set ClaudeLimit5h for an estimate." => "数据来自本地日志。Claude Code 默认不记录限额：在 config.json 中开启 ClaudeUsageOAuth 可获取真实的 5 小时与每周限额，或设置 ClaudeLimit5h 得到一个估算值。",
        "Tokens from local logs. Claude limits from Anthropic's usage endpoint (your Claude Code login), Codex limits from its own reports." => "token 数来自本地日志。Claude 限额来自 Anthropic 用量接口（使用你的 Claude Code 登录），Codex 限额来自其自身报告。",
        "Read from local logs. Codex limits are its own server reports; Claude's percentage is estimated from ClaudeLimit5h." => "数据来自本地日志。Codex 限额来自其服务器报告；Claude 的百分比由 ClaudeLimit5h 估算。",
        "Reading logs…" => "正在读取日志…",
        // battery flyout
        "No battery" => "无电池",
        "On battery" => "使用电池",
        "Low" => "电量低",
        "Charging…" => "充电中…",
        "Fully charged" => "已充满",
        "Holding charge" => "保持电量",
        "Estimating…" => "估算中…",
        "{} until full" => "充满还需 {}",
        "{} remaining" => "剩余 {}",
        "{} h {} min" => "{} 小时 {} 分",
        "{} min" => "{} 分钟",
        "CPU {} W" => "CPU {} W",
        "GPU {} W" => "GPU {} W",
        "GPU off" => "GPU 已关闭",
        "Rest {}{} W" => "其余 {}{} W",
        "CPU —" => "CPU —",
        "GPU —" => "GPU —",
        "Rest —" => "其余 —",
        "  ·  {}% wear" => "  ·  损耗 {}%",
        "  ·  {} cycles" => "  ·  循环 {} 次",
        "Total draw measured at the battery. Rest = everything besides CPU and GPU (screen, RAM, SSD, fans)." => "总功耗在电池端实测。其余 = CPU 与 GPU 之外的所有部件（屏幕、内存、硬盘、风扇）。",
        "On the adapter nothing measures the input, so it is CPU + GPU sensors plus the rest, learned while on battery." => "接电源时没有部件测量输入功率，因此用电量 = CPU + GPU 传感器 + 其余部分（其余值在电池供电时学习得到）。",
        "Estimated: CPU + GPU sensors plus a default for the rest. Run on battery with this open for a minute to calibrate." => "估算值：CPU + GPU 传感器加上其余部分的默认值。在电池供电时打开本面板一分钟即可校准。",
        "Reading sensors…" => "正在读取传感器…",
        "DC in" => "直流输入",
        "Total draw" => "总功耗",
        "From battery" => "电池放电",
        "Into battery" => "充入电池",
        "adapter" => "电源适配器",
        "unplugged" => "未接电源",
        "discharging" => "放电中",
        "idle" => "空闲",
        "measured" => "实测",
        "estimated" => "估算",
        // Wi-Fi errors
        "Joining {}…" => "正在连接 {}…",
        "{} is out of range." => "找不到 {}（超出范围）。",
        "Couldn't join ({})." => "连接失败（{}）。",
        "Couldn't join {} ({})." => "无法连接 {}（{}）。",
        "Access revoked" => "访问被撤销",
        "Wrong password" => "密码错误",
        "Network not available" => "网络不可用",
        "Connection timed out" => "连接超时",
        "Unsupported authentication" => "不支持的身份验证",
        "Connection failed" => "连接失败",
        "No access to Wi-Fi. Allow location for desktop apps in Settings › Privacy › Location." => "无法访问 Wi-Fi。请在“设置 › 隐私和安全性 › 位置”中允许桌面应用访问位置。",
        // menu bar dialogs and updater
        "Restart now?" => "现在重新启动？",
        "Shut down now?" => "现在关机？",
        "MacDock {} is the latest version." => "MacDock {} 已是最新版本。",
        "MacDock {} is available (you have {}).\n\nInstall it now? MacDock downloads it, checks it and restarts.\n\nYes: install and restart\nNo: open the release page" => "MacDock {} 有可用更新（当前版本 {}）。\n\n现在安装吗？MacDock 会下载并校验更新，然后重新启动。\n\n是：安装并重启\n否：打开 Release 页面",
        "Could not check for updates: {}." => "检查更新失败：{}。",
        "Could not install MacDock {}: {}.\n\nOpen the release page to update by hand?" => "无法安装 MacDock {}：{}。\n\n要打开 Release 页面手动更新吗？",
        "GitHub answered {}" => "GitHub 返回 {}",
        "GitHub answered {} for macdock.exe" => "GitHub 返回 {}（macdock.exe）",
        "GitHub answered {} for macdock.exe.sha256" => "GitHub 返回 {}（macdock.exe.sha256）",
        "bad answer" => "服务器响应无效",
        "the download does not match its checksum" => "下载文件的校验和不匹配",
        "the download is not a program" => "下载的文件不是可执行程序",
        "could not write next to macdock.exe ({})" => "无法在 macdock.exe 旁边写入文件（{}）",
        "could not move the running macdock.exe aside ({})" => "无法将正在运行的 macdock.exe 移到一边（{}）",
        "could not put the new macdock.exe in place ({})" => "无法放置新的 macdock.exe（{}）",
        "could not put the new macdock.exe in place ({}), nor the old one back ({}): rename {} to macdock.exe" => "无法放置新的 macdock.exe（{}），也无法还原旧文件（{}）：请手动将 {} 重命名为 macdock.exe",
        // widget menu, dock and field hints
        "Move Earlier" => "前移",
        "Move Later" => "后移",
        "Remove Widget" => "移除小组件",
        "Snap: Top Left" => "吸附到左上",
        "Snap: Top Right" => "吸附到右上",
        "Snap: Bottom Left" => "吸附到左下",
        "Snap: Bottom Right" => "吸附到右下",
        "Reset Widgets Layout" => "重置小组件布局",
        "Bluetooth & devices…" => "蓝牙和其他设备…",
        "No wireless devices found" => "未找到无线设备",
        "MM-DD or YYYY-MM-DD" => "月-日 或 年-月-日",
        "e.g. Jakarta" => "例如：上海",
        // widget editor
        "Widgets" => "小组件",
        "Widget" => "小组件",
        "Add Widget" => "添加小组件",
        "Layout" => "布局",
        "Columns" => "列数",
        "Glass" => "玻璃",
        "Corner" => "位置",
        "Top Left" => "左上",
        "Top Right" => "右上",
        "Bottom Left" => "左下",
        "Bottom Right" => "右下",
        "Analog Clock" => "指针时钟",
        "Digital Clock" => "数字时钟",
        "Date" => "日期",
        "Calendar" => "日历",
        "Daily Tasks" => "每日任务",
        "Frosted" => "磨砂",
        "Clear" => "清透",
        "Dark" => "深色",
        "Tinted" => "着色",
        "Vivid" => "鲜明",
        "Label" => "标签",
        "City" => "城市",
        "Wireless device batteries" => "无线设备电量",
        "Memory" => "内存",
        "Disk C:" => "磁盘 C:",
        // weather
        "Clear sky" => "晴",
        "Mostly Clear" => "晴间多云",
        "Partly Cloudy" => "多云",
        "Cloudy" => "阴",
        "Fog" => "雾",
        "Light Drizzle" => "小毛毛雨",
        "Drizzle" => "毛毛雨",
        "Freezing Drizzle" => "冻毛毛雨",
        "Light Rain" => "小雨",
        "Rain" => "雨",
        "Heavy Rain" => "大雨",
        "Freezing Rain" => "冻雨",
        "Snow" => "雪",
        "Light Showers" => "小阵雨",
        "Showers" => "阵雨",
        "Heavy Showers" => "强阵雨",
        "Snow Showers" => "阵雪",
        "Thunderstorm" => "雷暴",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_back_to_english() {
        set("id");
        assert_eq!(t("Copy"), "Salin");
        assert_eq!(t("Something new"), "Something new");
        assert_eq!(fill("Hide {}", "Chrome"), "Sembunyikan Chrome");
        set("zh");
        assert_eq!(t("Battery"), "电池");
        assert_eq!(t("Something new"), "Something new");
        assert_eq!(fill("{} ago", "3 分钟"), "3 分钟前");
        assert_eq!(fill_all("{} working  ·  {} in 30 min", &["2", "5"]), "2 个在跑  ·  30 分钟内 5 个");
        assert_eq!(fill_all("Rest {}{} W", &["~", "12"]), "其余 ~12 W");
        set("en");
        assert_eq!(t("Copy"), "Copy");
        assert_eq!(fill("Quit {}", "Chrome"), "Quit Chrome");
        assert_eq!(fill_all("Rest {}{} W", &["", "12"]), "Rest 12 W");
    }
}
