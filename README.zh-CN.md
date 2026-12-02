# MacDock 中文版 · macdock-chinese

[![License: MIT](https://img.shields.io/badge/license-MIT-34C759)](LICENSE)
![Platform](https://img.shields.io/badge/Windows-11-0078D4)
![Rust](https://img.shields.io/badge/Rust-stable-CE422B)

macOS 风格的 Windows 11 程序坞 + 顶部菜单栏，用 Rust 直接写 Win32，不依赖 Windhawk，也不修改 Explorer。
本仓库是 [GodrezJr2/MacDock](https://github.com/GodrezJr2/MacDock) 的**简体中文本地化分支**，由
[3tarl1ght](https://github.com/3tarl1ght) 维护，非官方版本。

- 上游：<https://github.com/GodrezJr2/MacDock>（MIT，原作者 Jayson Christopher Lim）
- 本仓库：<https://github.com/3tarl1ght/macdock-chinese>
- 安装包：只从本仓库 [Releases](https://github.com/3tarl1ght/macdock-chinese/releases) 下载，由本仓库 GitHub Actions 自行编译

![MacDock 在 Windows 11 上的效果：程序坞跟随指针放大，窗口以 genie 效果缩进图标，菜单栏展开电池与控制中心](docs/film.webp)

## 与上游的差别

1. **完整简体中文界面**：菜单栏、苹果菜单、程序坞右键菜单、启动台与 Apps 窗口、设置面板、Wi-Fi 弹层、
   电池与无线设备弹层、日历弹层、桌面小组件、圣诞主题全部中文化。
2. **中文日期格式**：`2026年12月2日 星期三`、`2026年12月`、`周三 12月2日 16:53`，星期表头为
   `日 一 二 三 四 五 六`。
3. **自动语言**：设置里可选「简体中文」，Auto 模式在中文 Windows 上自动切换；未翻译的新字符串回落英文，
   不会出现空白或乱码。
4. **字体**：界面仍用 Segoe UI Variable Text，中文由 GDI 字体链接回落到微软雅黑，不用额外装字体。
5. **自主发布**：更新检查和自动更新指向本仓库 Release，不再查询上游；Release 由本仓库编译并校验 SHA-256。
6. **可增量同步上游**：保留 `upstream` 远程与自动同步 workflow，上游的新功能可以持续合并进来。

## 功能

- **程序坞**：指针跟随放大、genie 最小化 / 还原、启动弹跳、运行指示点、悬停标签、红色未读角标、拖拽排序、
  自动隐藏、图标缩小、右键窗口列表、拖文件到图标打开、废纸篓、最近使用、下载堆栈。
- **菜单栏**：前台应用名与 File / Edit / View / Window / Help 菜单、电池（功率拆分）、Wi-Fi 扫描与连接、
  控制中心、Spotlight 搜索、时钟与日历、通知区图标收纳、AI 用量（Claude Code / Codex）。
- **Liquid Glass**：程序坞底板实时抓取身后窗口并做边缘折射，不是模糊壁纸。
- **Alt+Tab**：macOS 风格，一个应用一个图标，按最近使用排序，`Q` 退出、`H` 最小化、`Esc` 取消。
- **桌面小组件**：模拟时钟、日期、电池环、CPU / 内存 / 磁盘，5 秒刷新且仅在数值变化时重绘。
- **性能**：空闲约 0.03% CPU（单核约 1%），私有内存约 117 MB；全屏游戏时两条 AppBar 自动隐藏并停掉渲染循环。

更多实现细节（Liquid Glass 抓屏、genie 网格、未读角标、电池功率推算）见上游 README 的
[How it works](README.md#how-it-works)。

## 安装

**下载安装包（推荐）**

到 [Releases](https://github.com/3tarl1ght/macdock-chinese/releases) 下载最新的 `macdock.exe` 和
`macdock.exe.sha256`，用 `Get-FileHash .\macdock.exe -Algorithm SHA256` 核对后直接运行。
仅支持 Windows 11，单文件、无运行时依赖。

**自行编译**

需要 Windows 11 和 Rust：

```powershell
rustup default stable-x86_64-pc-windows-gnu
git clone https://github.com/3tarl1ght/macdock-chinese.git
cd macdock-chinese
cargo build --release
.\target\release\macdock.exe
```

产物约 1.9 MB。首次编译要几分钟，因为要编译依赖。

## 使用

- 运行后自动隐藏 Windows 任务栏并接管为程序坞；退出用菜单栏最左侧 Windows 标志里的「退出 MacDock」，
  任务栏会自动恢复。
- 进程被强杀、任务栏没回来时，执行 `macdock.exe --restore`。
- 开机自启：菜单栏 Windows 标志 →「登录时打开 MacDock」。
- 配置文件在 `%APPDATA%\MacDock\config.json`（首次运行生成），`Language` 填 `zh` 为简体中文、
  `auto` 跟随系统、`en` 英文。

常用配置项：

| 键 | 默认 | 作用 |
| --- | --- | --- |
| `Language` | `auto` | `zh` 简体中文 / `en` 英文 / `auto` 跟随系统 |
| `Pinned` | 系统默认 | 程序坞项目，支持 `shell:AppsFolder\…`、`.lnk`、`.exe`、`macdock:apps` |
| `IconSize` / `Magnify` | `52` / `1.75` | 静止图标大小 / 指针下的放大倍数 |
| `AutoHide` | `false` | 指针碰到屏幕底边才滑出 |
| `Genie` | `true` | genie 最小化与还原 |
| `MenuBar` | `true` | 顶部菜单栏 |
| `HideTaskbar` | `true` | 运行时隐藏 Windows 任务栏 |
| `AppSwitcher` | `false` | macOS 风格 Alt+Tab（`false` 用回 Windows 的） |

## 跟随上游更新

上游继续开发，本仓库以「合并上游 master」的方式增量同步，不重写历史：

```powershell
git remote add upstream https://github.com/GodrezJr2/MacDock.git   # 只需执行一次
git fetch upstream
git log --oneline HEAD..upstream/master      # 先看上游新增了什么
git merge upstream/master                    # 合并
git push origin master
```

冲突通常只出现在这几处，按「保留中文化 + 接受上游逻辑」处理：

| 文件 | 冲突原因 |
| --- | --- |
| `Cargo.toml` | 版本号（本仓库是 `<上游版本>-cn<N>`） |
| `CHANGELOG.md` | 两边都在顶部加小节 |
| `README.md` | 本仓库顶部加了中文分支提示 |
| `src/update.rs` | 更新源指向本仓库而不是上游 |
| `src/i18n.rs` 等界面文件 | 上游改了字符串，本仓库有中文条目 |

也可以完全不手动：仓库里的 [`.github/workflows/upstream-sync.yml`](.github/workflows/upstream-sync.yml)
每周一自动拉取上游并开一个 PR；上游改动和中文改动撞车时该任务会失败，再按上表本地合并。
本地辅助脚本：[`tools/sync-upstream.ps1`](tools/sync-upstream.ps1)。

## 版本号与发版

版本号规则：`<上游版本>-cn<N>`。基于上游 0.6.1 的第一个自行发布版是 `0.6.2-cn1`；同步到上游 0.7.0 后是
`0.7.0-cn1`，同一上游版本内再发一版就是 `0.7.0-cn2`。这样既不和上游 tag 撞名，应用内更新比较版本时也按
主版本号递增。

发版步骤：

```powershell
# 1. 改 Cargo.toml 的 version，并在 CHANGELOG.md 顶部加同版本小节（Release 说明取自这里）
# 2. 提交后打 tag 推上去，GitHub Actions 自动编译、生成校验和、发布 Release
git tag v0.6.2-cn1
git push origin master --tags
```

`.github/workflows/release.yml` 会校验 tag 与 `Cargo.toml` 版本一致，构建 `macdock.exe` 和
`macdock.exe.sha256` 后发布。应用内「检查更新」读取的正是这个 Release，资产名必须保持 `macdock.exe`。

## 已知限制

- 上游只在一台机器上测过（Windows 11、2560×1600、125% 缩放、NVIDIA 显卡），其他环境可能有粗糙的地方。
- 菜单栏只在主显示器；副屏程序坞需要在设置里打开。
- `^` 托盘弹层打开时，新启动的 WinUI 3 应用可能起不来（托盘宿主临时注册了自己的 `Shell_TrayWnd`）。
- GPU 功耗拆分需要 NVIDIA 显卡，没有时只显示 CPU 与其余部分。

## 许可与致谢

- 原始项目：[GodrezJr2/MacDock](https://github.com/GodrezJr2/MacDock)，作者 Jayson Christopher Lim，**MIT 协议**。
- 本分支同样以 MIT 发布，[`LICENSE`](LICENSE) 中保留原始版权声明与 MIT 全文，并追加本分支的版权行。
- `macOS`、`Dock` 是 Apple Inc. 的商标。本项目为独立项目，与 Apple、与上游作者均无隶属或背书关系。
- 本仓库仅供学习交流，不提供任何商业授权或商业支持；如需商用，请自行评估并遵守上游 MIT 条款。
  该声明是维护者的意愿说明，不改变、也不额外限制 MIT 许可证授予任何人的权利。

## 免责声明

软件按「现状」提供，不附带任何明示或暗示的担保。隐藏任务栏、接管窗口动画等行为会修改系统状态，
请在理解风险后使用；因使用本软件造成的任何损失，作者与维护者不承担责任。