# Changelog

All notable changes to MacDock are listed here, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/).
Each release on GitHub uses its section from this file as its notes.

本项目是独立的 MacDock 中文项目。`0.6.2-cn1` 之前的条目沿用原项目记录，链接指向原项目仓库；
之后的条目由本项目维护。

## [Unreleased]

暂无。

## [0.10.6] - 2026-12-04

### 修复
- 每次收到托盘图标更新都重新读取位图，不再只比较 `hIcon` 数值；HICON 会被系统回收复用，
  否则 WeGame 等图标偶尔会显示成之前缓存的「安全删除硬件」或音量图标。

## [0.10.5] - 2026-12-04

### 修复
- 后台应用面板从第一帧就按三行高度绘制；托盘图标边加载边把面板从一行撑到三行时，下方不会再留下
  一条旧面板的残影，音量、安全中心等前两个图标不再反复闪。
- 面板尺寸变化时先重设分层窗口，再提交新像素，避免旧图标区域残留。

## [0.10.4] - 2026-12-04

### 修复
- 菜单栏 `中` / `ENG` 按钮不再只模拟 Win+Space。系统只装了中文键盘时 Win+Space 没有可切换的目标，
  现在直接向前台窗口发送键盘布局切换消息；只有中文时会自动加载标准美式键盘并切过去，再点回到中文，
  标签同步变成 `中` / `ENG`。
- 后台应用面板里的白色单色托盘图标（音量、安全中心等）在浅色面板上自动转成深色墨迹，彩色图标保持原样。

## [0.10.3] - 2026-12-04

### 修复
- 控制中心玻璃改为 10px 扩散，并检测背景里是否有大面积亮色窗口：亮窗口超过 12% 时整套模块自动切成
  浅色磨砂 + 深色文字，像 macOS 27 在亮背景上的样子；白底网页/文档不会再透成一块发白的「鬼影」。
- 暗色壁纸仍用程序坞同款深色玻璃和白色文字；亮暗混合的背景整块保持同一种材质，不会一半白一半黑。
- 浅色模式下滑杆圆钮、箭头和轨道改用深色，避免白色圆钮在浅玻璃上消失。

## [0.10.2] - 2026-12-04

### 修复
- 控制中心改用程序坞同款玻璃：暗色背景下几乎不加深色遮罩，保留壁纸颜色和 3px 轻扩散，白色文字、
  外侧暗线和内侧渐变高光；不再是一块发灰的亚克力。
- 声音模块的「进入音量合成器」按钮扩大到 44×38 点击区、32px 圆底和手绘 15px 向右箭头，
  不再用字库里偏小的 `›` 字符。
- 控制中心的玻璃底图在窗口显示前抓取，显示后不再重拍；拖动音量后不会把上一帧的白色圆钮留在
  玻璃里形成残影。
- 菜单栏文字颜色每 2 秒采样一次菜单栏所在位置的真实像素，不再只依赖 Windows 壁纸文件；动态
  壁纸很暗时能正确切到白色文字和阴影。

## [0.10.1] - 2026-12-04

### 修复
- 控制中心正在播放卡片的上/播放/下一首改成只有裸图标，去掉三个圆形底板；悬停时图标提亮，
  点击区域保持 30×30，不再出现按钮外的圆圈。

## [0.10.0] - 2026-12-04

### 新增
- 控制中心按 macOS 27 的浅色 Liquid Glass 重做：Wi-Fi、蓝牙、深色模式、电源模式是独立的浅色玻璃
  模块，另外有显示器、声音两条细轨滑杆和正在播放卡片。模块直接复用程序坞 / 桌面小组件的
  `liquid_glass` 加 `white_wash` 配方，不再额外叠阴影或描边。
- 玻璃透镜加入逐通道折射（红、蓝通道走不同光程），边缘会出现很淡的色散；同时保留透镜自身的
  上缘高光，接近 macOS 的玻璃厚度感。
- 声音模块只有右上角的圆形 `›` 按钮会打开 Windows 音量混合器；标题和喇叭图标不再抢点击，拖动
  滑杆只调节总音量。
- 菜单栏下拉面板（Wi-Fi、后台应用、电池、日历、AI 用量）和右键菜单改用打开时截取的桌面背景做
  磨砂：半透明白色面板 + 背景模糊，分隔线、勾选和快捷键提示保持浅色主题；悬停改成 macOS 的实心
  蓝色选中条和白色文字。
- 菜单栏本身改回 macOS 27 的**完全透明**：不再铺整条模糊底色或底边，文字颜色仍按壁纸明暗自动
  切换，暗壁纸用白色文字加柔和阴影。

