<div align="center">
  <img src="assets/icon.png" alt="映集 Logo" width="108" />
  <h1>映集 · ReelSet</h1>
  <p><strong>本地优先、非破坏式的桌面多媒体资产管理工具 —— 纯 Rust 原生界面，零 WebView。</strong></p>
  <p>
    <a href="README.md">English</a> | <a href="README.zh-CN.md">简体中文</a>
  </p>
  <p>
    <img src="https://img.shields.io/badge/license-MIT-orange" alt="License: MIT" />
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-blue" alt="Platform: Windows" />
    <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20NSH-coral" alt="Built with Rust + NSH" />
  </p>
</div>

## 项目介绍

映集（ReelSet）是一款为创作者打造的桌面多媒体素材管理工具，用来整理散落在各个硬盘和文件夹里的图片、音频、视频、字体和项目素材。它基于 **NSH（Native Shell）0.11** 用 **纯 Rust** 开发——在 Windows 上直接使用 **Win32 + Direct2D / DirectWrite** 绘制界面，**不使用 Electron、不依赖 WebView2、不内嵌任何 JS 运行时**。

**核心理念：只建立索引，绝不动你的原文件。** 映集只扫描你明确添加的目录，绝不移动、重命名或删除硬盘上的原始文件，不修改原文件内嵌元数据，也不自动解压压缩包。所有标签、评分、颜色标记和合集信息都保存在本地 **SQLite（WAL 模式）** 数据库中。

![映集首页媒体总览](assets/screenshots/overview.png)

### 核心功能

- **9 大独立媒体与文件分类**
  - **默认开启**：图片（JPG、PNG、WebP、SVG、GIF、RAW 等）、音频（MP3、FLAC、WAV、OGG 等）、视频（MP4、MKV、MOV、WebM 等），以及字体（TTF、OTF、WOFF2）。
  - **按需开启**：设计源文件（PSD、AI、Sketch、Fig、XCF 等）、3D 模型（GLB、glTF、FBX、OBJ、STL 等）、文档与电子书（PDF、EPUB、TXT、Markdown、DOC、DOCX、CBZ 等）、字幕（SRT、ASS、SSA、VTT、LRC 等）和压缩文件（ZIP、7Z、RAR、TAR、GZ 等——只索引压缩包文件自身信息，绝不自动解压）。字幕与压缩文件各自拥有独立的分类开关与侧栏入口；每个分类在设置里独立控制，关闭扫描时该分类浏览页顶部会显示提示条与一键开启按钮。
  - 支持在设置中把内置列表之外的扩展名手动映射到任意一个内置大类（自定义扩展名映射）。
- **真实可靠的目录扫描与实时监听**
  - 后台工作线程执行两遍式扫描：先快速统计匹配文件数量得出真实进度百分比，再按每 300 个文件一批事务写入 SQLite；支持全局和目录专属通配符排除规则（自动跳过隐藏点文件、临时锁文件和符号链接目录）。
  - 在任务中心支持**暂停、继续、取消**扫描任务并查看进度与历史记录。
  - **Windows 实时文件监听**：基于 `ReadDirectoryChangesW` 后台监听来源目录，自动感知新增、重命名、修改与删除。删除文件经短防抖后直接**从索引中移除**（连同标签、合集关联一并清理），列表与计数自动刷新。若整个来源根目录暂时不可访问（如移动硬盘被拔出），为保护标签数据保留原索引并标记来源离线，磁盘恢复后自动重新同步。
  - **重新扫描 = 强制重新索引**：以磁盘当前真实内容为准做完整对账——新增和修改的文件写入更新（保留已有标签、评分、收藏和颜色标记），磁盘上已删除文件的索引记录（以及孤儿标签）从数据库清除，绝不触碰硬盘原文件。
