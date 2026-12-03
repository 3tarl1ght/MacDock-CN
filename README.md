> **MacDock 中文版 · MacDock-CN**　macOS 风格 Windows 11 程序坞的简体中文分支，由
> [3tarl1ght](https://github.com/3tarl1ght) 维护，**非官方版本**，与原作者 Jayson Christopher Lim、Apple Inc.
> 均无隶属关系。本仓库是独立仓库（非 GitHub fork），通过 `upstream` 远程增量合并上游改动。
> 安装包只从本仓库 [Releases](https://github.com/3tarl1ght/MacDock-CN/releases) 下载，
> 由本仓库 GitHub Actions 自行编译并附 SHA-256 校验。原始代码为 MIT 协议，保留原作者版权声明；
> 本项目仅供学习交流，请勿用于商业用途。

<div align="center">

# MacDock 中文版

**macOS 风格的 Windows 11 程序坞与菜单栏。**
Rust + 原生 Win32 从零写起，不用 Windhawk，也不改 Explorer。

<img src="docs/film.webp" alt="MacDock 运行在 Windows 11 上：程序坞在指针下放大，窗口以 genie 效果缩进图标，随后菜单栏展开电池与控制中心" width="100%">

<sub>每一帧都截自同一段 Windows 11 笔记本录屏。高清版：<a href="docs/macdock.mp4">docs/macdock.mp4</a></sub>

<br>

![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?logo=windows11&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-stable-CE422B?logo=rust&logoColor=white)
![Win32](https://img.shields.io/badge/UI-Win32%20%2B%20tiny--skia-6E4FB8)
![License: MIT](https://img.shields.io/badge/license-MIT-34C759)

</div>

---

## 本分支做了什么

本仓库不是简单翻译一遍界面，除了中文化还修了上游几个实际用起来会碰到的问题，并把发布、更新、同步都改成了自己维护。

### 功能与修复

| 类型 | 内容 |
| --- | --- |
| 中文化 | 菜单栏、苹果菜单、程序坞右键菜单、启动台与 Apps 窗口、设置面板、Wi-Fi 弹层、电池与无线设备弹层、日历弹层、桌面小组件、圣诞主题全部翻译；Auto 模式在中文 Windows 上自动切换，未翻译的新字符串回落英文，不会出现空白或乱码 |
| 中文排版 | 日期改成中文语序（`2026年12月2日 星期三`），星期表头为 `日 一 二 三 四 五 六`；界面字体仍是 Segoe UI Variable Text，中文由 GDI 字体链接回落到微软雅黑，不用额外装字体 |
| 修复 | 中文和印尼语下控制中心仍显示英文：Wi-Fi、蓝牙、深色模式、电源模式、显示器、声音及其状态（开 / 关 / 不可用 / 正在打开 / 电源模式名称）改走翻译表，托盘弹层的标题与加载、空列表提示同样处理 |
| 修复 | 开关托盘弹层会让 Wallpaper Engine 重建壁纸，桌面闪一下。现在和 Lively 一样把它的渲染进程排除在弹层的 `TaskbarCreated` 广播之外，托盘图标仍留给 Explorer |
| 修复 | 全新安装时给本机没有的应用（比如没装 Discord 的电脑）也放图标，留出空白槽位。首次运行只保留本机能打开的默认图标，图标暂时读不出来时下次刷新重试，而不是一直空白到重启 |
| 修复 | 纯白图标（打包应用给深色任务栏准备的那套，比如 Codex 的 `Square44x44Logo.targetsize-256_altform-unplated.png`）画在近白色方块上完全没有对比度。这类图标改用深色底板，彩色和深色图标仍用浅色底 |
| 默认值 | 全新安装与「恢复默认」时，菜单栏 AI 用量、最近使用应用、macOS 风格 Alt+Tab 默认关闭，贴合原生 macOS 的观感 |
| 发布 | 更新检查与自动更新指向本仓库 Release，不再查询、也不再下载上游的 `macdock.exe`；Release 由本仓库 GitHub Actions 编译并生成 `macdock.exe.sha256` |

### 仓库与发布

- 版本号规则 `<上游版本>-cn<N>`（例如基于上游 0.6.1 的首个版本是 `0.6.2-cn1`），不和上游 tag 撞名。
- `LICENSE` 保留原作者版权声明与 MIT 全文，只追加本分支的版权行。
- 保留 `upstream` 远程，并提供 `tools/sync-upstream.ps1` 与每周自动开 PR 的
  [`.github/workflows/upstream-sync.yml`](.github/workflows/upstream-sync.yml)，上游的新功能可以持续合并进来。
- 完整改动记录见 [CHANGELOG.md](CHANGELOG.md)。

## 改动前后

同一台笔记本、同一张壁纸，间隔一分钟。

<table>
<tr>
<td width="50%"><img src="docs/before.jpg" alt="Windows 11 原生桌面，默认任务栏"></td>
<td width="50%"><img src="docs/after.jpg" alt="同一个桌面换成 MacDock：顶部菜单栏、右上角桌面小组件、底部液态玻璃程序坞"></td>
</tr>
<tr>
<td align="center"><sub>Windows 11 原生任务栏</sub></td>
<td align="center"><sub>MacDock：菜单栏、桌面小组件、液态玻璃程序坞</sub></td>
</tr>
</table>

## 本轮新增

| | |
| --- | --- |
| **Apps 窗口** | macOS 26 里取代启动台的那个窗口：液态玻璃面板，搜索框边打字边出结果，带分类标签、最近使用和全部已安装应用。点程序坞或菜单栏里的 Apps 图标即可打开；全屏启动台仍可在设置里切换 |
| **Spotlight** | 菜单栏的放大镜或 **Alt+Space**：一个玻璃胶囊，输入时逐步展开结果，先应用、后网页搜索 |
| **设置窗口** | 悬浮的 Mac 风格窗口，每个选项都带红绿灯按钮，含动画速度，界面可选英文、印尼文、简体中文 |
| **液态玻璃程序坞** | 底板显示身后真实的窗口（实时抓取），边缘像 macOS 26 那样向内弯折，不是一张模糊壁纸 |
| **Alt+Tab 像 Cmd+Tab** | 一个应用一个图标，最近的在前，深色磨砂面板。快速轻点直接切回上一个应用，面板都不出现 |
| **拖文件、小组件、最近使用** | 文件拖到应用图标上用它打开，拖到废纸篓即删除；桌面小组件；最近 3 个应用和废纸篓旁的下载堆栈 |

<img src="docs/switcher.jpg" alt="Alt+Tab 切换器：终端、任务管理器、Discord（选中）、文件资源管理器和 Chrome 排在深色磨砂面板上" width="100%">

## 功能一览

<table>
<tr>
<td width="50%" valign="top">

### 程序坞
<img src="docs/dock-glass.jpg" alt="液态玻璃程序坞：固定应用、Chrome 与 Discord 的未读角标、分隔线后的最近应用，以及废纸篓">

- **放大**跟随指针（余弦衰减，逐帧平滑）
- **genie 效果**：窗口缩进应用图标，还原时再放出来
- 启动**弹跳**，应用请求注意时也会跳
- 运行指示点、悬停名称、红色**未读角标**
- 拖动排序、拖出移除，右键看窗口列表、Keep in Dock、在资源管理器中显示、退出
- **自动隐藏**，程序坞贴到屏幕边缘后图标会自动缩小
- 图标放在 macOS 风格圆角方块上；右键 → **更改图标…** 可换成自己的图片
- **拖文件**到应用图标上用该应用打开，拖到废纸篓则删除
- 分隔线后的**最近应用**（最近退出的 3 个），以及废纸篓旁的**下载堆栈**

</td>
<td width="50%" valign="top">

### genie 效果
<img src="docs/genie.png" alt="一个 Visual Studio Code 窗口在最小化途中弯折进它的程序坞图标">

被最小化的窗口先按原始分辨率截图，再由 GPU 画成 128 行网格（Direct3D 11、4x MSAA、mipmap），
带圆角和柔和阴影，像真实窗口一样，然后被挤压、倒进它的图标里。每一帧都对齐显示器的刷新节奏，
144 Hz 下步进均匀。程序坞一次最小化或还原某个应用的所有窗口时，每个窗口各有一条 genie，
依次倒进（和倒出）图标。从程序坞还原时倒放这段动画，并溶解进真实窗口。MacDock 运行期间会关掉
Windows 自带的最小化动画，退出时恢复。

</td>
</tr>
<tr>
<td width="50%" valign="top">

### 电池：真实数字
<img src="docs/battery.png" alt="电池弹层：7%，电池端实测总功耗 55 W，拆成 CPU 12 W、GPU 关闭、其余 43 W">

电量、剩余时间、损耗与循环次数，以及功率都花在哪：CPU 封装功耗取自 Windows 的能耗计量
（RAPL，不需要管理员权限），NVIDIA GPU 功耗取自 NVML，剩下的是其余部分。用电池时总量是实测的；
插电时没有东西测输入功率，就用 MacDock 在拔电期间学到的「其余」值来估算。

</td>
<td width="50%" valign="top">

### 控制中心
<img src="docs/control-center.png" alt="控制中心弹层：Wi-Fi、蓝牙、深色模式、电源模式、屏幕亮度和音量">

Wi-Fi 与蓝牙开关、深色模式、Windows 电源模式、亮度和音量，外加正在播放的媒体。旁边还有：
一个能扫描并连接网络的 Wi-Fi 菜单，以及一个 `^` 项目，用来收纳通知区域的图标（Discord、Steam 等）。

</td>
</tr>
</table>

### 菜单栏

- 前台应用名加粗显示，带 **File / Edit / View / Window / Help** 菜单，点击会把真实快捷键
  （Ctrl+S、Ctrl+Z 等）发给该应用
- 系统菜单里有「自动隐藏程序坞」「退出 MacDock」和 **检查 MacDock 更新…**。MacDock 启动时和每 6 小时
  向 GitHub 查一次最新版本（只访问 `api.github.com`，不会自行下载任何东西）；有新版本时 Logo 上出现蓝点，
  菜单里显示 **有可用更新**。点它安装：下载该 Release 的 `macdock.exe`，用 `macdock.exe.sha256` 校验，
  替换掉正在运行的那个（不管它在哪），然后重启。点 **No** 则改为打开 Release 页面
- 电池、Wi-Fi、**Spotlight** 搜索、控制中心和时钟；点时钟展开**日历**（月视图，方向键或滚轮翻月，
  下面还有通知中心与日期时间设置入口）
- Claude Code 与 Codex 的 **AI 用量**：一个圆环，显示最接近用完的那条限额和实时消耗速率（tok/s）。
  弹层里给出 5 分钟、30 分钟和最近 24 小时的 tok/s，每条限额每 5 / 30 分钟用掉的点数、按当前速度
  何时会撞线，以及最近 30 分钟烧过 token 的每个会话（标题、项目、模型、分支、各自的 tok/s）。
  数据读自两个 agent 的本地日志（`~/.claude/projects`、`~/.codex/sessions`），默认不向任何地方发送。
  Codex 自己上报限额；Claude Code 不上报：打开 `ClaudeUsageOAuth` 可以用 Claude Code 自己的登录态
  从 Anthropic 读真实的 5 小时与每周限额（每 2 分钟一次，只连 api.anthropic.com，MacDock 不会刷新 token），
  或者用 `ClaudeLimit5h` 按本地 token 估算。

### Alt+Tab，macOS 的方式

- 按住 Alt 点 Tab（Shift+Tab 或方向键往回走），松开 Alt 完成切换。一个应用一个图标，不是一窗口一个，
  按最近使用排序，选中项下方显示应用名
- **Esc** 取消，**Q** 退出选中应用，**H** 最小化它；鼠标悬停即选中、点击即切换
- 快速轻点直接切回上一个应用，面板完全不出现
- 跑在自己的线程上，用低级键盘钩子，所以程序坞不会让它卡顿。设 `"AppSwitcher": false` 可关掉，
  换回 Windows 自带的切换器

### 桌面小组件

<img src="docs/widgets.jpg" alt="桌面小组件：模拟时钟、11 月 21 日星期六、充电中 53% 的电池环、CPU 内存与磁盘条，位于菜单栏下方">


- 桌面右上角四个 macOS 风格小组件：模拟时钟、今天日期、电池环和 CPU / 内存 / 磁盘条，
  底板是用你的壁纸做成的磨砂液态玻璃
- 和 macOS 一样，它们待在所有窗口下面；点一下打开时钟、日历、电池设置或任务管理器
- 每 5 秒重绘一次，而且只在数值真的变了才画

### 它不挡路

- 程序坞和菜单栏是真正的 **AppBar**：最大化窗口会在它们前面停下。
- 全屏游戏时两者一起隐藏，渲染循环休眠，鼠标钩子摘掉。在作者那台笔记本上，游戏在前台时实测
  0.00% CPU、17 MB 工作集。
- 桌面空闲时：0.03% CPU（约单核 1%）、约 117 MB 私有内存。这些内存大部分来自液态玻璃与 GPU genie
  共用的那一个 Direct3D 设备（光 Intel 核显驱动就为它预留约 50 MB）；0.1 版本只有 13 MB，因为没有实时玻璃。
  没有东西在动就不重绘（见[性能](#性能)）。

## 安装

**下载安装包：** 到本仓库的 [最新 Release](https://github.com/3tarl1ght/MacDock-CN/releases/latest)
下载 `macdock.exe` 直接运行，只支持 Windows 11，不用装别的东西。每个版本都由 GitHub Actions 从对应 tag 编译，
各版本改了什么见 [CHANGELOG.md](CHANGELOG.md)。

**从源码编译：** 需要 Windows 11 和 Rust，按顺序来：

1. 从 [rustup.rs](https://rustup.rs) 安装 Rust（运行 `rustup-init.exe`，一路默认）。
2. 切到 GNU 工具链，这样不用装 Visual Studio Build Tools：
   ```powershell
   rustup default stable-x86_64-pc-windows-gnu
   ```
3. 开一个新终端，编译并运行：
   ```powershell
   git clone https://github.com/3tarl1ght/MacDock-CN.git
   cd MacDock-CN
   cargo build --release
   .\target\release\macdock.exe
   ```

首次编译要几分钟，因为要编译依赖。

产物是单个约 1.9 MB 的 exe，没有运行时依赖，复制到哪都能跑。

MacDock 运行时会隐藏 Windows 任务栏，退出时自动恢复。

- **退出：** 菜单栏最左侧的 Windows 标志 → **退出 MacDock**
- **进程被强杀**、任务栏没回来：执行 `macdock.exe --restore`
- **开机自启：** 菜单栏 Windows 标志 → **登录时打开 MacDock**

## 配置

设置保存在 `%APPDATA%\MacDock\config.json`，首次运行时生成。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `Pinned` | 资源管理器、Apps、Chrome、Outlook、终端、VS Code、Discord、设置 | 程序坞项目：`shell:AppsFolder\<AppID>`、`.lnk`、`.exe`，或 Apps 项用的 `macdock:apps` |
| `LaunchpadStyle` | `"apps"` | Apps 图标打开什么：`"apps"`（macOS 26 的 Apps 窗口）或 `"classic"`（全屏启动台） |
| `IconSize` | `52` | 静止状态图标大小，单位像素 |
| `Magnify` | `1.75` | 指针下图标相对静止大小的倍数 |
| `AutoHide` | `false` | 指针碰到屏幕底边才把程序坞滑出来 |
| `Genie` | `true` | genie 最小化与还原 |
| `IconTiles` | `true` | 每个图标放在圆角方块上 |
| `Badges` | `true` | 红色未读角标 |
| `MenuBar` | `true` | 显示菜单栏 |
| `TrayIcons` | `true` | 把通知区域图标收进 `^` 项目后面 |
| `HideTaskbar` | `true` | MacDock 运行时隐藏 Windows 任务栏 |
| `DesktopWidgets` | `true` | 桌面上的时钟、日期、电池与系统小组件 |
| `DownloadsStack` | `true` | 废纸篓旁的下载文件夹项 |
| `SecondaryDocks` | `true` | 副屏也显示程序坞（设置里也能开关） |
| `DownloadsFolder` | 你的下载文件夹 | 堆栈列出的目录，不是 Windows 下载文件夹时改这里 |
| `ShowRecents` | `true` | 分隔线后最近退出的 3 个应用 |
| `AppSwitcher` | `false` | macOS 风格 Alt+Tab（关掉用 Windows 自带的） |
| `IconOverrides` | `{}` | 项目 → 用作图标的图片或 exe（右键 → 更改图标… 写入） |
| `AiUsage` | `true` | 菜单栏的 Claude Code / Codex 用量项（任一有日志才出现） |
| `ClaudeUsageOAuth` | `false` | 用 `~/.claude/.credentials.json` 里的登录态，从 `api.anthropic.com/api/oauth/usage` 读 Claude 真实的 5 小时 / 每周限额 |
| `ClaudeLimit5h` | `null` | 5 小时 Claude 时段算作 100% 的 token 数（输入 + 缓存写入 + 输出） |

崩溃时会写 `%APPDATA%\MacDock\panic.log`，并且仍会把任务栏恢复回去。

## 实现原理

<details>
<summary><b>没有模糊 API 怎么做液态玻璃</b></summary>

Windows 对分层窗口忽略窗口区域，所以圆角底板后面的系统模糊会显示成黑方块或灰方块。MacDock 干脆自己画玻璃：
用 Windows Graphics Capture 实时抓取底板下的窗口（一个窗口一路抓取，没有窗口的地方用壁纸），
底板把它们画得接近清晰，只在边缘像透镜一样向内弯折，顶部加一道高光边。抓取最多每秒重绘 30 次，
所以程序坞后面放视频时每秒大约只花 0.1 秒 CPU。
</details>

<details>
<summary><b>不闪的 genie</b></summary>

标题栏最小化时，一个跑在独立线程上的低级鼠标钩子会在最小化按钮按下时就看到动作，MacDock 用一份新截图
预先画好第一帧；松开鼠标时直接从钩子里显示覆盖层，所以窗口消失的瞬间动画已经在了。网格画进
DirectComposition 交换链，动画时间取自 DWM 的垂直同步时钟，而不是「这一帧碰巧什么时候跑」，因此不会有
帧早到或晚到。被别的窗口挡住的窗口用 `PrintWindow` 读（每个约 12–22 ms，并行做），所以「全部最小化」
也能给它们做动画。最小化窗口的截图会存到磁盘，重启前就最小化的窗口在还原时依然有动画。
</details>

<details>
<summary><b>未读角标</b></summary>

任务栏把应用角标攥在自己手里，所以这里的数量取两者较大值：窗口标题里的 `(N)` 前缀，以及你上次把应用
切到前台之后到达的操作中心通知（通过系统自带的 `winsqlite3.dll` 读通知数据库）。
</details>

<details>
<summary><b>笔记本不报电池功率怎么办</b></summary>

电池驱动只知道电池这一侧：用电池时放电速率就是整机功耗，插电时没有任何东西测输入。MacDock 通过 Windows
的能耗计量接口读 CPU 封装能量、通过 NVML 读 GPU 功耗，再在拔电期间学习其余部分（屏幕、内存、SSD、风扇）。
传感器都在 UI 线程之外读，休眠中的 NVIDIA GPU 就让它继续睡，不会每秒被叫醒。
</details>

## 已知限制

- 上游只在一台机器上开发和测试：Windows 11 笔记本、2560×1600、125% 缩放、NVIDIA 显卡。其他环境可能有
  粗糙的地方，欢迎提 issue。
- 菜单栏只在主显示器上。设置里打开 **副屏显示程序坞** 后副屏才有程序坞；MacDock 运行期间其他显示器没有任务栏。
- `^` 托盘弹层打开时，此刻启动的 WinUI 3 应用可能起不来，因为托盘宿主注册了自己的 `Shell_TrayWnd`。
  这个宿主只在弹层打开时运行。
- GPU 功耗拆分需要 NVIDIA 显卡，没有的话只显示 CPU 和其余部分。

## 性能

MacDock 最早是 C# / WPF on .NET 10，为了更轻才重写成 Rust（原生 Win32、tiny-skia、通过 `windows` crate
用 WinRT）。在同一台笔记本上测（32 逻辑核、插电）：冷启动、空闲 20 秒，然后脚本在程序坞上扫 10 秒。
CPU 是整机占比，和任务管理器显示的一致；32 核下这个数很小，所以括号里给出换算成单核的负载
（4 核笔记本上，任务管理器显示的数字约为前一个数的 8 倍）。

| | C# / WPF | Rust 0.1 | Rust 0.4.2 | Rust 0.5.1 | Rust 0.5.2 |
| --- | --- | --- | --- | --- | --- |
| 私有内存 | 320-379 MB | 12.9 MB | 91.7 MB | 117 MB | 117 MB |
| 空闲 CPU | 0.04-0.6%（单核 1-19%） | 0% | 0.03%（单核 1%） | 0.05-0.09%（单核 1.5-3%） | 0.03-0.04%（单核 0.9-1.2%） |
| 放大时 CPU | 2.0-2.3%（单核 64-74%） | 1.65%（单核 53%） | 1.38%（单核 44%） | 1.50-1.58%（单核 48-50%） | 1.39-1.52%（单核 45-49%） |
| 线程数 | 21-26 | 11 | 38 | 27-28 | 28-29 |
| 磁盘占用 | 30 MB + .NET 运行时 | 1.1 MB exe | 1.66 MB exe | 1.79 MB exe | 1.81 MB exe |

0.5.1 与 0.5.2 是 2026 年 11 月 27 日背靠背测的，各跑两次，开着同样的应用。0.5.2 不再每 30 秒渲染整个桌面
去检查壁纸，两次扫目录之间只重读最近的 AI 用量日志，网络状态也移出程序坞线程去读。最大的改动没体现在表里：
0.5.1 里任何后台应用只要窗口标题一直在变（比如工作时跑着的 Claude Code 这种带 spinner 的终端），它的程序坞
图标就会无休止地跳，程序坞为它每帧重绘，每秒约 264 ms CPU（四分之一个核）；修好之后每秒约 5 ms。

0.4.2 比 0.1 多做很多事：实时液态玻璃和 GPU genie（一个 Direct3D 设备，占了大部分内存）、Alt+Tab 切换器
和它的键盘钩子、桌面小组件、Apps 窗口和 Spotlight。其中每个要等 Windows 的东西都跑在自己的线程上，
多出来的线程就是这么来的。

genie 的数据来自 144 Hz 面板上 1920x960 窗口的 `genie.log`：一次最小化跑 68-78 帧，平均间隔 7.0-7.9 ms，
提交一帧大约花 0.1 ms CPU（网格由 GPU 画）。

C# 版本保留在 tag [`csharp-final`](https://github.com/GodrezJr2/MacDock/tree/csharp-final)。

## 跟随上游更新

上游还在继续开发，本仓库以「合并上游 master」的方式增量同步，不重写历史：

```powershell
git remote add upstream https://github.com/GodrezJr2/MacDock.git   # 只需执行一次
git fetch upstream
git log --oneline HEAD..upstream/master      # 先看上游新增了什么
git merge upstream/master                    # 合并
git push origin master
```

也可以用现成脚本：`powershell -ExecutionPolicy Bypass -File .\tools\sync-upstream.ps1`（加 `-Check` 只看不动）。
仓库里的 [`.github/workflows/upstream-sync.yml`](.github/workflows/upstream-sync.yml) 每周一 03:00 UTC 自动
拉上游并开 PR；上游改动和中文改动撞车时该任务会失败，等你本地合并。

> **别 `git push --tags`。** `git fetch upstream` 会把上游的 `v0.1.0`…`v0.7.0` 一路 tag 拉进本地，全推上去会
> 把上游 tag 复制到本仓库。平时只推自己的 `v*-cn*` tag；Release workflow 也只对 `v*-cn*` 触发。
> 已经推错了就用 `git push origin :refs/tags/v0.7.0` 删掉。

冲突通常只出现在这几处，按「保留中文化 + 接受上游逻辑」处理：

| 文件 | 冲突原因 |
| --- | --- |
| `Cargo.toml` | 版本号（本仓库是 `<上游版本>-cn<N>`） |
| `CHANGELOG.md` | 两边都在顶部加小节 |
| `README.md` | 本文件是中文版，上游改的是英文原文 |
| `README.upstream.md` | 上游英文原文的对照副本，直接整份换成上游最新版 |
| `src/update.rs` | 更新源指向本仓库而不是上游 |
| `src/i18n.rs` 等界面文件 | 上游改了字符串，本仓库有中文条目 |

## 版本号与发版

版本号规则：`<上游版本>-cn<N>`。基于上游 0.6.1 的第一个自行发布版是 `0.6.2-cn1`；同步到上游 0.7.0 后是
`0.7.0-cn1`，同一上游版本内再发一版就是 `0.7.0-cn2`。这样既不和上游 tag 撞名，应用内更新按主版本号比较时
也能正确判断新旧。

发版步骤：

```powershell
# 1. 改 Cargo.toml 的 version，并在 CHANGELOG.md 顶部加同版本小节（Release 说明取自这里）
# 2. 提交后单独推自己的 tag（不要加 --tags，会把上游 tag 一起推上去）
git tag v0.6.2-cn2
git push origin master
git push origin v0.6.2-cn2
```

[`.github/workflows/release.yml`](.github/workflows/release.yml) 会校验 tag 与 `Cargo.toml` 版本一致，
构建 `macdock.exe` 和 `macdock.exe.sha256` 后发布。应用内「检查更新」读的就是这个 Release，
资产名必须保持 `macdock.exe`。

## 更新日志

| 版本 | 日期 | 要点 |
| --- | --- | --- |
| [0.6.2-cn3](https://github.com/3tarl1ght/MacDock-CN/releases/tag/v0.6.2-cn3) | 2026-12-03 | 仓库迁出 fork 改为独立仓库 `MacDock-CN`；菜单栏输入语言指示、电池小组件防抖、动态壁纸跟随；更新检查按 `-cnN` 比较 |
| [0.6.2-cn2](https://github.com/3tarl1ght/MacDock-CN/releases/tag/v0.6.2-cn2) | 2026-12-02 | 补齐 AI 用量与电池弹层、Wi-Fi 状态、菜单栏对话框、更新器错误提示的中文；小组件与电池菜单补词条；时长格式随语言变化 |
| [0.6.2-cn1](https://github.com/3tarl1ght/MacDock-CN/releases/tag/v0.6.2-cn1) | 2026-12-02 | 首个自行发布版：完整简体中文界面、中文日期、控制中心与托盘弹层的翻译修复、空白图标位与纯白图标修复、更新源自托管、自行编译 Release |
| [0.6.1](https://github.com/GodrezJr2/MacDock/releases/tag/v0.6.1) | 2026-12-02 | 上游版本：程序坞加入无线设备电量小组件 |
| [0.6.0](https://github.com/GodrezJr2/MacDock/releases/tag/v0.6.0) | 2026-11-28 | 上游版本 |

完整记录见 [CHANGELOG.md](CHANGELOG.md)。

## 致谢

- 上游作者 [@GodrezJr2](https://github.com/GodrezJr2)（Jayson Christopher Lim），以及参与上游的贡献者。
- macOS 与 Dock 是 Apple Inc. 的商标。MacDock 是独立项目，与 Apple 没有隶属或背书关系；本分支同样如此。

## 许可

[MIT](LICENSE)。本分支保留原始版权声明与 MIT 全文，并追加了自己的版权行。
本仓库仅供学习交流，不提供商业授权或商业支持；该声明是维护者的意愿说明，不改变、也不额外限制 MIT
许可证授予任何人的权利。