### 说明
- 玻璃效果用打开面板时截取的桌面背景做模糊、折射和逐通道色散，近似 macOS 的系统级液态玻璃；
  面板打开后如果后面的窗口移动，玻璃不会实时更新。色散和折射是屏幕空间近似，不是系统级实时
  光学。

## [0.9.2] - 2026-12-03

### 新增
- 音乐小组件在封面右侧、作者下方增加上一首、播放/暂停、下一首按钮。网易云不提供媒体会话时
  通过系统媒体键控制，其他播放器仍走系统媒体会话；网易云的来源文字保留在卡片底部。
- 播放/暂停按钮会跟随状态切换：暂停后变成播放按钮，恢复播放后变回暂停按钮。

## [0.9.1] - 2026-12-03

### 修复
- 点击已经打开的 Dock 应用只会把窗口切到前台，不再重复播放从图标里出来的神奇效果；只有窗口确实
  最小化时才播放恢复动画。

## [0.9.0] - 2026-12-03

### 新增
- 应用窗口的分类栏增加「全部」，默认选中；点过其他分类后可以一键回到所有应用。

## [0.8.9] - 2026-12-03

### 新增
- 网易云音乐正在播放的专辑封面：网易云不通过 Windows 媒体会话提供缩略图，现在会按歌曲名和歌手
  查询网易云的公开接口，显示真实专辑封面。结果按歌曲缓存，离线或没有匹配到歌曲时保留原来的音符占位图。

## [0.8.8] - 2026-12-03

### 修复
- 深色图标的底板过深：没有明显主色的深色图标现在改用浅灰底板，不再是深灰或接近黑色的一块。
  纯白单色图标仍保留深色底板，避免在浅色底板上看不见；有明显主色的彩色图标仍使用同色系底板。

## [0.8.7] - 2026-12-03

### 修复
- 微信新消息的托盘闪烁改成 Windows 原生效果：图标在原来的固定格子里直接消失再出现，不再变暗；
  格子仍然保留，所以图标数量和网格布局不会跳动。

## [0.8.6] - 2026-12-03

### 修复
- 托盘弹层里微信有新消息时，图标会整个消失再出现，网格反复少一个多一个：微信通过把图标句柄临时设为 0
  来闪烁提醒，旧逻辑把它当成没有图标。现在保留上一张图标，在固定格子里变暗闪烁，不再重排；短暂删除后
  立刻重加的图标也会先保留 2.5 秒，避免网格跳动。

### 新增
- 控制中心的「声音」标题和喇叭图标可点击，直接打开 Windows 音量混合器，方便分别调整每个应用的声音；
  拖动滑块仍然调节总音量。

## [0.8.5] - 2026-12-03

### 修复
- 图标底板取色过于积极：设置、Edge、Chrome 这类多色或浅色图标也会被染成蓝底或彩色底。现在只有
  单一明显主色占据图标大部分面积时才取主色；其余浅色图标用白色底板，深色图标用深灰色底板。
  纯白单色图标仍用深色底板保证可见；有明显主色的深色图标用同色系的深色底板，而不是浅色彩底。

## [0.8.4] - 2026-12-03

### 新增
- 聚焦搜索和 Apps 搜索支持中文名拼音：可以输入全拼、首字母，或任意一个音节的部分
  （例如「贝锐蒲公英」可以用 `beirui`、`pugongying`、`pgy`、`pu`、`gong`、`yin`、`ying`
  搜到）。
- 模糊音：`zh/z`、`ch/c`、`sh/s`、`n/l`、`f/h`、`r/l`，以及 `an/ang`、`en/eng`、
  `in/ing`；`ü` 可以用 `v` 或 `u`。
- 结果按相关度排序：原名完全相同、原名开头、单词开头、原名包含、全拼相同、全拼开头、
  音节匹配、首字母、模糊音依次靠后；聚焦搜索里同一档内按名称字数排序。

## [0.8.3] - 2026-12-03

### 修复
- 双击桌面显示桌面后，第二次双击仍然不能恢复窗口：不再调用 Windows 的 `ToggleDesktop`（在这台机器
  上它只最小化、不还原），改为第一次双击时记下被最小化的窗口，第二次双击逐个恢复，并把焦点还给
  原来的窗口。显示和恢复时仍然会播放系统的窗口动画。

## [0.8.2] - 2026-12-03

### 修复
- 双击桌面显示桌面后，再双击不能恢复：判断改为看鼠标下面的窗口，不再依赖前台窗口。显示桌面后
  前台可能仍停在原来的程序（全屏游戏、壁纸引擎尤其如此），旧判断会把第二次双击丢掉。