- **经典三栏桌面工作台与无限滚动**
  - 44px 全自绘自定义标题栏：支持系统拖动、双击最大化、自绘窗口三键并兼容 Windows 11 贴靠布局（Snap Layouts），顶部「扫描目录」按钮实时显示扫描进度。
  - 侧栏包含媒体总览、全部媒体、9 个分类入口、最近添加 / 我的收藏 / 精选合集 / 重复与相似视图，以及来源目录列表（来源根目录不可访问时显示离线提醒标记）与实时数量统计。
  - 多列虚拟化网格（`list().columns(n)`）与列表视图切换、缩略图尺寸调节、快捷格式胶囊筛选；每页 1000 条分页，滚动接近底部前一段距离时**自动预取续载**，连续浏览无需手动点击。
- **排序下拉与按分类记忆**
  - 工具栏自绘排序下拉面板：5 个排序字段（添加时间、**文件修改时间**、文件名、文件大小、个人评分）+ 两个方向（**正序 / 倒序**），按钮实时显示方向箭头。
  - 每个分类与视图独立记忆自己的排序字段与方向，重启软件后自动恢复，互不干扰。
- **丰富的整理与检索能力**
  - 右侧详情检查器：首屏直接提供预览/播放、收藏、**在资源管理器中定位**、**用系统默认应用打开**按钮，下方是 1–5 星评分、标签增删、5 色标记与文件元数据。
  - 多选批量操作条（批量收藏、批量加标签、加入合集、取消选择），跨目录手动**精选合集**（只存 ID 引用不复制文件）。
  - `Ctrl+K` 全局命令面板与区域搜索框，支持 `type:video`、`ext:raw`、`tag:冰岛`、`fav:true`、`rating:4` 查询语法，以及高级筛选抽屉（格式、最低评分、来源目录范围、仅收藏开关）。
- **原生媒体与文本预览**
  - **双击媒体卡片直接打开预览**，点击预览区域**周边空白处关闭预览**（点击预览卡内部不会误关），`Esc` 关闭，`←` / `→` 切换素材。
  - 全屏大图查看与平滑缩放过渡（点击画面缩放）。
  - 内置 **Windows Media Foundation** 视频播放（自绘控制浮层：播放/暂停、进度条、静音开关；`Space` 播放暂停）。
  - **SourceReader + XAudio2** 音频异步解码试听，中英文路径均稳定处理。
  - **内置文本阅读器（TXT / MD / DOCX / DOC）**：TXT 与 MD 自动识别 UTF-8（含 BOM）、UTF-16、GBK 等编码并显示编码标签；Markdown 支持标题、粗体/斜体、行内代码、列表任务、引用、代码块渲染与「原文 / 渲染」切换；`.docx` 直接解析标题层级与正文段落（自动解码 XML 实体）；旧版 `.doc` 提供粗略正文文本提取并标明提示。阅读器支持 `A-`/`A+` 字号缩放、鼠标拖选复制，并设有 8 MB 读取与 1200 块渲染上限保证流畅。
  - 其他未内嵌解码的格式（如 RAW、PDF、设计稿等）显示格式信息卡并可一键用默认应用打开。
- **精确重复文件检测**：先按文件大小分组，再用纯 Rust 实现的流式 **SHA-256** 比对完整内容；分组展示哈希摘要与文件路径，支持在资源管理器中定位和暂时忽略某组，**绝不自动删除文件**。
- **桌面系统能力与主题**：系统原生文件夹选择对话框（`IFileOpenDialog`）、把文件夹直接拖进窗口自动添加并扫描、系统托盘图标与菜单及可选的「关闭按钮最小化到托盘」、元数据 JSON 导出（保存到数据目录）、深浅双主题平滑过渡、`Esc` 分层关闭浮层。
- **干净的首启体验**：初始媒体库完全为空，只添加你真正想管理的目录；软件不会在你的磁盘上创建示例文件夹或添加任何测试来源目录。

---

## 部署与安装

你可以选择直接从 **GitHub Releases** 下载打包好的程序，也可以从源码自行构建。

### 方式一：从 Releases 下载安装包（无需配置开发环境）

