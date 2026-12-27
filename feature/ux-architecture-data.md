# 映集 ReelSet · 交互流程、软件架构与数据模型

> 本文描述当前软件实际的桌面信息架构、交互与状态流转、Rust 模块与线程模型、SQLite 表结构及构建打包管线，可直接作为开发与维护参考。

---

## 1. 信息架构与页面地图

应用使用单一 `PageView` 枚举驱动中间主区域路由（`src/model.rs`），当前视图保存在 `Ui.view: Signal<PageView>` 中。

```mermaid
graph TD
  R[映集主窗口] --> R1[自定义标题栏 chrome 44px]
  R --> R2[工作区 workspace]
  R --> F[根级绝对定位浮层]
  R2 --> S[左侧导航侧栏 shell::sidebar]
  R2 --> M[中间主区域 main_router]
  R2 --> I[右侧详情检查器 inspector_slot 324px]
  M --> M1[媒体总览 PageView::Overview]
  M --> M2[全部媒体 PageView::All]
  M --> M3[9 个分类页 PageView::Category cat]
  M --> M4[最近添加 PageView::Recent]
  M --> M5[我的收藏 PageView::Favorites]
  M --> M6[精选合集 PageView::Collections]
  M --> M7[重复与相似 PageView::Duplicates]
  M --> M8[来源目录页 PageView::Source id]
  M --> M9[合集详情页 PageView::CollectionDetail id]
  M --> M10[设置中心 PageView::Settings]
  M10 --> T1[媒体目录 Directories]
  M10 --> T2[文件类型与规则 Types]
  M10 --> T3[通用与外观 General]
  M10 --> T4[性能与缓存 Performance]
  M10 --> T5[数据与隐私 Privacy]
  F --> F1[命令面板 Ctrl+K]
  F --> F2[全屏预览 preview_layer]
  F --> F3[高级筛选抽屉 / 任务中心抽屉]
  F --> F4[模态弹窗 AddDir / NewCollection / BatchTag / RemoveSource / EditExclusions 等]
  F --> F5[Toast 通知]
```

9 个分类页通过 `PageView::Category(String)` 区分，`cat` 取值为 `image`、`audio`、`video`、`font`、`design`、`model`、`doc`、`subtitle`、`archive`。侧栏「智能视图」包含：最近添加、我的收藏、精选合集、重复与相似。

`is_browsing_view(&PageView)` 判定需要分页加载条目列表的浏览视图；总览页展示分类卡与最近添加小卡，设置页与重复页使用各自的页面布局。

---

## 2. 窗口与视觉层级设计

### 2.1 自定义标题栏与系统窗口控制

- `TitleBarStyle::Hidden` + 高度 44px，`TitleBarControls::App`。
- 自绘三个窗口按钮挂接 `.window_control(WindowControl::Minimize / Maximize / Close)`，保留 Windows 11 Snap Layouts 悬停贴靠能力；标题栏空白区域由窗口过程返回 `HTCAPTION` 支持系统拖动与双击最大化，输入框区域返回 `HTCLIENT` 正常接收鼠标事件。

### 2.2 主题与动效

- 深浅双主题通过 `Theme::of(dark)` 色板对象提供颜色，与 `design/css/styles.css` 色板一致（强调色为暖珊瑚色）。
- 切换主题时 `u.dark` 改变，外层 `when(u.dark.get()).otherwise(...)` 用新主题色板重建内容树，配合 `transition_colors().duration(220)` 与 `animate_layout` 平滑过渡。
- 页面切换 `navigate()` 在进入不同视图时调用 `animate_layout(route_fade_layout())`（EaseOut 220ms 过渡）；按钮与开关带 `transition_opacity` / `transition_colors`（140–240ms）。主题选择持久化在 `settings.theme`。

### 2.3 浮层层级与点击模型

NSH 的 `on_press`（`EventKind::Press`）派发给命中位置**最内层且注册了 Press 监听的节点**。基于这一特性，项目采用以下浮层结构：

- **全局浮层挂在 `lib.rs` 根节点末尾**：作为 `root` 最后的绝对定位子节点（`.absolute().inset_0()`），带高 `z_index`（抽屉约 115、模态弹窗约 120、其他高层浮层 130+、全屏预览 150），覆盖在 `workspace` 上方且不被内部容器裁切。
- **预览背景点击关闭**：预览中部的内容舞台容器（`flex_1` 充满四周留白区域）注册 `.on_press(move || u.close_preview())`；同时给文本阅读卡、视频卡、音频卡与其他格式兜底卡的根节点注册一个空的 `.on_press(move || {})`。点击周边空白命中舞台容器关闭预览，点击卡片内部则被卡片自身的监听器处理（文本选择、图片缩放、按钮点击）而不触发关闭。
- **排序下拉面板**：在浏览页根容器（`.relative()`）末尾挂载两个**同级**绝对定位子节点——透明背景点击层（`z_index(60)`，`inset_0`）和排序下拉面板（`z_index(70)`）。NSH 的 `z_index` 在同级兄弟之间比较，因此面板显示在同级遮罩之上；面板根节点注册空 `on_press` 吸收面板内空白区域的点击。