- 显示桌面时有时没有窗口缩小动画：Genie 为了不和自己的动画打架，会关掉系统的「最小化/最大化
  动画」。现在切换桌面时临时打开，约 0.9 秒后再关回去；启动时也会先恢复上次异常退出留下的关闭
  状态。
- 抓取窗口截图时，一个无响应的窗口会让界面卡住 2 秒以上：每个窗口的截图最多等 180 ms，无响应
  的窗口直接跳过，不再把整个界面拖住。

### 变更
- 无。

## [0.8.1] - 2026-12-03

### 修复
- 天气小组件支持中文城市名：「镇江」「镇江市」「江苏省,镇江市」都能查到，不再报 `city not found`。
- 网易云音乐不发布 Windows 媒体会话，正在播放小组件以前一直显示「未在播放」。现在改为读取它的
  窗口标题和音频会话，能显示歌名、歌手和播放状态；网易云音乐没有可供读取的进度接口，按钮控制也
  不被系统支持，这两项暂时做不到。

### 变更
- 天气错误里的英文 `city not found` 改成中文「未找到该城市」。

## [0.8.0] - 2026-12-03

### 新增
- 双击桌面空白处显示桌面，再双击还原窗口（设置 → 菜单栏与桌面，默认关闭）。只认桌面图标的空白
  区域，双击图标不会触发；实时壁纸（Wallpaper Engine 等）盖在桌面上时也能用。

## [0.7.0] - 2026-12-03

从这一版起使用独立的版本号，不再带 `-cnN` 后缀；旧版本照常可用，更新检查会把 `0.7.0` 判定为更新。

### 修复
- 补齐界面里剩下的英文：编辑小组件的标题、列数、玻璃与位置选项，12 种小组件的名称，天气状况
  （晴、多云、小雨等），系统小组件的「内存」「磁盘 C:」，以及设置里的「无线设备电量」。
- 中文时长改成更紧凑的写法：整小时不再显示「00 分」，AI 用量弹层里的重置时间不再被截断。

### 变更
- README 全文重写，截图全部换成中文界面；移除英文截图、录屏和 `README.upstream.md`。
- 版本号改为 `0.x.y`，由本项目按自己的节奏发版：`Cargo.toml`、Release tag、更新检查都不再使用 `-cnN`。

## [0.6.2-cn3] - 2026-12-03

仓库迁出 fork 关系、成为独立仓库 `MacDock-CN`，并收录菜单栏输入语言指示等三处改进。

### 新增
- 菜单栏显示当前窗口的输入语言（中文 `中`、英文 `ENG`、日文 `あ`、韩文 `한`），点一下等同于 Win+Space，
  不用记快捷键也能切输入法。

### 修复
- 蓝牙耳机、手柄短暂掉线时，电池小组件会跟着消失，程序坞少一个图标又长回来，反复伸缩。现在设备掉线后
  图标再保留 2 分钟，真的没了才摘掉。
- 动态壁纸（Wallpaper Engine 等）登录后启动较慢，或从游戏里恢复时，程序坞毛玻璃会一直停在纯 Windows
  壁纸上。现在登录后前几秒和唤醒后会重新取样，检测到动态壁纸时每次刷新都看一眼桌面。
- 更新检查把 `0.6.2-cn2` 和 `0.6.2-cn1` 当成同一个版本，同一上游版本内的 `-cnN` 递增不会被提示。版本比较
  现在把 `-cnN` 当作第四位，`cn2` 高于 `cn1`。

### 变更
- 仓库地址从 `3tarl1ght/macdock-chinese` 迁到 `3tarl1ght/MacDock-CN`：`Cargo.toml` 的 `repository`、README
  链接、`src/update.rs` 的更新源同步修改。仓库不再是 GitHub fork，上游更新仍通过 `upstream` 远程合并。
- **从 0.6.2-cn1 / cn2 升级需要手动下载一次**：这两个版本内置的更新源仍指向已删除的旧仓库地址。

## [0.6.2-cn2] - 2026-12-02

补齐界面里剩下的英文，并修好「有译文却没生效」的几处。

### 修复
- AI 用量弹层整套中文化：标题、活跃 / 空闲状态、5 分钟与 30 分钟速率、今日 token、会话列表与「还有 N 个」、
  限额名称与重置倒计时、24 小时图表刻度（24 小时前 / 现在 / 峰值）、无日志提示，以及三句数据来源说明。
  此前整个面板除标题外都是英文。
- 电池弹层中文化：状态徽标（无电池 / 充电中 / 已接通电源 / 电量低 / 使用电池）、剩余与充满时间、功率图例
  与三种测量说明、电池损耗与循环次数、读取传感器提示。
- Wi-Fi 弹层：连接中、超出范围、连接失败等状态文案改为中文；失败原因不再直接显示 `Timeout`、
  `InvalidCredential` 这类枚举名。