1. 前往 **[Releases](https://github.com/qyjhaizaishangke/ReelSet/releases)** 发布页。
2. 下载最新的 Windows `x64` 发行包：
   - **`ReelSet-Setup-x.x.x-x64.exe`** —— **Inno Setup 安装包（推荐）**：默认按当前用户安装到 `%LOCALAPPDATA%\Programs\ReelSet`（**免管理员权限**），自动生成开始菜单快捷方式、可选桌面快捷方式，支持原地覆盖升级（安装时自动关闭正在运行的映集），并可在 Windows「设置 → 应用」里干净卸载；
   - **`ReelSet-Portable-x.x.x-x64.zip`** —— **免安装便携压缩包**：解压后进入 `ReelSet` 文件夹，双击 `ReelSet.exe` 直接运行（内附使用说明）。索引数据库仍保存在 `%APPDATA%\ReelSet\`，删除解压文件夹即可卸载。
3. 打开映集后，点击「添加管理目录」（或直接把素材文件夹拖进窗口）即可开始索引本地媒体。
   - 不需要在电脑上预装 Python、Node.js、浏览器内核或 Rust 环境。
   - 提示：如果下载的发行包未购买商业代码签名证书，首次运行可能弹出 Windows SmartScreen 蓝色提示，点击「仍要运行」即可。

> **运行环境要求**：Windows 10（1809 及以上版本）或 Windows 11（64 位）。内置视频预览使用 Windows Media Foundation 系统解码器；ProRes、RMVB 等未安装系统解码器的专业格式，可以通过预览页右上角「默认应用打开」交给外部播放器播放。

本地索引数据库与设置保存在 `%APPDATA%\ReelSet\` 目录下（卸载软件或在映集中移除目录都不会删除你的原始素材文件）。

### 方式二：从源码构建（Build from source）

#### 环境依赖（Windows）

1. **Rust MSVC 稳定版工具链**：通过 [rustup](https://rustup.rs/) 安装，默认工具链为 `x86_64-pc-windows-msvc`。
2. **Visual Studio Build Tools**（2022 或更高版本）：安装时勾选「**使用 C++ 的桌面开发**」工作负载，并安装 **Windows 10 / 11 SDK**。
   - 构建脚本 `build.rs` 会自动调用 Windows SDK 自带的 `rc.exe`，把应用图标（`assets/icon.ico`）和版本信息直接嵌入 `.exe` 资源，不需要额外安装第三方打包工具或下载额外 crate。
3. *（可选）* **NSH CLI**（`v0.11.0`）：用于体验 `nsh` 命令行工作流；纯 Cargo 构建和运行**不依赖** NSH CLI。

#### 构建步骤

```powershell
# 克隆仓库
git clone https://github.com/qyjhaizaishangke/ReelSet.git
cd ReelSet

# 编译优化后的 Release 可执行文件（已内嵌应用图标）
cargo build --release

# 或以开发模式直接运行
cargo run
```

编译生成的独立可执行文件位于：

```text
target/release/nsh-app-reelset.exe
```

该文件是纯 Rust 原生程序，内置了 SQLite（bundled）以及嵌入式的应用图标与托盘图标，可以**单独拷贝分发**，也可以压缩为 `.zip` 或封装成安装包上传到 GitHub Releases。

#### 构建 Windows 安装包（.exe 安装程序，而非直接运行的绿色 exe）

`cargo build --release` 产出的只是独立的可执行文件。要把它封装成**带安装向导、开始菜单/桌面快捷方式、卸载项和覆盖升级功能的安装包**，本仓库内置了 **Inno Setup 6** 脚本与一键构建脚本：

1. 安装 **Inno Setup 6**（只需安装一次）：
   ```powershell
   winget install -e --id JRSoftware.InnoSetup
   ```
2. 运行一键构建脚本（自动执行 Release 编译、把主程序暂存为 `ReelSet.exe`，再调用 Inno Setup 编译 `installer/ReelSet.iss`）：
   ```powershell
   # 完整编译并打包安装包（如只需使用本地缓存依赖可加上 -Offline）
   powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1

   # 如果刚编译过 Release 不想重新编译，直接打包现有二进制
   powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1 -SkipBuild
   ```

生成的安装包位于 **`dist/ReelSet-Setup-<版本号>-x64.exe`**（约 **9.7 MB**），具备以下特性：

- **中英双语安装界面**：简体中文语言文件已内置在 `installer/ChineseSimplified.isl`（不依赖系统语言环境，CI 上也能编出中文安装包）。
- **全套定制图标**：安装向导窗口图标、安装后的程序图标、开始菜单/可选桌面快捷方式图标、卸载项图标均使用新设计的珊瑚图标。
- **免管理员权限与原地升级**：默认按当前用户安装（`PrivilegesRequired=lowest`，不弹 UAC），带开源许可协议确认页、安装后「立即启动映集」勾选项、覆盖安装时自动关闭运行中的映集（`CloseApplications=yes`），卸载时自动生成并调用 `unins000.exe`。

如需同时生成**免安装便携压缩包**（解压即用），把 Release 可执行文件复制为 `ReelSet.exe` 并放入 zip 内的 `ReelSet/` 文件夹即可（命名如 `dist/ReelSet-Portable-<版本号>-x64.zip`），无需任何额外运行库。

> 也可以体验 NSH 官方打包流程：`nsh package --target windows --offline` 支持纯 Rust 应用（`nsh.json` 里包含 `"root"`），会在 `.nsh/out/` 下生成它自己的 Inno Setup `.iss` 脚本，并在装有 Inno Setup 6 时编译出对应的 `-setup.exe`。

#### 运行测试

```powershell
# 单元测试 + 真实磁盘扫描与数据库持久化集成测试（包含纯 Rust SHA-256 测试）
cargo test --offline --lib
```

#### 目录结构说明

```text
build.rs              通过 rc.exe 把 assets/icon.ico 和 VERSIONINFO 嵌入 Windows .exe
nsh.json              NSH 工程元数据与图标配置
src/
  main.rs             Windows GUI 子系统入口
  lib.rs              App 根组件：快捷键、系统托盘、拖放文件夹导入、全局浮层与测试
  model.rs            9 大分类与规则种子、SortSpec 排序编码、FilterState 与搜索查询语法解析
  db.rs               SQLite WAL 持久化、参数化筛选与分页/游标查询、标签合集与设置
  scanner.rs          两遍式目录扫描、通配符排除、流式 SHA-256 去重、目录对账与精准删除索引
  watcher.rs          Windows ReadDirectoryChangesW 实时监听与删除/变更双通道防抖同步
  text_preview.rs     文本预览引擎：UTF-8/UTF-16/GBK 解码、Markdown 解析、DOCX 解压与 XML 提取、DOC 文本提取
  ui_state.rs         基于 Signal 的状态容器、无限滚动分页、分类排序记忆与全部业务动作
  theme.rs            深浅双主题色板（与 design/css/styles.css 对应）
  widgets.rs          圆角按钮、筛选胶囊、开关滑块、输入框、弹窗与抽屉外壳
  shell.rs            自定义标题栏内部控件与左侧导航侧栏
  views_browse.rs     媒体总览、分类浏览、排序下拉面板、多列虚拟网格/列表、合集与重复检测
  views_settings.rs   设置中心五个子页（目录、类型规则、通用外观、性能概况、数据隐私）
  panels.rs           详情检查器、全屏媒体与文本预览舞台、命令面板、筛选/任务抽屉、弹窗与 Toast
assets/               应用图标（.svg / .ico / .png）与 README 首页截图
tests/fixtures/       仅供自动化测试使用的小型视频样本（发布版构建不包含）
installer/            Inno Setup 6 安装脚本（ReelSet.iss）与内置简体中文语言文件
scripts/              一键构建 Release 与安装包的 build-installer.ps1 脚本
design/               HTML 高保真交互原型与视觉设计规范页
feature/              当前功能说明书（PRD、功能说明书网页）、文件类型规则与架构数据说明
```

---

## 开源许可协议

本项目采用 **[MIT 开源许可协议](LICENSE)** 开源。

你可以自由使用、复制、修改、合并、发布、分发本项目（包括用于商业用途），只需在副本中保留原始的版权声明和本许可声明即可。

---

本项目基于 **[NSH (Native Shell)](https://github.com/longbridge/nsh)**（长桥团队开源的 Rust 原生跨平台 UI 框架）构建。