---

## 3. Rust 代码模块结构

| 文件 | 职责 |
|---|---|
| `src/main.rs` | Windows GUI 子系统入口，调用库入口启动应用 |
| `src/lib.rs` | 应用根组件、窗口属性、全局 `on_key` 快捷键（Ctrl+K / Esc / ← / → / Space）、系统托盘与托盘菜单（「显示映集主窗口」「退出映集」）、拖放文件夹导入、全局浮层挂载；`#[cfg(test)]` 单元与集成测试 |
| `src/model.rs` | `PageView`、`SettingsTab`、`FilterState`、`SortKey`、`SortSpec`、`RULE_SEEDS` 9 类规则种子、`MediaItem` 预览能力判断、`matches_query` 搜索语法解析 |
| `src/theme.rs` | 深浅主题色板 `Theme`、分类颜色/名称/图标字形映射 |
| `src/db.rs` | SQLite 打开与初始化、来源与条目 CRUD 与 UPSERT、标签/颜色/评分/合集持久化、`filter_sql` 与 `order_sql`、分页查询与流式搜索过滤、元数据查询 |
| `src/scanner.rs` | 两遍式目录扫描（`start_scan`）、排除与通配符匹配、纯 Rust 流式 SHA-256、目录增量对账（`reconcile_source`）、精准删除入库（`remove_paths_from_index`）、重复文件比对（`start_dupe_scan`）；测试素材生成函数仅在 `#[cfg(test)]` 下编译 |
| `src/watcher.rs` | `ReadDirectoryChangesW` 实时目录监听、监听线程生命周期管理、删除与变更双通道防抖、发送 `WorkerEvent::FsChanged` |
| `src/ui_state.rs` | `Ui` 信号状态容器、分页加载与无限滚动、筛选/搜索/排序持久化、扫描与去重任务控制与进度消费、标签/评分/收藏/颜色操作、导出元数据 JSON |
| `src/shell.rs` | 标题栏内部组件、左侧侧栏（分类计数、智能视图、来源目录与离线标记） |
| `src/views_browse.rs` | 媒体总览页、浏览页（页头、提示条、工具栏与排序下拉、筛选胶囊条、网格与列表卡片、无限滚动、多选操作条）、合集页与重复检测页 |
| `src/views_settings.rs` | 设置页 5 个子页（目录、类型规则与自定义扩展名、通用外观、性能统计、隐私与导出） |
| `src/panels.rs` | 右侧详情检查器、全屏预览舞台与 Markdown 块/富文本渲染、命令面板、高级筛选抽屉、任务中心抽屉、模态弹窗与 Toast |
| `src/text_preview.rs` | 文本预览引擎：多编码解码、Markdown 块与行内解析、DOCX ZIP 与 XML 提取、旧版 DOC 文本启发式提取；配套单元测试 |
| `src/widgets.rs` | 通用自绘控件：按钮、小按钮、图标按钮、胶囊、开关、徽章、输入框、模态框与抽屉外壳 |

---

## 4. 状态容器与线程模型

### 4.1 `Ui` 信号状态容器

`Ui` 是 `#[derive(Clone, Copy)]` 结构体，所有字段均为 `Signal<T>`（Copy 信号句柄），可按值捕获进 `move` 闭包与异步任务。

- 普通字段使用 `signal(...)`（按值相等判断跳过重复刷新）。
- 持有 `Rc<T>`、通道 `mpsc::Sender` 或文本预览对象等类型的字段使用 `signal_with(..., SignalEquals::Never)`（如 `db_sig`、`preview_doc`），每次 `set` 都通知监听者，因此连续切换不同文本文件时正文子树必定重新构建（正文区域使用 NSH `dynamic(move || ...)` 读取 `preview_doc` 与 `preview_md_raw`）。

核心信号分组：

