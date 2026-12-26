# 映集 ReelSet · 交互流程、状态机与数据/技术模型

> 本文补充 PRD 之外的落地结构：页面信息架构、核心业务状态机、SQLite 表结构、扫描与索引状态流转、前后端命令边界与非破坏式安全设计。
> 可直接在支持 Mermaid 的 Markdown 阅读器（如 VS Code、Typora、Obsidian）中渲染图表。

---

## 1. 桌面信息架构与页面清单

### 1.1 页面地图

```mermaid
graph TD
  A[映集 ReelSet 主窗口] --> B[媒体总览 Overview]
  A --> C[全部媒体 All Media]
  A --> D[大类浏览 Category]
  A --> E[智能视图 Smart Views]
  A --> F[来源目录视图 Source View]
  A --> G[精选合集 Collections]
  A --> H[重复与相似 Duplicates]
  A --> I[设置中心 Settings]
  A --> J[浮层与全局组件]

  D --> D1[图片 image]
  D --> D2[音频 audio]
  D --> D3[视频 video]
  D --> D4[字体 font / 设计 design / 3D model]
  D --> D5[文档 doc / 字幕与素材包 other]

  E --> E1[最近添加]
  E --> E2[我的收藏]
  E --> E3[离线文件]

  I --> I1[媒体目录]
  I --> I2[文件类型与规则]
  I --> I3[通用与外观]
  I --> I4[性能与缓存]
  I --> I5[数据与隐私]

  J --> J1[右侧详情检查器 Inspector]
  J --> J2[全局搜索/命令面板 Ctrl+K]
  J --> J3[全屏预览与播放器 Modal]
  J --> J4[高级筛选抽屉 Drawer]
  J --> J5[任务中心抽屉 Task Drawer]
```

### 1.2 页面状态与 Hash 锚点对应（原型评审用）

原型使用单页应用结构，所有功能集中在 `design/index.html`，支持以下 Hash 链接直达：

| Hash 链接 | 对应界面 | 原型可体验交互 |
|---|---|---|
| `index.html#overview`（或空 Hash） | 媒体总览 | 欢迎横幅、八大类卡片、最近添加、合集入口 |
| `index.html#all` | 全部媒体 | 跨类统一网格/列表、筛选与排序 |
| `index.html#cat-image` | 图片分类 | RAW 筛选、4:3 摄影缩略图、EXIF 详情 |
| `index.html#cat-audio` | 音频分类 | 专辑方图、波形角标、试听播放器 |
| `index.html#cat-video` | 视频分类 | 4K/时长角标、播放预览与进度拖动 |
| `index.html#cat-font` | 字体分类 | 字形缩略卡、全屏实时试衣间 |
| `index.html#cat-design` | 设计源文件 | PSD/AI 画板视觉卡片；顶部出现「未开启扫描」温和提示条 |
| `index.html#cat-model` | 3D 模型 | 线框模型缩略图与模型信息 |
| `index.html#cat-doc` | 文档与电子书 | PDF 封面卡片、页数元数据 |
| `index.html#cat-other` | 字幕与素材包 | 字幕关联提示、压缩包不解压策略说明 |
| `index.html#favorites` / `#recent` / `#offline` | 智能视图 | 收藏聚合、最近入库、离线缓存浏览 |
| `index.html#collections` | 精选合集 | 拼贴封面、智能合集标识、新建合集弹窗 |
| `index.html#duplicates` | 重复与相似 | 保留项切换、加入待清理清单、忽略与重置演示 |
| `index.html#settings-directories` | 设置·媒体目录 | 添加目录（浏览器目录选择尝试 + 手动路径）、模拟扫描进度、排除规则、移除确认 |
| `index.html#settings-types` | 设置·文件类型与规则 | 9 类扫描开关、自定义扩展名添加、RAW/字幕关联开关 |
| `index.html#settings-general` | 设置·通用与外观 | 深浅色主题、缩略图尺寸、快捷键表 |
| `index.html#settings-performance` | 设置·性能与缓存 | 缓存分布图、并发线程滑块、清缓存 |
| `index.html#settings-privacy` | 设置·数据与隐私 | 本地优先声明、真实下载示例元数据 JSON、备份重建确认 |

---

## 2. 核心业务状态机

### 2.1 媒体条目索引状态（Item Lifecycle）

