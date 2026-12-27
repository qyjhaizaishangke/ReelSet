# 映集 ReelSet · 文件类型与分类规则说明

> 适用产品：映集 ReelSet（与 `src/model.rs` 的 `RULE_SEEDS`、`src/scanner.rs` 扫描逻辑及预览实现一致）  
> 相关文档：`./product-requirements.md`（功能 PRD） · `./ux-architecture-data.md`（交互与数据架构）

---

## 1. 分类总览

映集采用**按扩展名映射 + 分类开关过滤**的规则：一个文件在入库时只会获得一个 `category` 值，分类之间在导航上互斥；跨类组织通过标签、收藏、颜色与合集实现。

| 规则键 `key` | 分类名称 `label` | 数据库存储 `category` | 默认扫描开关 | 代表扩展名 | 内置预览方式 |
|---|---|---|---|---|---|
| `image` | 图片 | `image` | 开启 | JPG / PNG / WebP / GIF / SVG / RAW 等 | 常见图像格式内嵌大图预览；RAW 等显示信息卡 |
| `audio` | 音频 | `audio` | 开启 | MP3 / FLAC / WAV / M4A / OGG 等 | 音频试听（SourceReader + XAudio2） |
| `video` | 视频 | `video` | 开启 | MP4 / MKV / MOV / WebM 等 | Media Foundation 内嵌视频播放 |
| `font` | 字体 | `font` | 开启 | TTF / OTF / WOFF / WOFF2 / TTC / OTC | 字样占位卡 + 外部打开 |
| `design` | 设计源文件 | `design` | 关闭（按需开启） | PSD / AI / Sketch / Fig / XCF 等 | 格式信息卡 + 外部打开 |
| `model` | 3D 模型 | `model` | 关闭（按需开启） | GLB / glTF / OBJ / FBX / STL 等 | 格式信息卡 + 外部打开 |
| `doc` | 文档与电子书 | `doc` | 关闭（按需开启） | PDF / EPUB / TXT / MD / DOC / DOCX 等 | TXT / MD / DOC / DOCX 内置阅读器；其余信息卡 |
| `subtitle` | 字幕 | `subtitle` | 关闭（按需开启） | SRT / ASS / SSA / VTT / SUB / LRC | 独立分类浏览与管理 |
| `archive` | 压缩文件 | `archive` | 关闭（按需开启） | ZIP / 7Z / RAR / TAR / GZ | 只记录压缩包文件本身的元数据，不解压 |

**字幕与压缩文件各自独立**：两者拥有不同的 `category` 值、独立的设置规则卡、独立的默认开关和独立的左侧导航入口，互不混淆。

---

## 2. 完整默认扩展名清单

以下为 `src/model.rs` 中 `RULE_SEEDS` 的精确扩展名表（不区分大小写匹配，数据库中统一存为大写 `ext`）：

### 2.1 默认开启的 4 类

| 分类（`category`） | 完整扩展名列表 |
|---|---|
| **图片**（`image`） | `jpg`, `jpeg`, `png`, `gif`, `webp`, `bmp`, `tiff`, `tif`, `heic`, `heif`, `avif`, `svg`, `ico`, `jxl`, `cr2`, `cr3`, `nef`, `arw`, `dng`, `orf`, `rw2`, `raf` |
| **音频**（`audio`） | `mp3`, `wav`, `flac`, `aac`, `m4a`, `ogg`, `opus`, `wma`, `aiff`, `ape`, `ac3`, `eac3` |
| **视频**（`video`） | `mp4`, `mkv`, `mov`, `avi`, `webm`, `m4v`, `wmv`, `flv`, `mpg`, `mpeg`, `mts`, `m2ts`, `ts`, `vob`, `ogv`, `rmvb` |
| **字体**（`font`） | `ttf`, `otf`, `woff`, `woff2`, `ttc`, `otc` |

### 2.2 按需开启的 5 类

| 分类（`category`） | 完整扩展名列表 |
|---|---|
| **设计源文件**（`design`） | `psd`, `psb`, `ai`, `eps`, `sketch`, `xcf`, `fig`, `xd`, `cdr`, `kra` |
| **3D 模型**（`model`） | `glb`, `gltf`, `obj`, `fbx`, `stl`, `ply`, `dae`, `blend`, `3ds`, `usdz`, `usd` |
| **文档与电子书**（`doc`） | `pdf`, `epub`, `mobi`, `azw3`, `cbz`, `cbr`, `djvu`, `txt`, `md`, `markdown`, `doc`, `docx` |
| **字幕**（`subtitle`） | `srt`, `ass`, `ssa`, `vtt`, `sub`, `lrc` |
| **压缩文件**（`archive`） | `zip`, `7z`, `rar`, `tar`, `gz` |

未列入上述任何有效扩展名表的文件（如 `.exe`、`.bat`、`.iso`、`.xlsx`、`.pptx` 等）不会被自动索引，除非用户通过「自定义扩展名映射」把对应扩展名显式加入某个内置大类。

---

## 3. 归类判定与开关逻辑

### 3.1 扫描入库时的判定顺序

1. 读取数据库 `scan_rules` 表，筛选出 `enabled = 1` 的规则。
2. 把每个已开启规则的内置扩展名和它的自定义扩展名（`custom_exts` 表中 `rule_key` 指向该规则的项）合并为该规则的有效扩展名列表，构建小写扩展名 → `category` 的映射表。若多个已开启规则包含同一扩展名，按规则遍历顺序后写入的映射生效。
3. 遍历目录时，对每个候选普通文件读取扩展名并转小写，只有在映射表中命中才加入待入库列表；未命中的文件直接跳过，不进入 `items` 表。
4. 数据库中的 `category` 即扫描时命中规则的 `cat` 字段（与 `key` 在 9 个内置分类中一致）。