- 导航与外观：`view`、`settings_tab`、`dark`、`layout`、`card_min`。
- 列表与计数：`items`、`total_filtered`、`sources`、`counts`、`collections`、`rules`、`exclusions`、`rev`。
- 筛选排序与搜索：`search`、`search_draft`、`filters`、`sort: Signal<SortSpec>`、`sort_menu_open`。
- 选择与详情：`selected_ids`、`inspector_id`。
- 预览：`preview_id`、`preview_play`、`preview_muted`、`preview_zoom`、`preview_pos`、`preview_dur`、`preview_err`、`preview_doc`、`preview_md_raw`、`preview_font_scale`。
- 浮层与反馈：`palette_open`、`palette_q`、`modal`、`filter_drawer`、`task_drawer`、`toast`。
- 后台任务：`task`、`history`、`tx`、`rx`、`active_task`、`sounds`。

### 4.2 线程与事件流

```mermaid
graph LR
  UI[UI 主线程 NSH 事件循环] -->|启动任务| SCAN[reelset-scan 扫描线程]
  UI -->|启动去重| DUPE[reelset-dupe 去重线程]
  SCAN -->|mpsc Progress / ScanDone| CH[共享 mpsc 通道]
  DUPE -->|mpsc Progress / DupeDone| CH
  W1[watcher 各来源监听线程] --> MGR[watcher manager 防抖线程]
  MGR -->|reconcile_source / remove_paths_from_index| DBW[(SQLite WAL 独立连接)]
  MGR -->|mpsc FsChanged| CH
  CH --> T80[UI set_interval 80ms 消费 drain_worker_events]
  T80 --> SIG[更新 task / items / counts 等 Signal]
  SIG --> UI
```

- **扫描线程**：两遍遍历，第一遍发送 `Progress` 统计进度，第二遍每 300 条一个事务批量写入。`cancel` 与 `pause` 是 `Arc<AtomicBool>`，遍历循环每 80ms 检查一次。
- **SQLite 多连接**：UI 主连接存于 `RefCell<Connection>`；扫描、监听对账与去重等后台线程各自用 `open_conn(path)` 打开独立连接。连接统一设置 `busy_timeout(8s)` 与 WAL 模式，支持并发读写。
- **监听线程组**：每个开启 `watch` 的来源目录对应一个 `watch_one` 线程，阻塞等待目录变更通知并解析 `FILE_NOTIFY_INFORMATION`；manager 线程每秒核对来源增减，按双通道防抖时间戳触发同步，完成后投递 `WorkerEvent::FsChanged`。
- **音频异步解码**：`spawn` 调用 `load_sound(file_uri).await` 解码完成后存入 `sounds` 向量持有句柄，播放声音不阻塞 UI 线程。

### 4.3 扫描任务状态流转

- 任务快照 `TaskSnapshot` 记录 `active`、`paused`、`kind`（`scan` / `dupe` 等）、`name`、`progress`（百分比）、`scanned`、`found`、`current`（当前处理路径文本）。
- 用户点击暂停/继续翻转 `pause` 原子布尔；点击取消置位 `cancel` 原子布尔，工作线程在最近的检查点退出并发送结束事件。UI 收到完成后写入 `history`（当前会话历史记录列表）并弹出 Toast 或刷新列表。
- 任务中心抽屉在 `task.active` 为真时显示进行中的任务卡，否则显示空闲说明与历史记录。

---

## 5. 数据生命周期与同步逻辑

### 5.1 条目索引状态

- **入库**：文件扩展名命中已开启规则且未被排除规则跳过，插入 `items` 表（初始 `rating=0`、`favorite=0`、`color=''`，`added_at` 取当天日期）。
- **更新**：再次扫描或实时对账时按 `path` 冲突 UPSERT，仅刷新文件系统相关字段，保留用户标注。
- **移除**（只清理数据库，不动磁盘）：
  - 实时删除事件核验磁盘不存在后直接 DELETE；
  - 手动扫描或增量对账时 `purge_missing_items` 批量核验 `!path.exists()` 后 DELETE；
  - 用户移除整个来源目录时按 `source_id` 外键 `ON DELETE CASCADE` 清理。
- 删除 `items` 行时通过外键级联同步清理 `item_tags` 与 `collection_items` 关联行，并执行清理孤儿 `tags` 的语句（`DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM item_tags)`）。

### 5.2 来源根目录离线（盘符拔出）

- 根目录整体不可访问时，`reconcile_source` 将 `sources.online = 0` 并跳过文件清理，原索引条目完整保留（避免误拔盘导致大量标签丢失）。
- 侧栏来源目录项在 `online == false` 时把图标渲染为警示色并显示「离」小标记。
- 根目录恢复可访问后，实时监听或下次扫描将其标回 `online = 1` 并对账差异。

### 5.3 实时监听双通道参数