```mermaid
stateDiagram-v2
  [*] --> Discovered : 目录遍历发现
  Discovered --> Queued : 扩展名/魔数命中启用规则
  Discovered --> Ignored : 排除规则/未启用格式/伪装可执行文件
  Queued --> MetaReady : 基础元数据写入完成
  MetaReady --> Hashing : 后台队列提取哈希
  MetaReady --> ThumbPending : 排队生成预览
  Hashing --> Ready : SHA-256 完成
  ThumbPending --> Ready : 缩略图/波形可用
  Hashing --> DegradedReady : 哈希超时但基础信息可用
  ThumbPending --> DegradedReady : 解码失败(使用格式占位卡)
  Ready --> MissingOnDisk : 同在线来源下文件被外部删除
  MissingOnDisk --> Ready : 30 秒宽限期内恢复或重命名匹配
  MissingOnDisk --> ArchivedIndex : 超过保留期清理索引(标签可导出备份)
  Ready --> SourceOffline : 所属外接盘/NAS 断开
  ThumbPending --> SourceOffline
  SourceOffline --> Ready : 卷序列号匹配重新挂载 + 快速校验
```

**设计要点**：
- `Ready`、`DegradedReady`、`SourceOffline` 都允许在媒体库列表中展示；只有 `SourceOffline` 不可读取原始像素/码流。
- 元数据（标签、评分、合集关系）与物理文件存在性解耦：拔盘不会让用户的标签丢失。
- `ArchivedIndex` 仅清理图片解码缓存与内部数据库行，绝不动磁盘文件（即使磁盘文件已不在）。

### 2.2 扫描任务状态机

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Running : start_scan(sourceIds)
  Running --> Paused : pause_scan()
  Paused --> Running : resume_scan()
  Running --> Cancelling : cancel_scan()
  Paused --> Cancelling : cancel_scan()
  Cancelling --> Cancelled : 当前批次事务提交后停止(已入库数据保留)
  Running --> Completed : 所有队列与收尾任务完成
  Running --> Failed : 根目录不可读且非临时离线
  Completed --> [*]
  Cancelled --> [*]
  Failed --> [*]
```

---

## 3. 数据库模型（SQLite + FTS5）

### 3.1 设计原则

- 默认使用 **SQLite（WAL 模式）**，零外部数据库部署，适合桌面单机。
- 文件路径与内容哈希分开处理：路径会变（重命名/移动），哈希用于内容级去重与移动识别。
- 标签、合集与媒体为多对多关系；智能合集规则存 JSON 表达式树，查询时翻译为参数化 SQL `WHERE` 子句（严禁字符串拼接用户输入，防 SQL 注入）。
- 数据库只存元数据、标签与缩略图文件引用；缩略图二进制文件存文件系统缓存目录（避免数据库膨胀到几十 GB）。

### 3.2 核心表 DDL 示意

```sql
-- 多库支持：每个媒体库一个独立 SQLite 文件；libraries 为全局注册表（或存于全局 config.db）
CREATE TABLE IF NOT EXISTS sources (
  id                INTEGER PRIMARY KEY AUTOINCREMENT,
  display_name      TEXT NOT NULL,
  root_path         TEXT NOT NULL,              -- 规范化绝对路径（统一分隔符，去末尾斜杠）
  volume_serial     TEXT,                       -- Windows 卷序列号或文件系统 UUID，用于重挂载识别
  volume_label      TEXT,
  is_online         INTEGER NOT NULL DEFAULT 1,
  scan_enabled      INTEGER NOT NULL DEFAULT 1,
  watch_enabled     INTEGER NOT NULL DEFAULT 1,
  include_subdirs   INTEGER NOT NULL DEFAULT 1,
  custom_excludes   TEXT NOT NULL DEFAULT '[]', -- JSON 数组：字符串通配符
  last_scan_at      INTEGER,
  last_scan_status  TEXT,
  created_at        INTEGER NOT NULL,
  UNIQUE(root_path)
);