- 菜单栏对话框：重启 / 关机确认、检查更新结果、新版本安装提示、安装失败提示全部中文化。
- 更新器：校验和不匹配、下载内容不是程序、HTTP 状态异常、写入或改名失败等错误改为中文。
- 小组件右键菜单（前移 / 后移 / 移除小组件 / 吸附到四角 / 重置布局）和程序坞电池菜单
  （蓝牙和其他设备… / 未找到无线设备）补上词条，此前走 `Entry::item` 的翻译但缺条目，一直显示英文。
- 修好「有译文却没生效」的几处：`AI Usage`、`Battery`、`Today`、`Open config.json` 之前直接画字面量，
  没调用 `t()`；`Plugged in` 与词条 `Plugged In` 大小写不一致。
- 时长格式随语言变化：中文显示「2 天 3 小时」「3 小时 12 分」「45 分钟」，不再是 `2d 3h`。
- 编辑小组件的输入提示改为「月-日 或 年-月-日」「例如：上海」。

## [0.6.2-cn1] - 2026-12-02

本仓库（当时名为 `macdock-chinese`）的第一个自行发布版本，基于上游 0.6.1。

### 新增
- 简体中文界面：菜单栏、苹果菜单、程序坞右键菜单、启动台与 Apps 窗口、设置面板、Wi-Fi 弹层、电池与无线设备
  弹层、日历弹层、桌面小组件、圣诞主题全部中文化；Auto 模式在中文 Windows 上自动切换，未翻译的新字符串
  回落英文，不会出现空白或乱码。
- 中文日期与时间格式：`2026年12月2日 星期三`、`2026年12月`、`周三 12月2日 16:53`，星期表头为
  `日 一 二 三 四 五 六`。界面字体仍是 Segoe UI Variable Text，中文由 GDI 字体链接回落到微软雅黑。

### 修复
- 中文和印尼语下控制中心仍显示英文：Wi-Fi、蓝牙、深色模式、电源模式、显示器、声音及其状态
  （开 / 关 / 不可用 / 正在打开 / 电源模式名称）改走翻译表，托盘弹层的标题与加载、空列表提示同样处理。
- 开关托盘弹层会让 Wallpaper Engine 重建壁纸，桌面闪一下。现在和 Lively 一样把它的渲染进程排除在弹层的
  `TaskbarCreated` 广播之外，托盘图标仍留给 Explorer。
- 全新安装会给本机没有的应用（例如没装 Discord 的电脑）也放图标，留下空白槽位。首次运行只保留本机能打开的
  默认图标，暂时读不出图标的项目下次刷新重试，而不是空白到重启。
- 纯白图标（打包应用给深色任务栏准备的那套，例如 Codex 的
  `Square44x44Logo.targetsize-256_altform-unplated.png`）画在近白色方块上没有对比度。这类图标改用深色底板，
  彩色和深色图标仍用浅色底。

### 变更
- 全新安装与「恢复默认」时，菜单栏 AI 用量、最近使用应用、macOS 风格 Alt+Tab 默认关闭，贴合原生 macOS 观感。
- 更新检查与自动更新改指向本仓库的 Release，不再查询、也不再下载上游的 `macdock.exe`；需要时可用
  `MACDOCK_UPDATE_REPO=owner/name` 在编译期覆盖。
- 版本号改为 `<上游版本>-cn<N>`，避免与上游 tag 冲突。
- 仓库元数据改指向 `3tarl1ght/macdock-chinese`：`Cargo.toml` 的 `repository`、README 链接、Release 标题。
- `LICENSE` 增加本项目版权行，原始版权声明与 MIT 全文原样保留。

### 基础设施
- `tools/sync-upstream.ps1` 和 `.github/workflows/upstream-sync.yml`：从上游增量拉取代码并合并到本仓库，
  每周一自动开 PR。
- `README.md` 全文中文化，英文原文保留在 `README.upstream.md` 供上游同步时对照。
- Release 由本仓库 GitHub Actions 编译 `macdock.exe` 并生成 `macdock.exe.sha256`，说明取自本文件对应小节。

## [0.6.1] - 2026-12-02