| 通道 | 事件来源 | 防抖参数 | 动作 |
|---|---|---|---|
| 纯删除精准通道 | `FILE_ACTION_DELETED`（2）与 `FILE_ACTION_RENAMED_OLD_NAME`（4），且批次内无其他动作 | 静默 150ms / 上限 500ms | `remove_paths_from_index`：路径 `COLLATE NOCASE` 精确匹配或目录分隔符边界前缀匹配（保护同前缀兄弟目录如 `photos` 与 `photos2`），执行前确认磁盘不存在，事务批量 DELETE + 清孤儿标签 |
| 变更对账通道 | 新增、修改、重命名目标路径等含 `needs_walk` 的批次 | 静默 600ms / 上限 2500ms | `reconcile_source`：按当前已开启规则与排除规则重扫该目录、UPSERT 变更、清理不存在项；根目录不可访问只标离线 |

---

## 6. SQLite 数据模型

数据库默认路径：`%APPDATA%\ReelSet\reelset.db`（`REELSET_DB_PATH` 环境变量可指定其他路径）。首次打开自动创建全部表与索引，并写入默认排除规则、默认 `scan_rules` 开关与 `settings.theme = 'dark'`。

### 6.1 连接参数

```sql
PRAGMA journal_mode=WAL;
PRAGMA synchronous=NORMAL;
PRAGMA foreign_keys=ON;
-- 另设置 busy_timeout = 8000 毫秒
```

### 6.2 完整建表 DDL（与 `src/db.rs` 一致）

```sql
CREATE TABLE IF NOT EXISTS sources (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    path TEXT NOT NULL UNIQUE,
    enabled INTEGER NOT NULL DEFAULT 1,
    watch INTEGER NOT NULL DEFAULT 1,
    subdirs INTEGER NOT NULL DEFAULT 1,
    online INTEGER NOT NULL DEFAULT 1,
    last_scan TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
    path TEXT NOT NULL UNIQUE,
    file_name TEXT NOT NULL,
    name TEXT NOT NULL,
    ext TEXT NOT NULL,
    category TEXT NOT NULL,
    size INTEGER NOT NULL DEFAULT 0,
    mtime INTEGER NOT NULL DEFAULT 0,
    added_at TEXT NOT NULL DEFAULT (date('now')),
    rating INTEGER NOT NULL DEFAULT 0,
    favorite INTEGER NOT NULL DEFAULT 0,
    color TEXT NOT NULL DEFAULT '',
    offline INTEGER NOT NULL DEFAULT 0,
    last_seen INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_items_category ON items(category);
CREATE INDEX IF NOT EXISTS idx_items_source ON items(source_id);
CREATE INDEX IF NOT EXISTS idx_items_fav ON items(favorite);
CREATE INDEX IF NOT EXISTS idx_items_size ON items(size);
CREATE INDEX IF NOT EXISTS idx_items_mtime ON items(mtime);

CREATE TABLE IF NOT EXISTS tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE
);
CREATE TABLE IF NOT EXISTS item_tags (
    item_id INTEGER NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (item_id, tag_id)
);

CREATE TABLE IF NOT EXISTS collections (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS collection_items (
    collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    item_id INTEGER NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    PRIMARY KEY (collection_id, item_id)
);

CREATE TABLE IF NOT EXISTS scan_rules (
    key TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS custom_exts (
    ext TEXT PRIMARY KEY,
    rule_key TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS exclusions (
    pattern TEXT PRIMARY KEY
);
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
```

### 6.3 字段与关系约定

- `items.ext` 大写存储（如 `JPG`、`MD`）；`category` 取 9 个分类键之一；`name` 为去扩展名主干，`file_name` 为完整文件名。
- `items.mtime` 为 Unix 秒时间戳，供文件修改时间排序使用（对应 `idx_items_mtime` 索引）。
- `items.offline` 作为条目状态参考字段（默认 0），重复检测结果中的文件在线状态由它读取计算。
- 标签读取使用子查询 `group_concat(t.name, char(31))` 一次聚合（以 ASCII `\x1f` 分隔），在 Rust 中拆分为 `Vec<String>`，避免逐条查询产生 N+1。
- 关系图：`sources 1 ──< N items`，`items N ──< M tags`（经 `item_tags`），`items N ──< M collections`（经 `collection_items`），全部子表外键为 `ON DELETE CASCADE`。

### 6.4 `settings` 表键值规范

| 键 | 值格式 | 说明 |
|---|---|---|
| `theme` | `dark` / `light` | 当前界面主题 |
| `close_to_tray` | `true` / `false` | 关闭主窗口是否最小化到托盘 |
| `src_excl_{source_id}` | 换行/逗号/分号分隔文本 | 来源目录专属排除模式 |
| `sort:{PageView}` | `{field}:{asc\|desc}` | 排序字段与方向持久化，例如 `sort:category:image = "modified:asc"` |