CREATE TABLE IF NOT EXISTS scan_rules (
  type_key          TEXT PRIMARY KEY,           -- image/audio/video/font/design/model/doc/subtitle/archive/custom
  enabled           INTEGER NOT NULL DEFAULT 0,
  extensions        TEXT NOT NULL,              -- JSON 数组：小写无点扩展名
  is_user_modified  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS media_items (
  id                INTEGER PRIMARY KEY AUTOINCREMENT,
  source_id         INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
  relative_path     TEXT NOT NULL,              -- 相对 root_path 的路径，离线重挂盘符时可拼回
  file_name         TEXT NOT NULL,
  ext               TEXT NOT NULL,              -- 小写扩展名（不含点）
  category          TEXT NOT NULL,              -- image/audio/video/font/design/model/doc/other
  file_size         INTEGER NOT NULL DEFAULT 0,
  mtime_ns          INTEGER NOT NULL DEFAULT 0, -- 修改时间纳秒，用于快速增量判断
  ctime_ns          INTEGER NOT NULL DEFAULT 0,
  added_at          INTEGER NOT NULL,
  indexed_at        INTEGER NOT NULL,
  index_state       TEXT NOT NULL DEFAULT 'QUEUED',
  is_present        INTEGER NOT NULL DEFAULT 1, -- 0 表示来源在线但磁盘上已找不到（missing）
  quick_hash        TEXT,                       -- 头尾抽样快速哈希，辅助移动/重命名匹配
  sha256            TEXT,                       -- 完整哈希（后台低优先级填充）
  rating            INTEGER NOT NULL DEFAULT 0 CHECK (rating BETWEEN 0 AND 5),
  color_label       TEXT NOT NULL DEFAULT '',   -- red/orange/green/blue/purple/''
  is_favorite       INTEGER NOT NULL DEFAULT 0,
  duration_ms       INTEGER,                    -- 音视频时长；非时长类为 NULL
  width             INTEGER,                    -- 图片/视频宽
  height            INTEGER,                    -- 图片/视频高
  meta_json         TEXT NOT NULL DEFAULT '{}', -- EXIF、codec、fps、字体家族等结构化扩展元数据
  thumb_small       TEXT,                       -- 相对缓存目录路径（256px）
  thumb_large       TEXT,                       -- 相对缓存目录路径（512/1024px）
  preview_state     TEXT NOT NULL DEFAULT 'PENDING',
  UNIQUE(source_id, relative_path)
);

CREATE INDEX IF NOT EXISTS idx_media_cat_added ON media_items(category, added_at DESC);
CREATE INDEX IF NOT EXISTS idx_media_cat_ext   ON media_items(category, ext);
CREATE INDEX IF NOT EXISTS idx_media_source    ON media_items(source_id, is_present);
CREATE INDEX IF NOT EXISTS idx_media_sha256    ON media_items(sha256) WHERE sha256 IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_media_rating    ON media_items(rating) WHERE rating > 0;
CREATE INDEX IF NOT EXISTS idx_media_favorite  ON media_items(is_favorite) WHERE is_favorite = 1;

-- 全文搜索（文件名、标签、扩展名）：独立 FTS5 表，由应用事务同步维护，避免路径敏感信息外泄到不期望的表
CREATE VIRTUAL TABLE IF NOT EXISTS media_fts USING fts5(
  file_name,
  tags_text,
  ext_text,
  content=''
);

CREATE TABLE IF NOT EXISTS tags (
  id                INTEGER PRIMARY KEY AUTOINCREMENT,
  name              TEXT NOT NULL UNIQUE COLLATE NOCASE,
  created_at        INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS item_tags (
  item_id           INTEGER NOT NULL REFERENCES media_items(id) ON DELETE CASCADE,
  tag_id            INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  PRIMARY KEY (item_id, tag_id)
);
CREATE INDEX IF NOT EXISTS idx_item_tags_tag ON item_tags(tag_id, item_id);

CREATE TABLE IF NOT EXISTS collections (
  id                INTEGER PRIMARY KEY AUTOINCREMENT,
  name              TEXT NOT NULL,
  is_smart          INTEGER NOT NULL DEFAULT 0,
  rule_json         TEXT,                       -- 智能合集条件树 JSON
  cover_item_ids    TEXT NOT NULL DEFAULT '[]',
  created_at        INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS collection_items (
  collection_id     INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
  item_id           INTEGER NOT NULL REFERENCES media_items(id) ON DELETE CASCADE,
  position          INTEGER NOT NULL DEFAULT 0,
  added_at          INTEGER NOT NULL,
  PRIMARY KEY (collection_id, item_id)
);

-- 相似与重复分组（P1）
CREATE TABLE IF NOT EXISTS dupe_groups (
  id                INTEGER PRIMARY KEY AUTOINCREMENT,
  kind              TEXT NOT NULL,              -- exact | similar_image | similar_video
  status            TEXT NOT NULL DEFAULT 'open', -- open | ignored | resolved
  suggested_keep_id INTEGER,
  created_at        INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS dupe_members (
  group_id          INTEGER NOT NULL REFERENCES dupe_groups(id) ON DELETE CASCADE,
  item_id           INTEGER NOT NULL REFERENCES media_items(id) ON DELETE CASCADE,
  stage            TEXT NOT NULL DEFAULT 'candidate', -- candidate | keep | trash_pending | trashed | dismissed
  similarity_score  REAL,
  PRIMARY KEY (group_id, item_id)
);

-- 撤销与操作审计日志（保障非破坏式体验可追溯）
CREATE TABLE IF NOT EXISTS operation_log (
  id                INTEGER PRIMARY KEY AUTOINCREMENT,
  action_type       TEXT NOT NULL,              -- batch_tag / move_to_trash / collection_change / xmp_export
  payload_json      TEXT NOT NULL,              -- 记录变更前后值或回收站请求信息
  reversible        INTEGER NOT NULL DEFAULT 1,
  created_at        INTEGER NOT NULL
);
```

### 3.3 ER 关系简图

```text
sources (1) ────< (N) media_items (N) >──── (N) tags  [通过 item_tags]
                         │
                         ├────< (N) collection_items >──── (1) collections
                         │
                         └────< (N) dupe_members >──── (1) dupe_groups
```

### 3.4 智能合集规则 JSON 示例

```json
{
  "op": "AND",
  "children": [
    { "field": "category", "cmp": "eq", "value": "video" },
    { "field": "width", "cmp": "gte", "value": 3840 },
    { "field": "tags", "cmp": "has_any", "value": ["B-roll", "空镜"] }
  ]
}
```

后端将该白名单字段树编译为预编译 SQL，例如 `category = ?1 AND width >= ?2 AND id IN (...)`，操作符与字段名均走枚举白名单映射。

---

## 4. 缓存目录与文件布局

以 Windows 为例（`%LOCALAPPDATA%\ReelSet\`）：

```text
%APPDATA%\ReelSet\
├─ config.json                 # 全局窗口状态、主题、快捷键、媒体库注册列表
└─ libraries\
   ├─ personal.db              # 个人素材库 SQLite 主库（-wal/-shm 自动管理）
   └─ personal.backups\        # 最近 3 份数据库自动快照

%LOCALAPPDATA%\ReelSet\
├─ cache\
│  ├─ thumbs\{hash前2位}\{sha256}_256.webp
│  ├─ thumbs\{hash前2位}\{sha256}_512.webp
│  ├─ previews\{sha256}_1024.jpg
│  ├─ waveforms\{sha256}.json   # 预计算峰值数组，播放时即时绘制任意缩放波形
│  ├─ fonts\                    # 临时授权字体预览句柄（非复制字库）
│  └─ proxies\                  # 极少数浏览器无法直接解码的视频临时低码率代理（LRU 淘汰）
└─ logs\                        # 滚动诊断日志（默认路径脱敏）
```

- **按内容哈希命名缩略图**：同一文件在多个目录有完全重复副本时，只存一份缩略图，天然节省缓存空间；文件修改后哈希改变，旧缩略图可在清理时按「无引用哈希」回收。
- **缩略图色彩管理**：读取嵌入 ICC Profile 并转换到 sRGB 再编码缩略图；RAW 内嵌 JPEG 同样过一遍 ICC 处理，保证与 Photoshop/Lightroom 观感一致。
- **磁盘写权限隔离**：默认对 `sources.root_path` 只申请读取权限；写 XMP 或删除文件均显式弹窗确认后执行。

---

## 5. 核心层与 UI 层边界（原生 Rust GPUI 架构示意）

不使用 WebView / Tauri IPC。整个程序为单一 Rust 原生进程（外部工具如 `ffmpeg`/`ffprobe` 或可选 mpv 播放实例另计），拆分为 **Core 业务核心 crate**（`reelset-core`，纯 Rust 库，不依赖 GUI 类型）与 **UI crate**（`gpui-kit` / GPUI 视图层）。

### 5.1 分层结构

```text
reelset-core (纯 Rust 库：扫描、SQLite、缩略图、标签、合集、查重、播放调度接口)
      ↑  调用命令 (fn / trait) + tokio::sync::mpsc 通道回传进度事件
reelset-app  (GPUI + gpui-kit 界面层：Entity / Render 视图、键盘快捷键、弹层、播放器窗口)
```

### 5.2 Core 核心接口（UI 通过服务句柄调用，绝不直接遍历磁盘或写 SQL）

```rust
// 同步或 async 核心 API 签名示意（所有写磁盘操作需显式确认令牌）
add_source(path: PathBuf, options: SourceOptions) -> Result<SourceInfo>
update_source(source_id: i64, patch: SourcePatch) -> Result<SourceInfo>
remove_source(source_id: i64) -> Result<()> // 仅删数据库记录与孤儿缓存，不动原文件
start_scan(source_ids: Vec<i64>, full_rescan: bool) -> Result<TaskId>
pause_scan(task_id: TaskId) / resume_scan(task_id: TaskId) / cancel_scan(task_id: TaskId)
query_media(query: MediaQuery) -> Result<MediaPage> // 分页/游标返回缩略图路径而非原图全尺寸解码
get_item_detail(item_id: i64) -> Result<MediaDetail>
set_item_tags(item_ids: &[i64], add: &[String], remove: &[String]) -> Result<()>
set_item_rating(item_ids: &[i64], rating: u8) -> Result<()>
thumbnail_path(item_id: i64, tier: ThumbTier) -> Option<PathBuf> // 返回 256/512/1024 WebP 缓存路径
open_external(item_id: i64, app_path: Option<PathBuf>) -> Result<()>
reveal_in_folder(item_id: i64) -> Result<()>
trash_items_confirmed(item_ids: &[i64], confirm_token: &str) -> Result<()>
```

### 5.3 Core → UI 事件回传（Channel + GPUI Entity 通知）

后台扫描线程/任务通过 `tokio::sync::mpsc` 发送批量事件；UI 侧在 GPUI 异步上下文中消费并调用 `cx.update_entity(...)` + `cx.notify()` 触发重绘：

- `ScanProgress { task_id, percent, found_count, current_name }`：**每 100–150ms 聚合批量推送一次**，切勿每发现一个文件就触发一次 UI 刷新，否则 10 万文件扫描会造成事件风暴。
- `ScanCompleted { task_id, added, updated, warnings }`
- `SourceOffline { source_id }` / `SourceOnline { source_id }`：实时文件监听 `notify` 事件经 500–1500ms 防抖去重后，增量更新内存列表与分类计数。
- `ThumbnailReady { item_id, tier, cache_path }`：只刷新当前可视区域内 `item_id` 对应的卡片图片源（局部 `cx.notify()` 或标记可见卡片索引），不重建整个媒体库模型。

**原生化内存与绘制红线**
- 网格卡片只把 `thumbnail_path(item_id, ThumbTier::Small/Medium)` 指向的预缩放 WebP 路径或 `RenderImage` 交给 GPUI，绝不把原图路径直接传给默认缓存（防止缓存原图全尺寸纹理撑爆内存/显存）。
- 自绘大图缩放时限制单张最大纹理尺寸与缓存容量（例如 `ImageCache` 按字节上限淘汰，调用 `cx.drop_image` 释放 GPU 资源）。
- 如需嵌入 libmpv `wid` 子窗口，子窗口生命周期由独立 `PlayerHost` 管理；播放窗口移动/缩放/隐藏时同步更新或停止子窗口绘制，退出时先停止解码并销毁渲染上下文再销毁 mpv handle。

---

## 6. 非破坏式安全红线（工程验收 Checklist）

1. 扫描器源码中只允许出现只读文件打开模式（`File::open` / `read`），不得对 `source` 路径调用 `remove_file`、`rename`、`create_dir_all` 或写文件。
2. 数据库迁移失败或损坏时，备份文件优先恢复；绝不通过格式化或删除目录来「解决问题」。
3. 「移除目录」「清空媒体库」「重建索引」三个动作文案中必须出现「**不会删除硬盘原始文件**」字样；其中「重建索引」因会重置未导出标签，需先提供一键导出备份按钮。
4. 「清理重复文件」默认进入应用内 `trash_pending` 状态，只有显式确认后才调用系统回收站接口；禁止调用永久删除 API。
5. 任何「整理到磁盘」重命名/移动功能（仅 P2 后续规划）默认关闭，执行前必须展示逐条前后路径对照表与同名冲突处理策略，并写入可撤销日志。