### Added
- A Batteries widget in the dock, before Downloads: a wide Liquid Glass chip with, per wireless device (up to
  four), the device's glyph in a battery ring and its percentage, no names. The ring is green, orange at 20% or
  less, red at 10% or less, grey while the device sleeps, with a bolt while it charges. Hover shows the name and
  level, a click lists every device. It reads, for any brand:
  - devices that report their battery the standard HID way (Battery Strength, or Battery System state of charge);
  - Logitech mice, keyboards and headsets over HID++ 2.0 (Unifying, Bolt, Lightspeed or direct);
  - Xbox-compatible (XInput) gamepads: their level when they report one, otherwise just that they are connected;
  - mice on an EWEADN 2.4 GHz receiver (089D:062F) through their vendor protocol (from HaloBattery), keeping the
    last level while the mouse sleeps;
  - connected Bluetooth devices whose level Windows already knows (the number in Settings › Bluetooth).
  It reads once a minute (every two on battery), on its own thread. Right-click › Remove from Dock, the plate's
  menu or Settings › Dock › Wireless device batteries turn it off.
- When MacDock stops responding for 2 seconds it writes what it was doing and where it was stuck to
  `%APPDATA%\MacDock\hang.log`, so a freeze that Windows closes ("stopped interacting with Windows") can be traced.
- A fifth widget style, Vivid (Edit Widgets › Glass): every tile becomes a card in its own accent colour, with a
  soft gloss and a lit rim; the weather tile takes the colour of the sky (blue when clear, grey-blue in rain, deep
  blue at night, violet in a storm).

### Changed
- The weather widget's art has volume now: a glowing sun, a moon, clouds lit from above with a soft shadow, and
  rain drops. It names the rain more exactly (light drizzle, drizzle, light / heavy rain, showers) and says when
  rain is likely in the next 12 hours ("Rain likely at 17:00", from the hourly forecast at 50% or more), so a
  drizzle icon on a hot day explains itself.

### Fixed
- A widget removed from its right-click menu while Edit Widgets was open came back the next time a widget was
  added in the editor: the editor now picks up layout changes made on the desktop.

## [0.6.0] - 2026-12-01

