# MacDock 简体中文分支

这是 [GodrezJr2/MacDock](https://github.com/GodrezJr2/MacDock) 的简体中文分支，基于上游 0.6.1，界面和日期格式全部中文化。

## 与上游的差别

（1）新增简体中文界面，设置里可选「简体中文」，Auto 模式在中文 Windows 上自动切到中文。

（2）翻译覆盖菜单栏、苹果菜单、程序坞右键菜单、启动台与 Apps 窗口、设置面板、Wi-Fi 弹层、电池与无线设备弹层、日历弹层、桌面小组件、圣诞主题。

（3）日期改成中文语序，例如「2026年12月2日 星期三」「2026年12月」「周三 12月2日 16:53」，星期表头为「日 一 二 三 四 五 六」。

（4）界面字体仍是 Segoe UI Variable Text，中文由 GDI 字体链接回落到微软雅黑，无需额外安装字体。

（5）未翻译的新字符串会自动回落英文，不会显示空白或乱码。

## 编译

需要 Rust stable 的 Windows 工具链。用 MSVC 或 GNU 都可以。

```powershell
git clone https://github.com/3tarl1ght/MacDock.git
cd MacDock
cargo build --release
.\target\release\macdock.exe
```

产物是单个 exe，约 1.9 MB，无运行时依赖。

## 使用

（1）运行后会自动隐藏 Windows 任务栏并接管为程序坞。

（2）退出用菜单栏最左侧 Windows 标志里的「退出 MacDock」，任务栏会自动恢复。

（3）如果进程被强杀、任务栏没回来，执行 `macdock.exe --restore`。

（4）配置在 `%APPDATA%\MacDock\config.json`，`Language` 填 `zh` 为简体中文，`auto` 跟随系统。

## 上游与许可

原项目作者 GodrezJr2，MIT 协议。本分支同样以 MIT 发布，保留原始版权声明。macOS 与 Dock 是 Apple Inc. 的商标，本项目与 Apple 无关。