### 3.2 关闭扫描开关的行为

- 关闭某分类开关（例如「文档与电子书」）后，后续手动扫描与实时文件监听增量对账都不再把该分类扩展名收进新索引。
- 该分类此前已经入库的条目保留在数据库中，进入该分类页面仍可正常浏览、打标签与预览。
- 分类页面顶部显示提示条：「此分类当前未开启自动扫描规则；下方仅展示已索引的历史文件（已索引内容不会被删除）。」，右侧提供「开启此分类扫描」按钮一键开启该分类规则。
- 重新开启分类开关后点击「重新扫描」，即可把目录里已有的该类文件收进索引。

### 3.3 容器扩展名与归类依据

- 归类完全依据**扩展名**，不读取文件头魔数（Magic Bytes）做内容嗅探：
  - `.docx` 虽然底层是 ZIP 容器，始终归入 `doc`（开启文档规则时）；`.epub` 归入 `doc`；
  - `.zip` 归入 `archive`，软件只索引压缩包文件本身的文件名、大小、路径和修改时间，不读取或列出包内条目，绝不自动解压；
  - 字幕文件作为独立的 `subtitle` 分类管理，不会自动作为附属信息挂载到同名音视频条目上。

### 3.4 自定义扩展名映射

- 存储表：`custom_exts(ext TEXT PRIMARY KEY, rule_key TEXT NOT NULL)`，`rule_key` 对应 9 个内置规则的 `key`。
- 输入校验：自动去除首尾空白与开头的点号 `.` 并转为小写；长度须为 **1–12 位**，且全部由 ASCII 字母或数字组成，不符合条件的输入直接忽略。
- 写入规则：向 `custom_exts` 写入，若 `ext` 已存在则更新它的 `rule_key`（即把该扩展名重新指定到另一个大类）。
- 生效条件：自定义扩展名只在对应 `rule_key` 分类**开启**扫描时进入扫描器的 `ext_map`。
- 管理与移除：分类规则卡片会同时展示内置扩展名和自定义扩展名；页面下方自定义扩展名标签支持点击移除。

---

## 4. 排除与忽略规则

扫描器与增量对账在遍历目录时按以下规则跳过文件与目录：

1. **隐藏点文件/目录**：任何名称以 `.` 开头的文件或子目录直接跳过（例如 `.git`、隐藏文件夹）。
2. **临时与系统文件**：`~$` 开头的 Office 锁文件与 `desktop.ini` 跳过。
3. **符号链接目录**：`is_dir` 判断要求目录不是符号链接（`!t.is_symlink()`），不递归进入符号链接指向的子目录。
4. **全局排除表 `exclusions`**：首次初始化时写入以下默认项：
   - `node_modules`、`.git`、`.hg`、`.svn`
   - `$RECYCLE.BIN`、`System Volume Information`、`@eaDir`
   - `Thumbs.db`、`*.tmp`、`~$*`

   用户可在设置「媒体目录」页继续添加或删除通配符规则。
5. **目录专属排除词**：存放在 `settings` 表的 `src_excl_{source_id}` 键中（支持换行、半角逗号、分号或中文逗号分隔多条），在该来源扫描时与全局排除规则合并生效。

**通配符匹配规则（`wildcard_match`）**：
- 支持 `*`（匹配任意长度任意字符）与 `?`（匹配单个字符），不区分英文字母大小写。
- 依次匹配文件名与相对来源根目录的相对路径；对于含 `/` 的排除模式，还支持相对路径包含匹配。

---

## 5. 内置预览支持矩阵

一个文件入库后能否在软件里直接预览内容，由它的扩展名与分类决定：

| 预览类型 | 判定条件 | 预览表现 |
|---|---|---|
| **图片大图预览** | `can_image_preview()`：`JPG`、`JPEG`、`PNG`、`WEBP`、`SVG`、`GIF`、`BMP`、`ICO`、`TIF`、`TIFF`、`HEIC`、`HEIF`、`AVIF` | 全屏 `Contain` 等比显示、点击缩放过渡；详情栏直接显示缩略大图 |
| **视频内嵌播放** | `category == "video"` | Windows Media Foundation 播放，自绘进度条、播放/暂停、静音开关；系统缺解码器的编码提示外部播放 |
| **音频试听** | `category == "audio"`（详情栏「试听」按钮） | 通过 `load_sound` 解码并输出声音；具体编码能否解码取决于系统 SourceReader 解码器 |
| **文本阅读器** | `can_text_preview()`：`TXT`、`MD`、`MARKDOWN`、`DOC`、`DOCX` | 内置阅读器：编码自动识别（UTF-8 / UTF-16 / GBK 等）、Markdown 渲染与原文切换、DOCX 标题与正文提取、DOC 粗略文本提取；支持字号缩放与文本选中复制 |
| **字体占位展示** | `category == "font"` | 预览卡显示 `Aa Bb Cc 山与海` 字样与文件名信息（占位字样），可一键用系统默认应用打开 |
| **通用格式信息卡** | 其余未命中上述分支的格式（如 `PDF`、`EPUB`、`RAW`（CR2/RAF 等）、`PSD`、`ZIP`、`SRT` 等） | 深色卡片展示扩展名、文件名与文件大小，提供「用默认应用打开原文件」按钮 |

相机 RAW 格式（`.cr2`、`.cr3`、`.nef`、`.arw`、`.dng`、`.orf`、`.rw2`、`.raf`）会正常归入「图片」分类、出现在图片网格中并可筛选与打标，在预览弹窗中以格式信息卡展示。
