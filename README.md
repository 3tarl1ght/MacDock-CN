<div align="center">

# MacDock 中文版

**macOS 风格的程序坞、菜单栏和桌面小组件，跑在 Windows 11 上。**

Rust + 原生 Win32 写成，不用 Windhawk，也不修改 Explorer，只有一个 exe。

![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?logo=windows11&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-stable-CE422B?logo=rust&logoColor=white)
![Win32](https://img.shields.io/badge/UI-Win32%20%2B%20tiny--skia-6E4FB8)
![License: MIT](https://img.shields.io/badge/license-MIT-34C759)
![简体中文](https://img.shields.io/badge/%E8%AF%AD%E8%A8%80-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-E60012)

</div>

> **MacDock-CN** 是一个把 macOS 体验带到 Windows 11 的开源项目：程序坞、菜单栏、桌面小组件，
> 全部用 Rust + 原生 Win32 写成。安装包只从本仓库 [Releases](https://github.com/3tarl1ght/MacDock-CN/releases)
> 下载，由 GitHub Actions 编译并附 SHA-256 校验。本项目仅供学习交流，维护者不提供商业授权或商业支持。

---

## 界面

<table>
<tr>
<td width="58%" valign="top">
<img src="docs/settings.png" alt="MacDock 设置窗口：程序坞、动画、菜单栏与桌面、通用四组选项，全部为简体中文" width="100%">
<br><sub>设置窗口</sub>
</td>
<td width="42%" valign="top">
<img src="docs/control-center.png" alt="控制中心：Wi-Fi、蓝牙、深色模式、电源模式的程序坞同款液态玻璃模块，以及带白色圆钮的亮度和音量细轨滑杆，下面是正在播放卡片" width="100%">
<br><sub>控制中心</sub>
<br><br>
<img src="docs/wifi.png" alt="Wi-Fi 弹层：Home 5G 已连接，下面列出其他网络" width="100%">
<br><sub>Wi-Fi 弹层</sub>
</td>
</tr>
</table>

<div align="center">
<img src="docs/widgets.png" alt="桌面小组件：时钟、日期、日历、电池、系统、倒计时、正在播放、AI 用量、备忘录、任务和天气" width="780">
<br><sub>桌面小组件</sub>
</div>

## 功能

### 程序坞

- 图标在指针下**放大**（余弦衰减，逐帧平滑），鼠标移开后自然回落
- **Genie 效果**：窗口最小化时折进自己的图标，还原时再放出来；可以关掉换回 Windows 动画
- 启动弹跳、运行指示点、悬停显示应用名、红色**未读角标**
- 拖动排序、拖出移除；右键菜单里可以看窗口列表、Keep in Dock、在资源管理器中显示、退出
- **自动隐藏**：指针碰到屏幕底边才滑出来，贴边后图标自动缩小
- 图标放在 macOS 风格圆角方块上；右键 → **更改图标…** 可以换成自己的图片
- 把文件**拖到应用图标**上用该应用打开，拖到**废纸篓**则删除
- 分隔线后的**最近应用**（最近退出的 3 个）、废纸篓旁的**下载堆栈**、无线设备电量图标

### 菜单栏

- 前台应用名加粗显示，带 **文件 / 编辑 / 显示 / 窗口 / 帮助** 菜单，点击会把真实的快捷键
  （Ctrl+S、Ctrl+Z 等）发给该应用
- 栏本身和 macOS 27 一样完全透明，不再铺整条底色；每 2 秒采样栏所在位置的真实像素，暗壁纸切白色文字并加柔和阴影，亮壁纸切黑色，动态壁纸也能跟上
- 菜单栏右侧：电池、Wi-Fi、**聚焦搜索**、控制中心、时钟；点时钟展开**日历**（月视图，方向键或滚轮翻月）
- **输入语言指示**：中文 `中`、英文 `ENG`、日文 `あ`、韩文 `한`；点一下直接切换前台应用的键盘布局，
  系统只装了中文时会自动补一个标准美式键盘，再点切回中文
- **AI 用量**圆环：显示最接近用完的那条限额和实时 tok/s
- 系统菜单里有「自动隐藏程序坞」「登录时打开 MacDock」「检查 MacDock 更新…」和「退出 MacDock」

### 控制中心与系统弹层

- 控制中心是程序坞同款的液态玻璃独立模块：Wi-Fi、蓝牙、深色模式、电源模式、亮度和音量各自成块，
  暗壁纸透出壁纸颜色、白色文字，后面是白底窗口或浅壁纸时自动切浅色磨砂、深色文字；细轨滑杆 +
  自适应圆钮，边缘有折射、色散和内外两层描边
- 菜单栏下拉面板（Wi-Fi、后台应用、电池、日历、AI 用量）和右键菜单都是打开时抓取背景做模糊的
  磨砂玻璃，深色文字；悬停使用实心蓝色选中条和白色文字
- Wi-Fi 菜单可以扫描并连接网络；`^` 项目用来收纳通知区域的图标（Discord、Steam 等）
- 电池弹层：电量、剩余时间、损耗、循环次数，以及功率花在哪 —— CPU 封装功耗、NVIDIA GPU 功耗和其余部分

### 桌面小组件

- 12 种小组件：指针时钟、数字时钟、日期、日历、电池、系统、倒计时、正在播放、AI 用量、备忘录、每日任务、天气
- 可以调**列数、大小、玻璃样式**（磨砂 / 清透 / 深色 / 着色 / 鲜明）和摆放位置，支持多套布局
- 和 macOS 一样待在所有窗口下面；点一下打开时钟、日历、电池设置或任务管理器
- 背景玻璃取自当前壁纸，**动态壁纸**也能跟随；定时刷新，数值没变就不重绘

<div align="center">
<img src="docs/edit-widgets.png" alt="编辑小组件：左侧是小组件列表与添加按钮，右侧设置颜色、标签、日期、列数、大小、玻璃样式和位置" width="560">
<br><sub>编辑小组件</sub>
</div>

### Apps 窗口、启动台与聚焦搜索

- **Apps 窗口**：macOS 26 风格的面板，搜索框边打字边出结果，带分类标签、最近使用和全部已安装应用
- 也可以切回**全屏启动台**（设置 → 所有应用 → 全屏）
- **聚焦搜索**：**Alt+Space** 呼出一个玻璃胶囊，先搜应用，再搜网页；中文应用名支持全拼、
  首字母和任意音节（`pgy`、`pu`、`gong`、`yin`/`ying`），并支持常见模糊音

### Alt+Tab 与 Genie

- 按住 Alt 点 Tab（Shift+Tab 或方向键往回走），松开 Alt 完成切换；一个应用一个图标，按最近使用排序
- **Esc** 取消，**Q** 退出选中应用，**H** 最小化它；鼠标悬停即选中、点击即切换
- 快速轻点直接切回上一个应用，面板完全不出现
- 默认关闭，设置里打开「Mac 风格 Alt+Tab」后生效

### AI 用量

- 一个圆环显示最接近用完的限额，弹层里给出 5 分钟、30 分钟和最近 24 小时的 tok/s
- 每条限额列出 5 / 30 分钟用掉的点数、按当前速度何时撞线，以及最近 30 分钟烧过 token 的会话
- 数据读自本机日志（`~/.claude/projects`、`~/.codex/sessions`），默认不向任何地方发送
- 打开 `ClaudeUsageOAuth` 后，用 Claude Code 自己的登录态从 Anthropic 读真实的 5 小时 / 每周限额

<div align="center">
<img src="docs/ai-usage.png" alt="AI 用量弹层：Claude Code 与 Codex 的限额、消耗速率、撞线时间和会话列表" width="320">
<br><sub>AI 用量</sub>
</div>

### 其它细节

- 程序坞和菜单栏是真正的 **AppBar**：最大化窗口会在它们前面停下
- 全屏游戏时两者一起隐藏，渲染循环休眠，鼠标钩子摘掉
- 菜单栏飘雪、圣诞主题（十二月自动开启，也可以手动切换）
- **副屏程序坞**：设置里打开后，每块屏幕都可以有程序坞
- **双击桌面显示桌面**：双击桌面空白处收起所有窗口，再双击还原（默认关闭，设置 → 菜单栏与桌面）
- **天气支持中文城市**：填「镇江」「镇江市」或「江苏省,镇江市」都能识别
- **网易云音乐**：它不发布 Windows 媒体会话，正在播放小组件用窗口标题和音频会话显示歌名、歌手、播放状态，封面来自公开接口；上一首、播放/暂停、下一首通过系统媒体键控制，读不到进度
- 应用内更新：启动时和每 6 小时检查一次本仓库的 Release，下载后校验 SHA-256 再替换

## 主要改进

| 类型 | 内容 |
| --- | --- |
| 修复 | 托盘图标每次更新都重新读取位图；HICON 被回收复用时，WeGame 等图标偶发显示成 USB 或音量图标 |
| 修复 | 后台应用面板固定三行高度，托盘图标加载时不再撑高面板、留下旧面板残影，前两个图标不再反复闪 |
| 修复 | 菜单栏 `中` / `ENG` 直接切换前台应用的键盘布局；系统只有中文时自动加载美式键盘，不再出现按钮点了没反应 |
| 修复 | 后台应用面板里音量、安全中心等白色单色托盘图标在浅色面板上转成深色，彩色图标不变 |
| 修复 | 控制中心玻璃改成 10px 扩散；背景有白底窗口时整套自动切成浅色磨砂 + 深色文字，暗壁纸仍是深色玻璃 + 白字，不再出现一半白一半黑的鬼影 |
| 修复 | 控制中心改用程序坞同款透明液态玻璃、白字和双层描边；音量合成器按钮换成大号手绘箭头；拖动音量不再留下白色圆钮残影 |
| 修复 | 菜单栏每 2 秒采样真实背景亮度，动态壁纸很暗时自动使用白色文字，不再依赖静态壁纸文件 |
| 修复 | 控制中心音乐卡片的上/播放/下一首改成裸图标，去掉三个圆形底板 |
| 新增 | 控制中心改成 macOS 27 浅色 Liquid Glass 独立模块，细轨滑杆、圆形开关、边缘色散和蓝色高亮状态 |
| 新增 | 菜单栏下拉面板与右键菜单改成截取背景模糊的磨砂玻璃；菜单栏本身改回 macOS 27 的完全透明 |
| 修复 | 托盘弹层里微信新消息闪烁会让图标整个消失、网格反复跳动；现在固定格子里按 Windows 原生方式消失再出现，不会重排 |
| 修复 | 图标底板：只有单一明显主色占据大部分面积才取色；多色或浅色图标用白底，中性深色图标用浅灰底，纯白单色图标仍用深色底板 |
| 新增 | 控制中心「声音」右上角的 `›` 按钮打开 Windows 音量混合器；标题、喇叭图标和滑杆都不会误触 |
| 新增 | 音乐小组件在作者下方增加上一首、播放/暂停、下一首按钮；网易云通过系统媒体键控制，播放/暂停图标随状态切换 |
| 修复 | 点击已打开的 Dock 应用只把窗口切到前台，不再重复播放神奇效果；只有窗口确实最小化时才播放恢复动画 |
| 新增 | 应用窗口分类栏增加「全部」，默认选中；点过其他分类后可一键回到所有应用 |
| 新增 | 网易云音乐正在播放显示专辑封面：按歌曲名和歌手匹配公开接口，结果按歌曲缓存；离线或未匹配时保留音符占位图 |
| 中文化 | 菜单栏、系统菜单、程序坞右键菜单、启动台与 Apps 窗口、设置窗口、控制中心、Wi-Fi / 电池 / 日历 / AI 用量弹层、桌面小组件、编辑小组件、天气文案全部翻译；Auto 模式在中文 Windows 上自动切换，未翻译的新字符串回落英文 |
| 中文排版 | 日期改成中文语序（`2026年12月2日 星期三`），星期表头为 `日 一 二 三 四 五 六`；字体仍是 Segoe UI Variable Text，中文由系统字体链接回落到微软雅黑，不用额外装字体 |
| 修复 | 中文和印尼语下控制中心仍显示英文的问题；Wi-Fi、蓝牙、深色模式、电源模式、显示器、声音及其状态全部走翻译表 |
| 修复 | 开关托盘弹层会让 Wallpaper Engine 重建壁纸、桌面闪一下；现在把它的渲染进程排除在弹层的广播之外，托盘图标仍留给 Explorer |
| 修复 | 全新安装时给本机没有的应用也放图标、留空白槽位；现在只保留本机能打开的默认图标，读不出来的图标下次刷新重试 |
| 新增 | 菜单栏输入语言指示；蓝牙设备短暂掉线时电池图标不再反复伸缩；动态壁纸启动慢时程序坞玻璃会重新取样 |
| 发布 | 更新检查与自动更新只指向本项目的 Release；安装包由 GitHub Actions 编译并生成 `macdock.exe.sha256` |

## 安装

**直接下载：** 到 [最新 Release](https://github.com/3tarl1ght/MacDock-CN/releases/latest) 下载
`macdock.exe` 直接运行，只支持 Windows 11，不用安装别的东西。每个版本都由 GitHub Actions 从对应 tag
编译，改了什么见 [CHANGELOG.md](CHANGELOG.md)。

**从源码编译：** 需要 Windows 11 和 Rust：

```powershell
rustup default stable-x86_64-pc-windows-gnu
git clone https://github.com/3tarl1ght/MacDock-CN.git
cd MacDock-CN
cargo build --release
.\target\release\macdock.exe
```

用 GNU 工具链就不需要 Visual Studio Build Tools。首次编译要几分钟，产物是单个不到 2 MB 的 exe，
没有运行时依赖，复制到哪都能跑。

MacDock 运行时会隐藏 Windows 任务栏，退出时自动恢复。

- **退出：** 菜单栏最左侧的 Windows 标志 → **退出 MacDock**
- **进程被强杀、任务栏没回来：** 执行 `macdock.exe --restore`
- **开机自启：** 菜单栏 Windows 标志 → **登录时打开 MacDock**

## 使用

| 操作 | 说明 |
| --- | --- |
| **Alt+Space** | 打开 / 关闭聚焦搜索 |
| **Alt+Tab** | 应用切换器（需在设置里打开「Mac 风格 Alt+Tab」） |
| **Win** | 打开聚焦搜索（`WinKeySpotlight`，默认关闭） |
| 点菜单栏的 `中` / `ENG` | 切换前台应用的输入语言；系统只有中文时自动加载美式键盘 |
| 日历里方向键 / 滚轮 | 上一月 / 下一月 |
| 切换器里 Esc / Q / H | 取消 / 退出选中应用 / 最小化选中应用 |
| 拖动程序坞图标 | 排序；拖出程序坞即移除 |
| 文件拖到图标 / 废纸篓 | 用该应用打开 / 删除 |

## 配置

设置保存在 `%APPDATA%\MacDock\config.json`，首次运行时生成，也可以在设置窗口里改。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `Pinned` | 资源管理器、Apps、Chrome、Outlook、终端、VS Code、Discord、设置 | 程序坞项目：`shell:AppsFolder\<AppID>`、`.lnk`、`.exe`，或 Apps 项用的 `macdock:apps` |
| `LaunchpadStyle` | `"apps"` | Apps 图标打开什么：`"apps"`（Apps 窗口）或 `"classic"`（全屏启动台） |
| `IconSize` | `52` | 静止状态图标大小，单位像素 |
| `Magnify` | `1.75` | 指针下图标相对静止大小的倍数 |
| `AutoHide` | `false` | 指针碰到屏幕底边才把程序坞滑出来 |
| `Genie` | `true` | Genie 最小化与还原 |
| `IconTiles` | `true` | 每个图标放在圆角方块上 |
| `Badges` | `true` | 红色未读角标 |
| `MenuBar` | `true` | 显示菜单栏 |
| `TrayIcons` | `true` | 把通知区域图标收进 `^` 项目后面 |
| `HideTaskbar` | `true` | MacDock 运行时隐藏 Windows 任务栏 |
| `DesktopWidgets` | `true` | 桌面上的小组件 |
| `DownloadsStack` | `true` | 废纸篓旁的下载文件夹项 |
| `SecondaryDocks` | `true` | 副屏也显示程序坞 |
| `ShowRecents` | `false` | 分隔线后最近退出的 3 个应用 |
| `AppSwitcher` | `false` | macOS 风格 Alt+Tab（关掉用 Windows 自带的） |
| `AiUsage` | `false` | 菜单栏的 Claude Code / Codex 用量项（任一有日志才出现） |
| `ClaudeUsageOAuth` | `false` | 用 Claude Code 的登录态读取真实的 5 小时 / 每周限额 |
| `ClaudeLimit5h` | `null` | 5 小时 Claude 时段算作 100% 的 token 数 |
| `BatteryPercent` | `false` | 菜单栏电池图标旁显示百分比 |
| `Snow` | `true` | 菜单栏飘雪 |
| `Seasonal` | `"auto"` | 节日主题：`"auto"` / `"on"` / `"off"` |
| `Language` | `"auto"` | 界面语言：`"auto"` / `"en"` / `"id"` / `"zh"` |
| `WindowFan` | `true` | 悬停程序坞图标时展开该应用的窗口 |
| `WinKeySpotlight` | `false` | 按 Win 键打开聚焦搜索 |
| `DesktopDoubleClick` | `false` | 双击桌面空白处显示桌面，再双击还原窗口 |
| `DownloadsFolder` | 系统下载文件夹 | 下载堆栈列出的目录 |
| `IconOverrides` | `{}` | 项目 → 用作图标的图片或 exe（右键 → 更改图标… 写入） |
| `Widgets` | 见设置窗口 | 小组件布局：`Tiles`、`Columns`、`Scale`、`Glass`、`Position` |

崩溃时会写 `%APPDATA%\MacDock\panic.log`，并且仍会把任务栏恢复回去。

## 实现原理

<details>
<summary><b>没有模糊 API 怎么做液态玻璃</b></summary>

Windows 对分层窗口忽略窗口区域，所以圆角底板后面的系统模糊会显示成黑方块或灰方块。MacDock 干脆自己画玻璃：
用 Windows Graphics Capture 实时抓取底板下的窗口（一个窗口一路抓取，没有窗口的地方用壁纸），
底板把它们画得接近清晰，只在边缘像透镜一样向内弯折，顶部加一道高光边。
</details>

<details>
<summary><b>不闪的 Genie</b></summary>

标题栏最小化时，一个跑在独立线程上的低级鼠标钩子会在最小化按钮按下时就看到动作，MacDock 用一份新截图
预先画好第一帧；松开鼠标时直接从钩子里显示覆盖层，所以窗口消失的瞬间动画已经在了。网格画进
DirectComposition 交换链，动画时间取自 DWM 的垂直同步时钟。
</details>

<details>
<summary><b>未读角标</b></summary>

任务栏把应用角标攥在自己手里，所以这里的数量取两者较大值：窗口标题里的 `(N)` 前缀，以及你上次把应用
切到前台之后到达的操作中心通知（通过系统自带的 `winsqlite3.dll` 读通知数据库）。
</details>

<details>
<summary><b>笔记本不报电池功率怎么办</b></summary>

电池驱动只知道电池这一侧：用电池时放电速率就是整机功耗，插电时没有任何东西测输入。MacDock 通过
Windows 的能耗计量接口读 CPU 封装能量、通过 NVML 读 GPU 功耗，再在拔电期间学习其余部分
（屏幕、内存、SSD、风扇）。
</details>

## 许可

[MIT](LICENSE)。本项目保留原始版权声明与 MIT 全文，并追加了自己的版权行。
「仅供学习交流、不商用」是维护者的意愿说明，不改变、也不额外限制 MIT 许可证授予任何人的权利。

---

<sub>本项目基于 Jayson Christopher Lim（[@GodrezJr2](https://github.com/GodrezJr2)）的开源项目
[MacDock](https://github.com/GodrezJr2/MacDock) 继续开发，原项目同样采用 MIT 协议。macOS 与 Dock 是
Apple Inc. 的商标；本项目是独立项目，与 Apple 没有隶属或背书关系。</sub>