`SortSpec` 字段编码：`date_added`（添加时间 `i.added_at`）、`modified`（修改时间 `i.mtime`）、`name`（文件名 `i.file_name COLLATE NOCASE`）、`size`（大小 `i.size`）、`rating`（评分 `i.rating`）。若设置值只有 `field` 没有方向后缀，按字段默认方向解析（`name` 正序，其余倒序）。

---

## 7. 查询、分页与搜索实现

### 7.1 `filter_sql` 条件

基础 `WHERE 1=1`，参数全部使用 SQLite 占位符绑定（`params_from_iter`），不拼接用户输入文本：

- `PageView::Category(c)` → `AND i.category=?`；`Favorites` → `AND i.favorite=1`；`Source(id)` → `AND i.source_id=?`；`CollectionDetail(cid)` → `AND i.id IN (SELECT item_id FROM collection_items WHERE collection_id=?)`。
- `FilterState.format`（非 `all`）：`"RAW"` 匹配 `('RAF','DNG','CR2','CR3','NEF','ARW','ORF','RW2')`，其余 `i.ext=?`。
- `filter.source_id` → `AND i.source_id=?`；`min_rating > 0` → `AND i.rating>=?`；`color` 非空 → `AND i.color=?`；`fav_only` → `AND i.favorite=1`。

### 7.2 分页与搜索路径

- `PAGE_SIZE = 1000`；`Ui` 保存 `items`（当前已加载的条目）和 `total_filtered`（`count_items` 精确计数）。
- 搜索为空：`SELECT {ITEM_COLS}, {TAGS_SELECT} FROM items i {where_sql} ORDER BY {order} LIMIT {limit} OFFSET {offset}`。
- 搜索非空：`query_filtered_stream` 用 SQL 游标按 `ORDER BY` 逐行读取并在 Rust 侧用 `matches_query` 过滤（多关键词 AND、`type:`/`ext:`/`tag:`/`fav:`/`rating:` 属性语法），跳过前 `offset` 条并收集 `limit` 条即停。
- 每次 `ORDER BY` 末尾带 `i.id {dir}` 二级排序，保证分页游标稳定。`load_more_items` 以当前 `items.len()` 为 `offset` 追加下一页；`reload_items_preserving` 保留当前已加载条数重新查询。

---

## 8. 预览架构说明

- `open_preview(id)` 重置播放与缩放状态，若 `item.can_text_preview()` 则调用 `text_preview::load_text_preview` 加载文本数据到 `preview_doc`，设置 `preview_id` 后延迟 160ms 将 `preview_play` 置为 `true` 触发视频播放。
- `preview_stage` 根据当前条目类型互斥挂载四种舞台：视频舞台（`video()` + 自绘控制浮层）、音频舞台（`audio_stage`）、图片舞台（`image()` + 缩放容器）、通用信息卡舞台（含字体字样展示），文本预览由独立的 `text_stage`（`preview_doc.is_some()`）显示。
- `text_stage` 正文放在 `dynamic(move || ...)` 区域中，读取 `u.preview_doc.get()` 与 `u.preview_md_raw.get()`：切换文件或切换 Markdown 原文/渲染时整个滚动内容区按新数据重建；字号缩放则通过每个 `text` 上的响应式 `text_size` 与 `line_height` 闭包局部生效，无需重建节点树。

---

## 9. 文件目录与构建产物布局

程序运行时写入用户数据目录的位置：

```text
%APPDATA%\ReelSet\
├─ reelset.db                   # SQLite 主数据库（WAL 模式，伴随 -wal / -shm 文件）
├─ tray-icon.png                # 从 exe 内嵌字节释放到磁盘的托盘图标文件
└─ reelset-metadata-export.json # 用户在「设置 → 数据与隐私」点击导出后生成的元数据备份
```

编译与打包输出：

- `target/release/nsh-app-reelset.exe`：`cargo build --release` 产出的独立可执行文件（内嵌应用图标与 VERSIONINFO）。
- `dist/ReelSet-Setup-<版本号>-x64.exe`：`scripts/build-installer.ps1` 调用 Inno Setup 6 根据 `installer/ReelSet.iss` 生成的安装包（默认安装为 `%LOCALAPPDATA%\Programs\ReelSet\ReelSet.exe`，含快捷方式与卸载项）。
- `dist/ReelSet-Portable-<版本号>-x64.zip`：免安装便携压缩包，内部为 `ReelSet/ReelSet.exe`（由 Release 可执行文件重命名而来）及 `ReelSet/使用说明.txt`。