### Added
- A Christmas theme, on through December by default (Settings › General › Christmas theme: December, On or Off):
  - snow drifts through the menu bar and fades out just under it. It is click-through, pauses while a
    fullscreen app is in front, stays off with Reduce motion, and can be turned off on its own ("Snow in the menu
    bar"). It costs about 2 ms of CPU a second (0.2% of one core);
  - the dock's running dots turn into red, green and gold fairy lights;
  - the calendar panel counts down the days to Christmas and marks 25 December;
  - snow lies along the top of the dock. The pointer ploughs it like a snowplough on a road: it clears the snow
    under it and pushes it into a growing bank ahead, and snow pushed past either end of the dock tumbles off.
    The cleared stretch slowly snows over again. On a light background the snow gets a soft outline and a cool
    shade so it stays visible. It uses no CPU while you leave it alone.
- Desktop widgets, rebuilt and much more customisable (Settings › Edit Widgets…):
  - twelve kinds: analog clock, digital clock, date, calendar, battery, system, countdown, now playing, AI usage,
    notes, daily tasks and weather, each small, wide or large;
  - an Edit Widgets panel to add, remove, reorder and resize tiles, pick each tile's colour or tinted glass, and set
    the number of columns, the scale and the corner of the screen they sit in;
  - widgets pause while a fullscreen app is in front.

## [0.5.4] - 2026-11-30

### Fixed
- Opening the menu bar's tray icons made Lively Wallpaper quit with "Windows Explorer restarted twice in the last
  30 seconds" ([#11](https://github.com/GodrezJr2/MacDock/issues/11)). Lively reads the signal that asks apps to
  hand over their tray icons as an Explorer restart. MacDock no longer sends it to Lively, so Lively's own icon
  stays with Windows and does not show in the panel.

### Changed
- The network icon shows when there is no internet. A Wi-Fi or Ethernet connection without internet (a network
  with no internet access, or a sign-in page you haven't filled in yet) gets a "!" next to its icon. With nothing
  connected, the Wi-Fi icon is crossed out instead of only dimmed.

## [0.5.3] - 2026-11-27

### Fixed
- The running-app dot was hard to see on a light background ([#8](https://github.com/GodrezJr2/MacDock/issues/8)). Its
  colour was picked once from the wallpaper, so a white window behind the dock still got light dots. Each dot
  now reads the glass right under it: dark on light glass, light on dark glass.

## [0.5.2] - 2026-11-27

### Fixed
- A dock icon bounced whenever that app changed its window title in the background, as if it were asking for
  attention. A terminal with a spinner in its title (Claude Code, for one) bounced without end and kept the dock
  redrawing every frame. Only a real taskbar flash bounces now, and a request that keeps flashing bounces a few
  times and stops, as on macOS.

- Window fan cards looked soft and jagged: tilted cards now have smooth edges, and the window picture is
  shrunk by averaging its pixels instead of skipping them, so text and detail stay sharp.

### Changed
- The window fan and the menu bar panels (Control Center, Wi-Fi and the rest) animate once per screen refresh.
  They ran on a 64 Hz timer, which skipped a few frames a second on a 60 Hz screen and used under half the frames
  on a 144-165 Hz one.
- Lighter when idle: the dock no longer renders the whole desktop every 30 seconds to see if the wallpaper changed
  (it checks the wallpaper files first), AI usage re-reads only recent logs between its once-a-minute folder walk,
  and the menu bar reads the network state on its own thread instead of the one that draws the dock.

## [0.5.1] - 2026-11-27

### Added
- **Window fan**: rest the pointer on a dock app that has two or more windows and pictures of them fan out above
  its icon like a hand of cards on an arc. Hovering a card lifts it in front of the others; clicking it brings
  that window up (a minimized one comes back with the genie). Minimized windows show the picture saved when they
  went into the dock, or the app icon. Can be turned off in Settings (**Fan out windows on hover**, `WindowFan`).
- **Reset to Defaults** in Settings puts every setting of that window back to its default (click twice to
  confirm). Pinned apps, picked icons and the widget layout stay as they are.
- **Windows key opens Spotlight** (Settings › Desktop, `WinKeySpotlight`, off by default): a tap of the Windows key
  on its own opens Spotlight instead of Start. Win with another key (Win+E, Win+Shift+S, Win+L…) works as before,
  and Ctrl+Esc still opens Start. Tapping it again (or Esc) closes Spotlight, so a stray press is undone with
  one more tap.
- The Wi-Fi menu has a refresh button next to the switch, and shows a spinner there while it scans, also when you
  are already connected (it used to say "Searching…" only with no network joined). It scans again every 15 seconds
  while it stays open, and its text follows the interface language.

### Changed
- Each time the window fan opens it notes what each card was made from in `%APPDATA%\MacDock\fan.log` (kept under
  256 KB), to track down an empty card that sometimes shows up.

### Fixed
- Minimizing several windows of one app from the dock (a few Chrome windows, say) gives every one of them its genie
  again, and they come back with it too. Only the newest window's picture fitted in the snapshot memory, and Chrome
  draws covered windows black, so the others went into the dock and came back without the animation. Older
  pictures are now kept at half size instead of dropped, and a window that can't be pictured falls back to its
  earlier picture if it hasn't moved.

## [0.5.0] - 2026-11-26

### Added
- Desktop widgets can be arranged: each of the four slots shows a clock, a digital clock, the date, battery or system
  stats, or nothing (right-click a tile), and the widgets can be dragged anywhere, snapping to a screen corner when
  dropped near one. The layout is saved as `WidgetItems`, `WidgetPosition` and `WidgetOffset` in config.json.
  Clicks still open the tile's app; a drag starts only once the mouse has moved a few pixels, the last visible tile
  can't be hidden (so the right-click menu that brings tiles back stays reachable), and widgets put somewhere that a
  monitor or scale change has moved off-screen come back inside the work area. Thanks to @shekhaw. (#6)
- A **Digital Clock** tile, laid out like the date tile: the day, the time in large type and the date. (#6)
- A Settings button in Launchpad, a Settings result in app search and a **MacDock Settings…** item in the dock's
  menus all open MacDock's own Settings window, which "Edit config" used to open as raw config.json in Notepad. (#6)
- Updates install from the menu: **Update Available** downloads the new `macdock.exe`, checks its SHA-256 against the
  release's `macdock.exe.sha256`, swaps it in for the running exe (in whatever folder it is) and restarts MacDock.
  Before, the menu only opened the release page and the exe had to be replaced by hand.
  This works from 0.5.0 onward: updating to 0.5.0 itself is still done by hand. A download that breaks off is
  rejected rather than installed, a second click while one is running does nothing, and the old exe is kept as
  `macdock.exe.update-old` until the next start removes it.

### Fixed
- `config.json` is written to a temporary file and then swapped in, so a crash or power cut while saving can no
  longer leave a half-written file that the next start reads as no settings at all. The dock and the widgets each
  save only their own settings, so neither overwrites what the other just changed.
- The battery tile shows **AC Power** on a PC without a battery instead of a full ring.

## [0.4.5] - 2026-11-25

### Fixed
- Settings no longer runs off the bottom of short screens (1080p at 150% scale is 720 DIPs tall): the window stops above
  the dock and its content scrolls with the mouse wheel or the touchpad, edges fading where there is more. (#7)
- Moving the mouse over Settings no longer repaints the whole window on every move, only when the row under it
  changes, so the dock stays smooth beside it on integrated graphics. (#7)
- Quitting or restarting MacDock could leave its process spinning at 100% of a CPU core, impossible to end and
  blocking every later start until Windows restarted. MacDock now ends its process itself once its clean-up is done,
  and a new start only waits for a copy that is really still running.
- The dock's glass could look dark or show the wrong picture: it was painted from the wallpaper file, which is stale,
  missing or a different one with a slideshow, Windows Spotlight, a solid colour, a picture per monitor or a live
  wallpaper app. The glass (and the menu bar, widgets and Launchpad) now shows what the desktop really draws, on each
  monitor, and notices a slideshow or Spotlight change within 30 seconds.
- An invisible window behind the dock (an overlay faded all the way out, or one that draws nothing) no longer
  turns the glass black.

## [0.4.4] - 2026-11-25

### Added
- Docks on secondary monitors: every extra display gets its own dock, with its own reserved screen space and drag-and-drop.
  On by default; turn it off with **Docks on secondary monitors** in Settings (`SecondaryDocks` in config.json). (#5)

### Fixed
- Pinned shortcuts for different browser profiles (Brave, Chrome with `--profile-directory`) each show only their own
  profile's windows and running indicator, instead of all of them landing on the first pin. (#4)
- Alt+Tab no longer crashes MacDock when only one app is open and its name is long.
- MacDock only talks to the real Explorer taskbar when reserving screen space, never to another window that borrows its name.

## [0.4.3] - 2026-11-24

### Fixed
- Restore the dock and menu bar's reserved screen space after Windows Explorer restarts, so maximized windows
  no longer slide behind them.

## [0.4.2] - 2026-11-22

### Changed
- Genie: animation time follows the display's refresh clock (DWM vblank), so every frame steps evenly instead of
  juddering, with a finer mesh and a softer landing.
- Genie: snapshots are kept at full resolution (up to 2560 px wide), so a restore no longer turns from blurry to sharp
  at the end.
- Genie: when the dock minimizes or restores all of an app's windows, each window gets its own animation, cascading
  into (and out of) the icon with the front window on top. Before, only the front window animated and the rest
  vanished or popped in.
- Genie: windows have rounded corners and a soft drop shadow during the animation, the way Windows 11 draws them,
  so nothing pops at the start or the end.

### Fixed
- Genie: a restore no longer freezes on its last frame while the app handles the restore; the animation dissolves
  into the real window.
- Genie: windows restored together land in the same stacking order the animation shows them in.
- Alt+Tab: switching to an app whose windows the dock minimized together brings all of them back, not just one.

## [0.4.1] - 2026-11-22

### Fixed
- Alt+Tab: a quick second Alt+Tab sometimes opened the Windows switcher instead of MacDock's. The keyboard hook now
  runs on a thread of its own, so it always answers in time.

## [0.4.0] - 2026-11-22

### Added
- Apps window, as in macOS 26 (which replaced Launchpad with it): a Liquid Glass window with a search field that
  takes typing as soon as it opens, category chips (Utilities, Productivity & Finance, Entertainment, Social,
  Creativity, Developer Tools, Games, ...), a row of recent apps and every installed app. Arrow keys, Enter, Esc;
  right-click an app to keep it in the dock. ([#3])
- An Apps icon in the dock (after File Explorer) and in the menu bar opens it. The full-screen Launchpad is still
  there: Settings > All apps > Full screen. ([#3])
- Spotlight: the menu bar's magnifier, or Alt+Space, opens a glass capsule that grows into results as you type, apps
  first and a web search last. It replaces the Windows Search shortcut.
- Settings: a floating Mac-style window with traffic lights holding every option, animation speeds included, and the
  language (English or Indonesian). ([#2])

### Changed
- Menu bar panels fade and grow in and out; Control Center and the Launchpad open without waiting.
- Lighter: the full-screen Launchpad background is only built when that style is used (a fresh start measured about
  75 MB private on Windows 11).

### Fixed
- The Windows taskbar no longer flashes for 1-2 s after leaving fullscreen or minimizing. ([#1])
- Files with no registered app (for example .json on a stock Windows 10) open in Notepad instead of stalling about
  30 s.

## [0.3.1] - 2026-11-21

### Fixed
- Show Desktop (Win+D, or the three-finger swipe down on a touchpad) no longer hides the dock, the menu bar and the
  desktop widgets; before, only the wallpaper was left.
- Windows 10 (untested): Liquid Glass no longer captures the windows behind the dock where Windows cannot hide the
  yellow capture frame; the dock keeps its wallpaper glass there.

## [0.3.0] - 2026-11-21

### Added
- Alt+Tab opens a macOS-style app switcher: one icon per app in recent-use order on frosted glass. Tab, Shift+Tab and
  the arrows move, releasing Alt switches, Esc cancels, Q quits the app, H hides it; hover and click work too. A
  quick tap switches without showing the panel. Turn it off with `"AppSwitcher": false` in config.json.
- Drag files onto a dock icon to open them with that app (desktop apps get the files as arguments, Store apps
  through file activation). Drop them on the Trash to move them to the Recycle Bin.
- Releases are mirrored to Gitea.

### Changed
- Liquid Glass and the genie animation share one Direct3D device: about 30 MB less memory and 20 fewer threads after
  a minimize-all.

### Fixed
- The hover label hides while a dock menu is open.

## [0.2.0] - 2026-11-20

### Added
- Desktop widgets: four macOS-style widgets at the top right of the desktop (analog clock, today's date, battery
  ring, CPU / memory / disk bars) on frosted Liquid Glass made from the wallpaper. They sit under every window; a
  click opens Clock, Calendar, battery settings or Task Manager. Turn them off with `"DesktopWidgets": false`.
- Calendar on the clock: clicking the menu bar clock drops a month calendar (the arrows or the wheel change month,
  the title jumps back to today) with rows for Notifications and Date & Time settings.
- Update check: MacDock asks GitHub for the latest release at start and every 6 hours. A newer version puts a blue
  dot on the menu bar logo and an Update Available item in its menu that opens the release page; otherwise the menu
  offers Check for MacDock Updates. Nothing is downloaded or installed by itself.
- Menu bar switches: battery percentage, AI usage and tray icons can be turned on or off from the Windows-logo menu.

### Changed
- Liquid Glass dock: the dock plate shows the real windows behind it through a glass lens, and costs less CPU with
  a video playing behind it or while hovering at 144 Hz.

## [0.1.2] - 2026-11-14

### Fixed
- The Control Center brightness slider changes the built-in panel. It used to go through WMI, which was denied; it
  now uses the `\\.\LCD` brightness IOCTL.

## [0.1.1] - 2026-11-11

### Changed
- Releases are built by GitHub Actions.

### Fixed
- The genie animation releases its GPU buffers when it finishes. After minimizing a maximized window, memory used to
  stay at about 150 MB private (on an Intel iGPU, GPU memory is system RAM); it now drops back to about 70 MB.
- The dock and the menu bar hide for Chrome fullscreen started from a maximized window.
- Control Center's Power Mode shows the mode you picked.
- The dock restores minimized Administrator windows.

## [0.1.0] - 2026-11-10

First public release: a macOS-style dock (magnification, genie minimize and restore, auto-hide, unread badges,
attention bounce, recent apps and a Downloads stack) and menu bar (battery, Wi-Fi, Control Center, tray icons and
AI usage flyouts) for Windows 11, written in Rust.

[Unreleased]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.9.2...master
[0.10.0]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.9.2...v0.10.0
[0.9.2]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.9...v0.9.0
[0.8.9]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.8...v0.8.9
[0.8.8]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.7...v0.8.8
[0.8.7]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.6...v0.8.7
[0.8.6]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.5...v0.8.6
[0.8.5]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.4...v0.8.5
[0.8.4]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.3...v0.8.4
[0.8.3]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.2...v0.8.3
[0.8.2]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.6.2-cn3...v0.7.0
[0.6.2-cn3]: https://github.com/3tarl1ght/MacDock-CN/compare/v0.6.2-cn2...v0.6.2-cn3
[0.6.2-cn2]: https://github.com/3tarl1ght/MacDock-CN/releases/tag/v0.6.2-cn2
[0.6.2-cn1]: https://github.com/3tarl1ght/MacDock-CN/releases/tag/v0.6.2-cn1
[0.6.1]: https://github.com/GodrezJr2/MacDock/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/GodrezJr2/MacDock/compare/v0.5.4...v0.6.0
[0.5.4]: https://github.com/GodrezJr2/MacDock/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/GodrezJr2/MacDock/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/GodrezJr2/MacDock/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/GodrezJr2/MacDock/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/GodrezJr2/MacDock/compare/v0.4.5...v0.5.0
[0.4.5]: https://github.com/GodrezJr2/MacDock/compare/v0.4.4...v0.4.5
[0.4.4]: https://github.com/GodrezJr2/MacDock/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/GodrezJr2/MacDock/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/GodrezJr2/MacDock/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/GodrezJr2/MacDock/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/GodrezJr2/MacDock/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/GodrezJr2/MacDock/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/GodrezJr2/MacDock/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/GodrezJr2/MacDock/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/GodrezJr2/MacDock/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/GodrezJr2/MacDock/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/GodrezJr2/MacDock/releases/tag/v0.1.0
[#1]: https://github.com/GodrezJr2/MacDock/issues/1
[#2]: https://github.com/GodrezJr2/MacDock/issues/2
[#3]: https://github.com/GodrezJr2/MacDock/issues/3
