/* 映集 ReelSet · 高保真交互原型脚本
 * 仅演示前端交互与信息架构，不读取或修改真实磁盘文件。
 */
(function () {
  'use strict';

  const A = './assets/';
  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));

  function esc(value) {
    return String(value == null ? '' : value)
      .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }
  function ico(name, cls = '') {
    return `<svg class="icon ${cls}"><use href="#i-${name}"/></svg>`;
  }

  const CAT = {
    image:   { label: '图片', icon: 'image', cls: 'cat-image', color: '#63b3ff', soft: 'rgba(99,179,255,.14)', sample: '.JPG · .RAW · .HEIC', desc: '照片、插画、动图与矢量图', count: 1284 },
    audio:   { label: '音频', icon: 'audio', cls: 'cat-audio', color: '#b192ff', soft: 'rgba(177,146,255,.14)', sample: '.FLAC · .WAV · .MP3', desc: '音乐、音效、播客与录音', count: 368 },
    video:   { label: '视频', icon: 'video', cls: 'cat-video', color: '#f0786a', soft: 'rgba(240,120,106,.14)', sample: '.MP4 · .MOV · .MKV', desc: '成片、素材片段与屏幕录制', count: 96 },
    font:    { label: '字体', icon: 'font', cls: 'cat-font', color: '#f2be60', soft: 'rgba(242,190,96,.14)', sample: '.TTF · .OTF · .WOFF2', desc: '字库文件与可变字体', count: 48 },
    design:  { label: '设计源文件', icon: 'layers', cls: 'cat-design', color: '#f48ec7', soft: 'rgba(244,142,199,.14)', sample: '.PSD · .AI · .SKETCH', desc: '分层稿与矢量设计源文件', count: 36 },
    model:   { label: '3D 模型', icon: 'cube', cls: 'cat-model', color: '#52cbb4', soft: 'rgba(82,203,180,.14)', sample: '.GLB · .FBX · .OBJ', desc: '模型、网格与材质包', count: 22 },
    doc:     { label: '文档与电子书', icon: 'file-text', cls: 'cat-doc', color: '#8ba7c7', soft: 'rgba(139,167,199,.14)', sample: '.PDF · .EPUB · .CBZ', desc: '画册、设计文档与漫画', count: 24 },
    other:   { label: '字幕与素材包', icon: 'caption', cls: 'cat-other', color: '#9aa1ad', soft: 'rgba(154,161,173,.14)', sample: '.ASS · .SRT · .ZIP', desc: '外挂字幕、歌词与压缩素材包', count: 14 }
  };

  // 扫描规则键：字幕与压缩包分开配置，在侧栏合并归入「字幕与素材包」
  const SCAN_TYPES = [
    { key: 'image', label: '图片', cat: 'image', recommended: true, exts: ['jpg', 'jpeg', 'png', 'gif', 'webp', 'bmp', 'tiff', 'tif', 'heic', 'heif', 'avif', 'svg', 'ico', 'jxl', 'cr2', 'cr3', 'nef', 'arw', 'dng', 'orf', 'rw2', 'raf'] },
    { key: 'audio', label: '音频', cat: 'audio', recommended: true, exts: ['mp3', 'wav', 'flac', 'aac', 'm4a', 'ogg', 'opus', 'wma', 'aiff', 'ape', 'ac3', 'eac3', 'mid', 'midi'] },
    { key: 'video', label: '视频', cat: 'video', recommended: true, exts: ['mp4', 'mkv', 'mov', 'avi', 'webm', 'm4v', 'wmv', 'flv', 'mpg', 'mpeg', 'mts', 'm2ts', 'ts', 'vob', 'ogv', 'rmvb'] },
    { key: 'font', label: '字体', cat: 'font', recommended: true, exts: ['ttf', 'otf', 'woff', 'woff2', 'ttc', 'otc'] },
    { key: 'design', label: '设计源文件', cat: 'design', recommended: false, exts: ['psd', 'psb', 'ai', 'eps', 'sketch', 'xcf', 'fig', 'xd', 'cdr', 'kra'] },
    { key: 'model', label: '3D 模型', cat: 'model', recommended: false, exts: ['glb', 'gltf', 'obj', 'fbx', 'stl', 'ply', 'dae', 'blend', '3ds', 'usdz', 'usd'] },
    { key: 'doc', label: '文档与电子书', cat: 'doc', recommended: false, exts: ['pdf', 'epub', 'mobi', 'azw3', 'cbz', 'cbr', 'djvu'] },
    { key: 'subtitle', label: '字幕与歌词', cat: 'other', recommended: false, exts: ['srt', 'ass', 'ssa', 'vtt', 'sub', 'lrc'] },
    { key: 'archive', label: '压缩素材包', cat: 'other', recommended: false, exts: ['zip', '7z', 'rar', 'tar', 'gz'] }
  ];
  const scanRules = {};
  SCAN_TYPES.forEach(t => { scanRules[t.key] = t.recommended; });

  let sources = [
    { id: 's1', name: '摄影原片', path: 'D:\\Photos\\Archive', count: 862, lastScan: '今天 20:12', online: true, enabled: true, watch: true, subdirs: true },
    { id: 's2', name: '灵感参考库', path: 'E:\\Design\\References', count: 574, lastScan: '今天 20:10', online: true, enabled: true, watch: true, subdirs: true },
    { id: 's3', name: '音乐与音效', path: 'F:\\Audio\\Library', count: 312, lastScan: '昨天 23:40', online: true, enabled: true, watch: true, subdirs: true },
    { id: 's4', name: 'NAS 影像备份', path: '\\\\NAS\\MediaBackup', count: 144, lastScan: '12 月 21 日', online: false, enabled: true, watch: false, subdirs: true }
  ];

  const exclusions = ['.git', 'node_modules', '@eaDir', '.DS_Store', 'Thumbs.db', '$RECYCLE.BIN', '*.tmp'];
  const customExts = [];

  let uidSeed = 100;
  function makeItem(cat, name, fileName, ext, img, opts = {}) {
    const src = opts.sourceId || (cat === 'audio' ? 's3' : cat === 'image' || cat === 'video' ? 's1' : 's2');
    const source = sources.find(s => s.id === src) || sources[0];
    return Object.assign({
      id: 'm' + (++uidSeed),
      cat, name, fileName, ext: ext.toUpperCase(),
      img: img ? A + img : null,
      sourceId: source.id,
      path: source.path + '\\' + fileName,
      size: opts.size || (cat === 'image' ? '8.4 MB' : cat === 'audio' ? '24.6 MB' : cat === 'video' ? '486 MB' : '12.4 MB'),
      sizeNum: opts.sizeNum || 8.4,
      width: opts.width || 6000,
      height: opts.height || 4000,
      duration: opts.duration || 0,
      rating: opts.rating == null ? 3 : opts.rating,
      favorite: !!opts.favorite,
      tags: opts.tags || [],
      color: opts.color || '',
      offline: source.online === false,
      dateAdded: opts.dateAdded || '2026-12-24',
      modified: opts.modified || '2026-12-23 16:42',
      codec: opts.codec || '',
      extra: opts.extra || '',
      fontFamily: opts.fontFamily || 'Georgia, serif',
      fontDark: !!opts.fontDark,
      sample: opts.sample || 'Aa Bb Cc 0123',
      otherLine: opts.otherLine || ''
    }, opts.overrides || {});
  }

  const items = [
    makeItem('image', '冰岛·黑沙滩山脊', 'ICELAND_DSC_4821.RAF', 'RAF', 'iceland-ridge.svg', { size: '48.2 MB', sizeNum: 48.2, width: 8256, height: 5504, rating: 5, favorite: true, tags: ['冰岛', '风光', 'RAW'], color: 'orange', dateAdded: '2026-12-24', codec: 'Fujifilm RAF · 14bit', extra: 'ISO 200 · f/8 · 23mm' }),
    makeItem('image', '新宿雨夜霓虹', 'TOKYO_NIGHT_0914.jpg', 'JPG', 'tokyo-neon.svg', { size: '12.8 MB', sizeNum: 12.8, rating: 4, favorite: true, tags: ['城市', '夜景', '霓虹'], color: 'purple', dateAdded: '2026-12-24', codec: 'sRGB · Sony α7 IV', extra: 'ISO 1600 · f/2.8 · 35mm' }),
    makeItem('image', '赤陶拱门光影', 'MARRAKECH_ARCH_022.png', 'PNG', 'desert-arch.svg', { size: '18.6 MB', sizeNum: 18.6, width: 5120, height: 3360, rating: 5, favorite: true, tags: ['建筑', '暖色', '几何'], color: 'orange', dateAdded: '2026-12-23', codec: 'Display P3 · 16bit' }),
    makeItem('image', '海岸线俯瞰航拍', 'DRONE_COAST_1108.dng', 'DNG', 'coast-aerial.svg', { size: '42.1 MB', sizeNum: 42.1, width: 8192, height: 5464, rating: 4, favorite: false, tags: ['航拍', '海岸', 'RAW'], dateAdded: '2026-12-23', codec: 'DJI DNG · 12bit', extra: 'ISO 100 · f/2.8' }),
    makeItem('image', '晨雾针叶林', 'FOREST_MIST_3340.webp', 'WEBP', 'forest-mist.svg', { size: '4.8 MB', sizeNum: 4.8, width: 3840, height: 2560, rating: 4, tags: ['森林', '自然', '参考'], dateAdded: '2026-12-22', sourceId: 's2' }),
    makeItem('image', '珊瑚色休闲椅产品图', 'CHAIR_RENDER_STUDIO_v12.png', 'PNG', 'studio-chair.svg', { size: '22.3 MB', sizeNum: 22.3, width: 4800, height: 3600, rating: 5, favorite: true, tags: ['产品', '家居', '设计'], color: 'red', dateAdded: '2026-12-22', sourceId: 's2', codec: 'sRGB · 32bit 通道' }),
    makeItem('image', '叶脉微距质感', 'MACRO_LEAF_8891.heic', 'HEIC', 'macro-leaf.svg', { size: '6.1 MB', sizeNum: 6.1, width: 4032, height: 3024, rating: 3, tags: ['微距', '绿色', '纹理'], color: 'green', dateAdded: '2026-12-21', codec: 'HEIF · 10bit' }),
    makeItem('image', '极光长曝光原片', 'AURORA_DSC_7740.cr3', 'CR3', 'aurora-raw.svg', { size: '51.7 MB', sizeNum: 51.7, width: 8192, height: 5464, rating: 5, favorite: true, tags: ['极光', '星空', 'RAW'], dateAdded: '2026-12-20', codec: 'Canon CR3 · 14bit', extra: 'ISO 3200 · f/1.8 · 8s', overrides: { path: '\\\\NAS\\MediaBackup\\AURORA_DSC_7740.cr3' } }),
    makeItem('image', '极光·桌面壁纸版', 'aurora_wallpaper_4k.jpg', 'JPG', 'aurora-raw.svg', { size: '6.8 MB', sizeNum: 6.8, width: 3840, height: 2160, rating: 3, tags: ['极光', '壁纸'], dateAdded: '2026-12-19', sourceId: 's4' }),
    makeItem('image', '海岸晨雾参考板', 'moodboard_coast_reference.jpg', 'JPG', 'coast-aerial.svg', { size: '3.4 MB', sizeNum: 3.4, rating: 3, tags: ['参考', '海岸'], dateAdded: '2026-12-18', sourceId: 's2' }),

    makeItem('video', '冰川航拍 B-roll 01', 'A0042_ICESHEET_C001.mp4', 'MP4', 'video-glacier.svg', { size: '1.42 GB', sizeNum: 1420, width: 3840, height: 2160, duration: 84, rating: 5, favorite: true, tags: ['航拍', '冰川', 'B-roll'], codec: 'H.265 · 10bit · 59.94fps' }),
    makeItem('video', '沙漠旅拍预告片粗剪', 'DUNE_TEASER_CUT_v03.mov', 'MOV', 'video-dune.svg', { size: '3.86 GB', sizeNum: 3860, width: 4096, height: 2160, duration: 152, rating: 4, favorite: true, tags: ['旅拍', '预告片', '剪辑'], codec: 'ProRes 422 HQ · 23.976fps' }),
    makeItem('video', '城市夜景延时片段', 'SHIBUYA_TIMELAPSE_04.mkv', 'MKV', 'tokyo-neon.svg', { size: '812 MB', sizeNum: 812, width: 3840, height: 2160, duration: 38, rating: 4, tags: ['夜景', '延时'], codec: 'AV1 · 4K · 30fps', sourceId: 's2' }),
    makeItem('video', '产品旋转展示镜头', 'CHAIR_ORBIT_MASTER.mp4', 'MP4', 'studio-chair.svg', { size: '624 MB', sizeNum: 624, width: 3840, height: 2160, duration: 26, rating: 3, tags: ['产品', '渲染'], codec: 'H.264 · 150Mbps' }),
    makeItem('video', '北欧山谷空镜备份', 'NORDIC_VALLEY_019.mov', 'MOV', 'iceland-ridge.svg', { size: '2.15 GB', sizeNum: 2150, width: 3840, height: 2160, duration: 65, rating: 4, tags: ['空镜', '风光', '离线'], codec: 'ProRes 422 · 23.976fps', sourceId: 's4' }),

    makeItem('audio', 'Midnight Tape · Synthwave', 'Midnight_Tape_04_MASTER.flac', 'FLAC', 'album-synth.svg', { duration: 232, size: '48.6 MB', sizeNum: 48.6, rating: 5, favorite: true, tags: ['Synthwave', '配乐', '无损'], codec: 'FLAC · 24bit / 96kHz · 立体声', extra: 'BPM 104 · Key F minor' }),
    makeItem('audio', 'Aerial Drift 环境氛围', 'Aerial_Drift_Ambient.wav', 'WAV', 'album-ambient.svg', { duration: 318, size: '108.2 MB', sizeNum: 108.2, rating: 4, tags: ['氛围', '环境音', '采样'], codec: 'PCM WAV · 24bit / 48kHz' }),
    makeItem('audio', '晨雾森林鸟鸣环境录音', 'FIELD_REC_FOREST_0512.wav', 'WAV', 'forest-mist.svg', { duration: 642, size: '218.4 MB', sizeNum: 218.4, rating: 4, tags: ['实地录音', '自然', '白噪音'], codec: 'BWF WAV · 96kHz · 双声道', extra: 'Loudness -18 LUFS' }),
    makeItem('audio', '播客片头音效候选 A', 'PODCAST_INTRO_V5.mp3', 'MP3', 'album-synth.svg', { duration: 18, size: '1.2 MB', sizeNum: 1.2, rating: 4, favorite: true, tags: ['播客', '片头', '音效'], codec: 'MP3 · 320kbps', extra: '峰值 -0.8 dBTP' }),
    makeItem('audio', '雨夜街道氛围 Loop', 'TOKYO_RAIN_LOOP_90bpm.ogg', 'OGG', 'tokyo-neon.svg', { duration: 64, size: '4.8 MB', sizeNum: 4.8, rating: 3, tags: ['Loop', '雨声', '城市'], codec: 'Vorbis · q8', extra: 'BPM 90' }),
    makeItem('audio', '机械快门音效组 03', 'CAMERA_SHUTTER_MECH_03.aiff', 'AIFF', 'album-ambient.svg', { duration: 4, size: '1.8 MB', sizeNum: 1.8, rating: 3, tags: ['音效', '机械'], codec: 'AIFF · 24bit / 48kHz' }),

    makeItem('font', 'Noto Serif SC 思源宋体', 'NotoSerifSC-SemiBold.otf', 'OTF', null, { size: '18.2 MB', sizeNum: 18.2, rating: 5, favorite: true, tags: ['衬线', '中文', '标题'], fontFamily: '"Songti SC", SimSun, Georgia, serif', sample: '山与海之间 · 光影留驻', extra: '静态 OTF · 65,355 字形' }),
    makeItem('font', 'Inter Display 可变字重', 'InterDisplay-Variable.ttf', 'TTF', null, { size: '820 KB', sizeNum: 0.82, rating: 5, favorite: true, tags: ['无衬线', 'UI', '可变字体'], fontFamily: 'Inter, Arial, sans-serif', sample: 'Design with rhythm', fontDark: true, extra: 'Variable · wght 100–900' }),
    makeItem('font', '霞鹜文楷 屏幕阅读优化', 'LXGWWenKai-Regular.ttf', 'TTF', null, { size: '19.4 MB', sizeNum: 19.4, rating: 4, tags: ['手写感', '正文', '开源'], fontFamily: '"Kaiti SC", KaiTi, serif', sample: '清风徐来，水波不兴', extra: 'SIL Open Font License' }),
    makeItem('font', 'JetBrains Mono 等宽字体', 'JetBrainsMono-Bold.woff2', 'WOFF2', null, { size: '126 KB', sizeNum: 0.13, rating: 4, tags: ['等宽', '代码', '英文'], fontFamily: 'Consolas, monospace', sample: 'const reel = { media: 42 }', fontDark: true, extra: 'Web Open Font Format 2' }),

    makeItem('design', '品牌视觉主 KV 分层稿', 'REELSET_BRAND_KV_v18_final.psd', 'PSD', null, { size: '486 MB', sizeNum: 486, width: 6000, height: 3375, rating: 5, favorite: true, tags: ['品牌', 'KV', '分层'], extra: '142 个图层 · 16 个智能对象' }),
    makeItem('design', '音乐节主视觉矢量源文件', 'SYNTH_FESTIVAL_POSTER_v6.ai', 'AI', null, { size: '84.2 MB', sizeNum: 84.2, width: 2480, height: 3508, rating: 4, tags: ['海报', '矢量', '音乐'], extra: 'Adobe Illustrator · CMYK' }),
    makeItem('design', '播客封面组件库 Sketch', 'PODCAST_COVERS_UI.sketch', 'SKETCH', null, { size: '36.8 MB', sizeNum: 36.8, rating: 3, tags: ['UI', '组件库'], extra: '38 个 Artboard' }),
    makeItem('design', '字体海报肌理实验', 'TYPE_POSTER_EXPERIMENT_v02.psb', 'PSB', null, { size: '1.12 GB', sizeNum: 1120, width: 8000, height: 10000, rating: 4, tags: ['字体', '实验', '肌理'], extra: 'PSB 大型文档 · 86 个图层' }),

    makeItem('model', '北欧休闲椅高精度模型', 'LoungeChair_Nordic_v3.glb', 'GLB', 'model-lounge.svg', { size: '42.6 MB', sizeNum: 42.6, rating: 5, favorite: true, tags: ['家具', '模型', 'PBR'], extra: '128,400 面 · 4K PBR 贴图' }),
    makeItem('model', '极简建筑展馆白模', 'Pavilion_Concept_02.fbx', 'FBX', 'model-lounge.svg', { size: '18.9 MB', sizeNum: 18.9, rating: 4, tags: ['建筑', '白模'], extra: '86 个网格体 · 无贴图' }),

    makeItem('doc', 'FORM & SPACE 建筑年刊', 'FORM_AND_SPACE_ISSUE_12.pdf', 'PDF', 'editorial-pdf.svg', { size: '68.4 MB', sizeNum: 68.4, rating: 5, favorite: true, tags: ['建筑', '杂志', '画册'], extra: '248 页 · PDF/X-4' }),
    makeItem('doc', '冰岛胶片摄影集（电子版）', 'Iceland_Film_Book.epub', 'EPUB', 'iceland-ridge.svg', { size: '124 MB', sizeNum: 124, rating: 4, tags: ['摄影集', '电子书'], extra: '固定版式 EPUB · 176 页' }),
    makeItem('doc', '北欧设计档案第 03 卷', 'NORDIC_DESIGN_ARCHIVE_03.cbz', 'CBZ', 'desert-arch.svg', { size: '312 MB', sizeNum: 312, rating: 4, tags: ['图集', 'CBZ'], extra: '184 张内嵌图像 · 无损页面' }),

    makeItem('other', '冰川航拍中英双语字幕', 'A0042_ICESHEET_C001.zh-CN.ass', 'ASS', null, { size: '24 KB', sizeNum: 0.024, rating: 4, tags: ['字幕', '双语'], otherLine: '已自动关联视频 · A0042_ICESHEET_C001.mp4' }),
    makeItem('other', '播客片头歌词字幕', 'PODCAST_INTRO_V5.lrc', 'LRC', null, { size: '6 KB', sizeNum: 0.006, tags: ['歌词', '音频关联'], otherLine: '时间轴匹配 · 21 行' }),
    makeItem('other', '品牌提案情绪板打包素材', 'Moodboard_Assets_Pack_Dec.zip', 'ZIP', null, { size: '1.84 GB', sizeNum: 1840, tags: ['素材包', '不自动解压'], otherLine: '128 个内部条目 · 仅索引包信息', extra: '安全策略：仅列出内部清单，绝不自动解压执行' })
  ];

  // 设置极光原片为 NAS 来源以便演示离线索引保留逻辑
  const auroraRaw = items.find(i => i.fileName === 'AURORA_DSC_7740.cr3');
  if (auroraRaw) { auroraRaw.sourceId = 's4'; auroraRaw.offline = true; auroraRaw.path = sources[3].path + '\\' + auroraRaw.fileName; }

  let collections = [
    { id: 'c1', name: '冰岛与高地风光', note: '手动合集 · 旅行拍摄灵感', ids: items.filter(i => i.tags.includes('冰岛') || i.tags.includes('航拍')).map(i => i.id) },
    { id: 'c2', name: 'UI 与视觉情绪板', note: '手动合集 · 设计项目参考', ids: items.filter(i => i.sourceId === 's2').map(i => i.id) },
    { id: 'c3', name: '播客包装与片头音效', note: '智能规则 · 标签包含「播客」', ids: items.filter(i => i.tags.includes('播客')).map(i => i.id), smart: true, ruleText: '标签 包含「播客」' },
    { id: 'c4', name: '品牌字体与海报字体备选', note: '手动合集 · 字形搭配测试', ids: items.filter(i => i.cat === 'font').map(i => i.id) },
    { id: 'c5', name: '4K 视频与 ProRes 素材', note: '智能规则 · 视频 且 宽度 ≥ 3840', ids: items.filter(i => i.cat === 'video' && i.width >= 3840).map(i => i.id), smart: true, ruleText: '分类 = 视频 且 宽度 ≥ 3840' },
    { id: 'c6', name: 'RAW 原片精选五星', note: '智能规则 · 格式为 RAW 且 评分 = 5', ids: items.filter(i => i.rating === 5 && ['RAF', 'DNG', 'CR3'].includes(i.ext)).map(i => i.id), smart: true, ruleText: '格式 ∈ RAW 且 评分 = 5' }
  ];

  const state = {
    view: 'overview',
    category: 'all',
    sourceId: null,
    currentCollectionId: null,
    layout: 'grid',
    sort: 'dateAdded',
    cardMin: 198,
    search: '',
    filters: { format: 'all', rating: 0, favorite: false, source: 'all', color: '', offlineOnly: false },
    selected: new Set(),
    inspectorId: null,
    settingsTab: 'directories',
    theme: 'dark',
    previewId: null,
    previewContext: [],
    previewZoom: false,
    playing: false,
    playProgress: 28,
    dupeResolved: new Set(),
    dupeKeep: { g1: 'd1a', g2: 'd2a', g3: 'd3a' },
    scanJob: null,
    taskHistory: [
      { title: '增量扫描 · 摄影原片', time: '今天 20:12', desc: '新增 18 个文件，更新 6 个，移除 0 个', status: 'done' },
      { title: '智能重复扫描（pHash）', time: '昨天 22:10', desc: '发现 3 组相似候选，等待人工确认', status: 'warn' }
    ],
    customDirExcludes: {}
  };

  let scanTimer = null;
  let playTimer = null;
  let commandFocusIndex = 0;
  let currentCommandResults = [];

  /* =========================================================
     动效核心：方向感页面转场、FLIP 补间、可打断浮层生命周期
     ========================================================= */
  const MOTION = {
    out: 'cubic-bezier(.16, 1, .3, 1)',
    std: 'cubic-bezier(.2, .8, .2, 1)',
    spring: 'cubic-bezier(.2, .95, .3, 1.05)',
    exit: 'cubic-bezier(.4, 0, 1, 1)'
  };
  let prevRenderState = null;
  let routeGhostEl = null;
  let inspectorGhostEl = null;

  function motionReduced() {
    return !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);
  }
  function playAnim(el, keyframes, opts = {}) {
    if (!el || motionReduced() || typeof el.animate !== 'function') return null;
    try {
      return el.animate(keyframes, Object.assign({ duration: 240, easing: MOTION.out, fill: 'none' }, opts));
    } catch (_) { return null; }
  }
  function onAnimDone(anim, duration, cb) {
    let called = false;
    const finish = () => {
      if (called) return;
      called = true;
      clearTimeout(timer);
      cb();
    };
    const timer = setTimeout(finish, Math.max(duration + 80, 120));
    if (anim) anim.finished.then(finish, finish);
    else setTimeout(finish, 0);
  }
  function popScale(el, scale = 1.18, duration = 220) {
    playAnim(el, [
      { transform: 'scale(1)' },
      { transform: `scale(${scale})`, offset: 0.45 },
      { transform: 'scale(1)' }
    ], { duration, easing: MOTION.std });
  }

  function currentRouteKey() {
    return `${state.view}|${state.category}|${state.sourceId || ''}|${state.currentCollectionId || ''}`;
  }
  function currentFilterSignature() {
    return JSON.stringify(state.filters) + '|' + state.search + '|' + state.sort;
  }
  function navDirectionFromButton(btn) {
    const active = $('.sidebar .nav-item.active');
    if (!btn || !active || btn === active) return 1;
    const diff = btn.getBoundingClientRect().top - active.getBoundingClientRect().top;
    return Math.abs(diff) < 4 ? 1 : (diff > 0 ? 1 : -1);
  }

  function makeFixedGhost(contentNode, rect, extraClass, cssVars = '') {
    const wrap = document.createElement('div');
    wrap.className = 'motion-ghost ' + extraClass;
    wrap.setAttribute('aria-hidden', 'true');
    wrap.style.cssText = `left:${rect.left}px;top:${rect.top}px;width:${rect.width}px;height:${rect.height}px;${cssVars}`;
    const clone = contentNode.cloneNode(true);
    clone.querySelectorAll('[id]').forEach(n => n.removeAttribute('id'));
    clone.removeAttribute('id');
    wrap.appendChild(clone);
    document.body.appendChild(wrap);
    return wrap;
  }

  function captureCardRects() {
    const map = new Map();
    $$('.media-card[data-item-id]').forEach(el => {
      if (el._flipAnim) { try { el._flipAnim.cancel(); } catch (_) {} el._flipAnim = null; }
      map.set(el.dataset.itemId, el.getBoundingClientRect());
    });
    return map;
  }
  function playCardFLIP(firstRects, duration = 320) {
    if (!firstRects || motionReduced()) return;
    $$('.media-card[data-item-id]').slice(0, 48).forEach(el => {
      const first = firstRects.get(el.dataset.itemId);
      if (!first) return;
      const last = el.getBoundingClientRect();
      const dx = first.left - last.left, dy = first.top - last.top;
      if (Math.abs(dx) < 1 && Math.abs(dy) < 1) return;
      if (el._flipAnim) el._flipAnim.cancel();
      el._flipAnim = playAnim(el, [
        { transform: `translate3d(${dx.toFixed(1)}px, ${dy.toFixed(1)}px, 0)` },
        { transform: 'translate3d(0, 0, 0)' }
      ], { duration, easing: MOTION.out });
    });
  }

  /* 左侧导航激活胶囊平滑跟随 */
  function initNavGlider() {
    const scrollBox = $('.sidebar-scroll');
    if (!scrollBox || $('#navGlider')) return;
    const g = document.createElement('div');
    g.className = 'nav-glider';
    g.id = 'navGlider';
    g.setAttribute('aria-hidden', 'true');
    scrollBox.prepend(g);
    $('#sidebar').classList.add('has-nav-glider');
    syncNavGlider(false);
    window.addEventListener('resize', () => syncNavGlider(false));
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(() => syncNavGlider(false)).catch(() => {});
  }
  function syncNavGlider(animate = true) {
    const g = $('#navGlider');
    const scrollBox = $('.sidebar-scroll');
    if (!g || !scrollBox) return;
    const active = $('.sidebar-scroll .nav-item.active');
    if (!active) {
      playAnim(g, [{ opacity: 1 }, { opacity: 0 }], { duration: 150 });
      g.style.opacity = '0';
      return;
    }
    const br = active.getBoundingClientRect(), sr = scrollBox.getBoundingClientRect();
    const next = { y: br.top - sr.top + scrollBox.scrollTop, h: br.height };
    const prev = g._pos || next;
    g.style.transform = `translate3d(0, ${next.y.toFixed(1)}px, 0)`;
    g.style.height = `${next.h.toFixed(1)}px`;
    g.style.opacity = '1';
    if (animate && (Math.abs(prev.y - next.y) > 1 || Math.abs(prev.h - next.h) > 1)) {
      playAnim(g, [
        { transform: `translate3d(0, ${prev.y.toFixed(1)}px, 0)`, height: `${prev.h.toFixed(1)}px`, opacity: 1 },
        { transform: `translate3d(0, ${next.y.toFixed(1)}px, 0)`, height: `${next.h.toFixed(1)}px`, opacity: 1 }
      ], { duration: 330, easing: MOTION.out });
    }
    g._pos = next;
  }

  /* 页面入场编排：不同区域错峰归位，避免整页死板平移 */
  function animateMainEntrance(kind, direction = 1) {
    const main = $('#mainContent');
    if (kind === 'route' || kind === 'initial') {
      const blocks = $$('.view-page > .welcome-banner, .view-page > .page-header, .view-page > .callout, .view-page > .smart-rule-card, .view-page > .library-toolbar', main).slice(0, 6);
      blocks.forEach((el, i) => playAnim(el, [
        { opacity: 0, transform: `translate3d(${(direction * 10).toFixed(0)}px, 12px, 0)` },
        { opacity: 1, transform: 'translate3d(0, 0, 0)' }
      ], { duration: 320, delay: Math.min(i, 4) * 22, easing: MOTION.out, fill: 'backwards' }));

      const itemsEls = $$('.category-showcase .category-card, .media-grid .media-card, .collection-grid .collection-card, .media-list .media-row, .dupe-group, .setting-card, .empty-state', main).slice(0, 20);
      itemsEls.forEach((el, i) => playAnim(el, [
        { opacity: 0, transform: 'translate3d(0, 14px, 0) scale(.988)' },
        { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' }
      ], { duration: 340, delay: 30 + Math.min(i, 11) * 18, easing: MOTION.out, fill: 'backwards' }));

      if (kind === 'initial') {
        const fans = $$('.welcome-art .fan-card', main);
        fans.forEach((f, i) => playAnim(f, [
          { opacity: 0, transform: 'translateY(20px) scale(.9) rotate(0deg)' },
          { opacity: 1 }
        ], { duration: 480, delay: 90 + i * 55, easing: MOTION.spring, fill: 'backwards' }));
      }
    } else if (kind === 'tab') {
      const stack = $('.settings-stack', main);
      playAnim(stack, [
        { opacity: 0, transform: `translate3d(${direction * 18}px, 0, 0)` },
        { opacity: 1, transform: 'translate3d(0, 0, 0)' }
      ], { duration: 260, easing: MOTION.out });
      popScale($('.settings-nav button.active .icon', main), 1.18, 240);
    } else if (kind === 'layout') {
      playAnim($('.media-grid, .media-list, .empty-state', main), [
        { opacity: .25, transform: 'scale(.986) translateY(8px)' },
        { opacity: 1, transform: 'scale(1) translateY(0)' }
      ], { duration: 280, easing: MOTION.out });
      popScale($('.view-segment button.active .icon', main), 1.2, 230);
    } else if (kind === 'filter') {
      $$('.media-grid .media-card, .media-list .media-row', main).slice(0, 16).forEach((el, i) => {
        playAnim(el, [
          { opacity: 0, transform: 'translate3d(0, 8px, 0)' },
          { opacity: 1, transform: 'translate3d(0, 0, 0)' }
        ], { duration: 230, delay: Math.min(i, 10) * 11, easing: MOTION.out, fill: 'backwards' });
      });
      $$('.active-filter-bar .filter-tag', main).forEach(el => playAnim(el, [
        { opacity: 0, transform: 'scale(.9)' }, { opacity: 1, transform: 'scale(1)' }
      ], { duration: 200, easing: MOTION.spring }));
      playAnim($('.title-count', main), [{ opacity: .3, transform: 'translateY(3px)' }, { opacity: 1, transform: 'translateY(0)' }], { duration: 190 });
    }
  }

  /* 浮层统一入场/退场（支持快速开关打断） */
  const LAYER_CFG = {
    searchOverlay: { panel: '.command-palette', mode: 'palette' },
    actionOverlay: { panel: '.modal', mode: 'modal' },
    previewOverlay: { panel: null, mode: 'preview' },
    filterDrawer: { panel: '#filterDrawer', backdrop: 'filterBackdrop', mode: 'drawer' },
    taskDrawer: { panel: '#taskDrawer', backdrop: 'taskBackdrop', mode: 'drawer' }
  };
  function isLayerOpen(id) {
    const el = document.getElementById(id);
    return !!(el && !el.classList.contains('hidden') && el.dataset.closing !== '1');
  }
  function clearLayerAnims(el) {
    if (el._openAnims) { el._openAnims.forEach(a => { try { a.cancel(); } catch (_) {} }); el._openAnims = []; }
    if (el._closeAnims) { el._closeAnims.forEach(a => { try { a.cancel(); } catch (_) {} }); el._closeAnims = []; }
  }
  function showLayerById(id) {
    const el = document.getElementById(id);
    const cfg = LAYER_CFG[id];
    if (!el || !cfg) return;
    const token = (el._layerToken || 0) + 1;
    el._layerToken = token;
    if (el._closeTimer) { clearTimeout(el._closeTimer); el._closeTimer = null; }
    clearLayerAnims(el);
    el.dataset.closing = '0';
    el.classList.remove('hidden');

    const panel = cfg.panel === null ? el : (cfg.panel.startsWith('#') ? document.querySelector(cfg.panel) : el.querySelector(cfg.panel));
    const backdrop = cfg.backdrop ? document.getElementById(cfg.backdrop) : null;
    el.style.opacity = ''; el.style.transform = '';
    if (panel) { panel.style.opacity = ''; panel.style.transform = ''; }
    if (backdrop) { backdrop.classList.remove('hidden'); backdrop.style.opacity = ''; }

    const anims = [];
    if (backdrop && backdrop !== el) {
      const a = playAnim(backdrop, [{ opacity: 0 }, { opacity: 1 }], { duration: 190, easing: MOTION.std });
      if (a) anims.push(a);
    }
    if (cfg.mode === 'palette' && panel) {
      const a = playAnim(panel, [
        { opacity: 0, transform: 'translate3d(0, -16px, 0) scale(.962)' },
        { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' }
      ], { duration: 300, easing: MOTION.out });
      if (a) anims.push(a);
    } else if (cfg.mode === 'modal' && panel) {
      const a = playAnim(panel, [
        { opacity: 0, transform: 'translate3d(0, 16px, 0) scale(.955)' },
        { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' }
      ], { duration: 300, easing: MOTION.spring });
      if (a) anims.push(a);
    } else if (cfg.mode === 'drawer' && panel) {
      const a = playAnim(panel, [
        { transform: 'translate3d(102%, 0, 0)' },
        { transform: 'translate3d(0, 0, 0)' }
      ], { duration: 310, easing: MOTION.out });
      if (a) anims.push(a);
      $$('.drawer-body > *', panel).slice(0, 6).forEach((child, i) => {
        const ca = playAnim(child, [
          { opacity: 0, transform: 'translateY(8px)' }, { opacity: 1, transform: 'translateY(0)' }
        ], { duration: 240, delay: 55 + i * 22, easing: MOTION.out, fill: 'backwards' });
        if (ca) anims.push(ca);
      });
    } else if (cfg.mode === 'preview') {
      const a = playAnim(el, [{ opacity: 0 }, { opacity: 1 }], { duration: 230, easing: MOTION.std });
      if (a) anims.push(a);
      const stageChild = $('#previewStage') && $('#previewStage').firstElementChild;
      if (stageChild) {
        const sa = playAnim(stageChild, [
          { opacity: 0, transform: 'scale(.93)' }, { opacity: 1, transform: 'scale(1)' }
        ], { duration: 340, easing: MOTION.out });
        if (sa) anims.push(sa);
      }
      const top = $('.preview-topbar', el), bot = $('.preview-bottombar', el);
      [ [top, -10], [bot, 10] ].forEach(([node, y], i) => {
        if (!node) return;
        const na = playAnim(node, [{ opacity: 0, transform: `translateY(${y}px)` }, { opacity: 1, transform: 'translateY(0)' }], { duration: 280, delay: 35 + i * 20, easing: MOTION.out, fill: 'backwards' });
        if (na) anims.push(na);
      });
    }
    el._openAnims = anims;
  }
  function closeOverlayById(id) {
    closeSelectMenu();
    const el = document.getElementById(id);
    const cfg = LAYER_CFG[id];
    if (!el || el.classList.contains('hidden') || el.dataset.closing === '1') return;
    const token = (el._layerToken || 0) + 1;
    el._layerToken = token;
    el.dataset.closing = '1';
    if (el._openAnims) { el._openAnims.forEach(a => { try { a.cancel(); } catch (_) {} }); el._openAnims = []; }
    if (el._closeAnims) { el._closeAnims.forEach(a => { try { a.cancel(); } catch (_) {} }); }

    const panel = cfg ? (cfg.panel === null ? el : (cfg.panel.startsWith('#') ? document.querySelector(cfg.panel) : el.querySelector(cfg.panel))) : null;
    const backdrop = cfg && cfg.backdrop ? document.getElementById(cfg.backdrop) : null;
    const anims = [];
    let duration = 180;

    if (backdrop && backdrop !== el) {
      const ba = playAnim(backdrop, [{ opacity: 1 }, { opacity: 0 }], { duration: 200, easing: MOTION.std, fill: 'forwards' });
      if (ba) anims.push(ba);
    }
    if (cfg && cfg.mode === 'drawer' && panel) {
      const pa = playAnim(panel, [
        { transform: 'translate3d(0, 0, 0)' },
        { transform: 'translate3d(103%, 0, 0)' }
      ], { duration: 240, easing: MOTION.exit, fill: 'forwards' });
      if (pa) anims.push(pa);
      duration = 240;
    } else if (cfg && cfg.mode === 'palette' && panel) {
      const pa = playAnim(panel, [
        { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' },
        { opacity: 0, transform: 'translate3d(0, -9px, 0) scale(.98)' }
      ], { duration: 155, easing: MOTION.exit, fill: 'forwards' });
      if (pa) anims.push(pa);
      const oa = playAnim(el, [{ opacity: 1 }, { opacity: 0 }], { duration: 165, easing: MOTION.std, fill: 'forwards' });
      if (oa) anims.push(oa);
      duration = 165;
    } else if (cfg && cfg.mode === 'modal' && panel) {
      const pa = playAnim(panel, [
        { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' },
        { opacity: 0, transform: 'translate3d(0, 9px, 0) scale(.97)' }
      ], { duration: 165, easing: MOTION.exit, fill: 'forwards' });
      if (pa) anims.push(pa);
      const oa = playAnim(el, [{ opacity: 1 }, { opacity: 0 }], { duration: 175, easing: MOTION.std, fill: 'forwards' });
      if (oa) anims.push(oa);
      duration = 175;
    } else {
      const oa = playAnim(el, [{ opacity: 1 }, { opacity: 0 }], { duration: 205, easing: MOTION.std, fill: 'forwards' });
      if (oa) anims.push(oa);
      if (panel && panel !== el) {
        const pa = playAnim(panel, [{ transform: 'scale(1)' }, { transform: 'scale(.97)' }], { duration: 205, easing: MOTION.std, fill: 'forwards' });
        if (pa) anims.push(pa);
      }
      duration = 205;
    }
    el._closeAnims = anims;
    const lastAnim = anims[anims.length - 1] || null;
    onAnimDone(lastAnim, duration, () => {
      if (el._layerToken !== token || el.dataset.closing !== '1') return;
      el.classList.add('hidden');
      el.dataset.closing = '0';
      el.style.opacity = ''; el.style.transform = '';
      if (panel) { panel.style.opacity = ''; panel.style.transform = ''; }
      if (backdrop && backdrop !== el) {
        backdrop.classList.add('hidden');
        backdrop.style.opacity = '';
      }
      el._closeAnims = [];
    });
    if (id === 'previewOverlay') { stopPlayback(); state.previewId = null; }
  }

  function waveBars(seedStr, count) {
    let out = '';
    const seed = seedStr.split('').reduce((a, c) => a + c.charCodeAt(0), 0);
    for (let i = 0; i < count; i++) {
      const h = 18 + ((seed * (i + 7) + i * i * 13) % 80);
      out += `<i style="height:${h}%"></i>`;
    }
    return out;
  }

  function dismissToast(el) {
    if (!el || !el.isConnected || el.dataset.leaving === '1') return;
    el.dataset.leaving = '1';
    const anim = playAnim(el, [
      { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' },
      { opacity: 0, transform: 'translate3d(22px, 6px, 0) scale(.96)' }
    ], { duration: 200, easing: MOTION.exit, fill: 'forwards' });
    onAnimDone(anim, 200, () => { if (el.isConnected) el.remove(); });
  }
  function toast(msg, type = 'ok') {
    const stack = $('#toastStack');
    while (stack.children.length >= 4) stack.removeChild(stack.firstChild);
    const el = document.createElement('div');
    el.className = 'toast' + (type === 'warn' ? ' warn' : '');
    el.innerHTML = ico(type === 'warn' ? 'alert' : 'check-circle') + `<span>${esc(msg)}</span>`;
    stack.appendChild(el);
    playAnim(el, [
      { opacity: 0, transform: 'translate3d(24px, 10px, 0) scale(.95)' },
      { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' }
    ], { duration: 280, easing: MOTION.spring });
    setTimeout(() => dismissToast(el), 3200);
  }

  function formatDuration(sec) {
    if (!sec) return '';
    const m = Math.floor(sec / 60), s = Math.floor(sec % 60);
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  }

  function statusBadges(item) {
    const out = [`<span class="ext-pill">${esc(item.ext)}</span>`];
    if (['RAF', 'DNG', 'CR3', 'CR2', 'NEF', 'ARW'].includes(item.ext)) out.push('<span class="status-pill raw">RAW</span>');
    else if (item.cat === 'video' && item.width >= 3840) out.push('<span class="status-pill">4K</span>');
    else if (item.ext === 'FLAC') out.push('<span class="status-pill live">无损</span>');
    else if (item.cat === 'design' && item.ext === 'PSD') out.push('<span class="status-pill">分层</span>');
    return out.join('');
  }

  function thumbInner(item) {
    if (item.cat === 'font') {
      return `<div class="font-thumb ${item.fontDark ? 'dark-font' : ''}" style="font-family:${esc(item.fontFamily)}">
        <div class="font-alpha">Aa</div><div class="font-sample">${esc(item.sample)}</div>
      </div>`;
    }
    if (item.cat === 'design') {
      return `<div class="design-thumb"><div class="design-artboard a"><div class="psd-curves"></div></div><div class="design-artboard b">映集<br/>REEL</div></div>`;
    }
    if (item.cat === 'other') {
      return `<div class="other-thumb"><div class="big-ext">.${esc(item.ext)}</div><div class="small-line">${esc(item.otherLine.split(' · ')[0])}</div></div>`;
    }
    const imgHtml = item.img ? `<img class="thumb-img" src="${item.img}" alt="${esc(item.name)}" loading="lazy" />` : '';
    if (item.cat === 'audio') {
      return `<div class="audio-thumb-wrap">${imgHtml}<div class="audio-wave-overlay">${waveBars(item.id, 38)}</div></div>`;
    }
    return imgHtml;
  }

  function cardMetaHTML(item) {
    const source = sources.find(s => s.id === item.sourceId);
    return `<span class="left">${item.favorite ? '<span style="color:var(--accent)">♥</span> ' : ''}${esc(item.size)} · ${source ? esc(source.name) : '本地'}</span>
      ${item.rating ? `<span class="rating-mini">${ico('star')} ${item.rating}</span>` : ''}`;
  }
  function cardTagsHTML(item) {
    return `${item.tags.slice(0, 2).map(t => `<span class="card-tag">#${esc(t)}</span>`).join('')}${item.color ? `<span class="color-dot-inline" style="background:${item.color};margin-left:auto"></span>` : ''}`;
  }

  function mediaCardHTML(item) {
    const selected = state.selected.has(item.id);
    const inspecting = state.inspectorId === item.id;
    const isSquare = item.cat === 'audio';
    const dimText = item.duration ? formatDuration(item.duration) : item.width ? `${(item.width / 1000).toFixed(1)}K` : '';
    return `<article class="media-card ${isSquare ? 'media-card-square' : ''} ${selected ? 'selected' : ''} ${inspecting ? 'inspecting' : ''}" data-item-id="${item.id}" tabindex="0" aria-label="${esc(item.name)}">
      <div class="media-thumb">
        ${thumbInner(item)}
        <div class="thumb-top">
          <div class="thumb-badges">${statusBadges(item)}</div>
          <button class="check-box" data-action="toggle-select" data-id="${item.id}" title="选择文件">${ico('check')}</button>
        </div>
        ${item.offline ? `<div class="offline-overlay">${ico('wifi-off')}<span>来源目录离线 · 显示缓存预览</span></div>` : ''}
        ${item.cat === 'video' || item.cat === 'audio' ? `<div class="play-hover">${ico('play')}</div>` : ''}
        <div class="thumb-bottom">
          <span class="duration-pill">${esc(dimText || item.ext)}</span>
          <span class="res-pill">${item.duration ? `${Math.round(item.duration / 60)} 分钟` : item.width ? `${item.width}×${item.height}` : ''}</span>
        </div>
      </div>
      <div class="media-info">
        <div class="media-title" title="${esc(item.fileName)}">${esc(item.name)}</div>
        <div class="media-meta">${cardMetaHTML(item)}</div>
        <div class="card-tags">${cardTagsHTML(item)}</div>
      </div>
    </article>`;
  }

  function mediaListHTML(list) {
    const rows = list.map(item => `<div class="media-row ${state.inspectorId === item.id ? 'inspecting' : ''}" data-item-id="${item.id}">
      <div class="row-name">
        <input type="checkbox" class="row-check" data-row-check="${item.id}" ${state.selected.has(item.id) ? 'checked' : ''} title="选择" style="accent-color:var(--accent)" />
        ${item.img ? `<img class="row-thumb" src="${item.img}" alt=""/>` : `<span class="row-thumb" style="display:grid;place-items:center;font-size:10px;font-weight:700;color:var(--accent)">${item.ext}</span>`}
        <div class="row-title-cell"><strong>${esc(item.fileName)}</strong><span>${esc(item.name)}</span></div>
      </div>
      <span>${CAT[item.cat].label}</span>
      <span class="mono">.${esc(item.ext)}</span>
      <span>${esc(item.size)}</span>
      <span>${esc(item.dateAdded)}</span>
      <span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis" title="${esc(item.path)}">${esc(item.path)}</span>
      <button class="icon-btn" data-open-preview="${item.id}" title="预览">${ico('maximize', 'icon-sm')}</button>
    </div>`).join('');
    return `<div class="media-list">
      <div class="media-list-head"><span>名称</span><span>分类</span><span>格式</span><span>大小</span><span>添加日期</span><span>所在路径</span><span></span></div>
      ${rows}
    </div>`;
  }

  function collectionCardHTML(c) {
    const imgs = c.ids.map(id => items.find(i => i.id === id)).filter(Boolean).map(i => i.img || (i.cat === 'font' ? null : null)).filter(Boolean);
    const pool = imgs.length >= 3 ? imgs : items.filter(i => i.img).slice(0, 3).map(i => i.img);
    return `<button class="collection-card" data-collection-id="${c.id}">
      <div class="collection-collage">
        <img src="${pool[0]}" alt=""/><img src="${pool[1] || pool[0]}" alt=""/><img src="${pool[2] || pool[0]}" alt=""/>
      </div>
      <div class="collection-card-body">
        <div><strong>${esc(c.name)}</strong><span>${esc(c.note)}</span></div>
        <span class="badge ${c.smart ? 'badge-accent' : 'badge-muted'}">${c.smart ? ico('sparkle', 'icon-xs') + ' 智能' : c.ids.length + ' 项'}</span>
      </div>
    </button>`;
  }

  function activeFilterCount() {
    const f = state.filters;
    return (f.format !== 'all' ? 1 : 0) + (f.rating > 0 ? 1 : 0) + (f.favorite ? 1 : 0) + (f.source !== 'all' ? 1 : 0) + (f.color ? 1 : 0) + (f.offlineOnly ? 1 : 0);
  }

  function matchesQuery(item, q) {
    const tokens = q.trim().split(/\s+/).filter(Boolean);
    const typeMap = { image: 'image', 图片: 'image', audio: 'audio', 音频: 'audio', video: 'video', 视频: 'video', font: 'font', 字体: 'font', model: 'model', design: 'design' };
    return tokens.every(tok => {
      const idx = tok.indexOf(':');
      if (idx > 0) {
        const k = tok.slice(0, idx).toLowerCase(), v = tok.slice(idx + 1).toLowerCase();
        if (k === 'type') return item.cat === (typeMap[v] || v);
        if (k === 'ext') return item.ext.toLowerCase() === v.replace(/^\./, '');
        if (k === 'tag') return item.tags.some(t => t.toLowerCase().includes(v));
        if (k === 'fav') return v === 'true' ? item.favorite : !item.favorite;
        if (k === 'rating') {
          const m = v.match(/^(>=|<=|=)?(\d)$/);
          if (m) { const n = Number(m[2]); return m[1] === '>=' ? item.rating >= n : m[1] === '<=' ? item.rating <= n : item.rating === n; }
        }
      }
      const hay = `${item.name} ${item.fileName} ${item.ext} ${item.tags.join(' ')} ${item.path} ${CAT[item.cat].label}`.toLowerCase();
      return hay.includes(tok.toLowerCase());
    });
  }

  function basePoolForView() {
    switch (state.view) {
      case 'category': return items.filter(i => i.cat === state.category);
      case 'recent': return items.slice(0, 24);
      case 'favorites': return items.filter(i => i.favorite);
      case 'offline': return items.filter(i => i.offline);
      case 'source': return items.filter(i => i.sourceId === state.sourceId);
      case 'collectionDetail': {
        const c = collections.find(c => c.id === state.currentCollectionId);
        return c ? c.ids.map(id => items.find(i => i.id === id)).filter(Boolean) : [];
      }
      case 'all':
      default: return items.slice();
    }
  }

  function getFilteredItems() {
    let pool = basePoolForView();
    const f = state.filters;
    pool = pool.filter(item => {
      if (state.search && !matchesQuery(item, state.search)) return false;
      if (f.format !== 'all') {
        if (f.format === 'RAW') {
          if (!['RAF', 'DNG', 'CR3', 'CR2', 'NEF', 'ARW'].includes(item.ext)) return false;
        } else if (item.ext !== f.format) return false;
      }
      if (f.rating > 0 && item.rating < f.rating) return false;
      if (f.favorite && !item.favorite) return false;
      if (f.source !== 'all' && item.sourceId !== f.source) return false;
      if (f.color && item.color !== f.color) return false;
      if (f.offlineOnly && !item.offline) return false;
      return true;
    });
    pool.sort((a, b) => {
      if (state.sort === 'name') return a.fileName.localeCompare(b.fileName, 'zh-CN');
      if (state.sort === 'size') return b.sizeNum - a.sizeNum;
      if (state.sort === 'rating') return b.rating - a.rating;
      if (state.sort === 'duration') return b.duration - a.duration;
      return b.dateAdded.localeCompare(a.dateAdded);
    });
    return pool;
  }

  function toolbarHTML(pool) {
    const f = state.filters;
    const exts = [];
    basePoolForView().forEach(i => { if (!exts.includes(i.ext) && exts.length < 4) exts.push(i.ext); });
    const fc = activeFilterCount();
    return `<div class="library-toolbar">
      <div class="toolbar-left">
        <button class="chip ${f.format === 'all' && !f.favorite ? 'active' : ''}" data-reset-quick>全部</button>
        ${exts.map(e => `<button class="chip ${f.format === e ? 'active' : ''}" data-quick-format="${e}">${e}</button>`).join('')}
        <button class="chip ${f.favorite ? 'active' : ''}" data-toggle-fav-filter>${ico('heart', 'icon-xs')} 收藏</button>
        <button class="chip ${fc > 1 || (fc === 1 && f.format !== 'all') ? '' : ''}" id="openFilterBtn">${ico('filter', 'icon-xs')} 高级筛选${fc ? ` <span class="badge badge-accent" style="height:17px;padding:0 5px">${fc}</span>` : ''}</button>
      </div>
      <div class="toolbar-right">
        <div style="position:relative;display:flex;align-items:center">
          <input class="select-control" id="viewSearchInput" value="${esc(state.search)}" placeholder="在当前区域筛选…" style="width:168px;padding-right:26px" />
          ${state.search ? `<button class="icon-btn" id="clearViewSearch" style="position:absolute;right:2px;width:24px;height:24px">${ico('x','icon-xs')}</button>` : ''}
        </div>
        <select class="select-control" id="sortSelect" title="排序方式">
          <option value="dateAdded" ${state.sort === 'dateAdded' ? 'selected' : ''}>按添加时间</option>
          <option value="name" ${state.sort === 'name' ? 'selected' : ''}>按文件名</option>
          <option value="size" ${state.sort === 'size' ? 'selected' : ''}>按文件大小</option>
          <option value="rating" ${state.sort === 'rating' ? 'selected' : ''}>按评分</option>
          <option value="duration" ${state.sort === 'duration' ? 'selected' : ''}>按时长</option>
        </select>
        <input type="range" min="164" max="280" value="${state.cardMin}" id="gridSizeRange" title="拖动调整缩略图尺寸" style="width:68px;accent-color:var(--accent)" />
        <div class="view-segment">
          <button class="${state.layout === 'grid' ? 'active' : ''}" data-layout="grid" title="网格视图">${ico('grid', 'icon-sm')}</button>
          <button class="${state.layout === 'list' ? 'active' : ''}" data-layout="list" title="列表视图">${ico('list', 'icon-sm')}</button>
        </div>
      </div>
    </div>
    ${renderActiveFiltersBar()}`;
  }

  function renderActiveFiltersBar() {
    const f = state.filters, chips = [];
    if (f.format !== 'all') chips.push(`<span class="filter-tag">格式：${esc(f.format)} <button data-clear-filter="format">×</button></span>`);
    if (f.rating > 0) chips.push(`<span class="filter-tag">评分 ≥ ${f.rating} ★ <button data-clear-filter="rating">×</button></span>`);
    if (f.favorite) chips.push(`<span class="filter-tag">仅收藏 <button data-clear-filter="favorite">×</button></span>`);
    if (f.source !== 'all') {
      const s = sources.find(s => s.id === f.source);
      chips.push(`<span class="filter-tag">来源：${esc(s ? s.name : '')} <button data-clear-filter="source">×</button></span>`);
    }
    if (f.color) chips.push(`<span class="filter-tag">颜色标签：${esc(f.color)} <button data-clear-filter="color">×</button></span>`);
    if (f.offlineOnly) chips.push(`<span class="filter-tag">仅离线 <button data-clear-filter="offlineOnly">×</button></span>`);
    return chips.length ? `<div class="active-filter-bar">${chips.join('')}<button class="text-link" data-reset-all-filters style="margin-left:6px">清除全部</button></div>` : '';
  }

  function selectionBarHTML() {
    if (!state.selected.size) return '';
    return `<div class="selection-bar">
      <span>已选 <strong>${state.selected.size}</strong> 项</span>
      <button class="btn btn-subtle btn-sm" data-selection-action="favorite">${ico('heart','icon-sm')} 收藏</button>
      <button class="btn btn-subtle btn-sm" data-selection-action="tag">${ico('tag','icon-sm')} 加标签</button>
      <button class="btn btn-subtle btn-sm" data-selection-action="collect">${ico('bookmark','icon-sm')} 加入合集</button>
      <button class="btn btn-ghost btn-sm" data-selection-action="clear">取消选择</button>
    </div>`;
  }

  function renderGridOrList() {
    const list = getFilteredItems();
    if (!list.length) {
      return `<div class="empty-state"><div class="empty-icon">${ico('search', 'icon-lg')}</div><h3>没有符合当前条件的媒体</h3><p>试试减少筛选条件、切换关键词，或确认对应目录是否已开启扫描规则。</p><div style="display:flex;gap:8px;justify-content:center"><button class="btn btn-subtle" data-reset-all-filters>清除筛选条件</button><button class="btn btn-primary" id="emptyAddDirBtn">${ico('plus','icon-sm')} 添加目录</button></div></div>`;
    }
    return (state.layout === 'grid' ? `<div class="media-grid" style="--card-min:${state.cardMin}px">${list.map(mediaCardHTML).join('')}</div>` : mediaListHTML(list)) + selectionBarHTML();
  }

  function renderCategoryBanner(catKey) {
    const keys = catKey === 'other' ? ['subtitle', 'archive'] : [catKey];
    if (keys.some(k => scanRules[k])) return '';
    return `<div class="callout" style="margin-bottom:16px">${ico('info')}<div style="flex:1">「${CAT[catKey].label}」当前<strong>未纳入自动目录扫描</strong>。下方展示已索引的示例文件；开启规则后，后续扫描会自动发现并更新此类文件，不会删除已有索引。</div><button class="btn btn-subtle btn-sm" data-enable-cat="${keys[0]}">开启此分类扫描</button></div>`;
  }

  function renderOverview() {
    return `<div class="view-page">
      <div class="welcome-banner">
        <div class="welcome-copy">
          <div class="eyebrow">${ico('logo')} REELSET · 本地多媒体资产库</div>
          <h2>把散落各处的灵感，收进一座映集。</h2>
          <p>自动读取你指定目录里的图片、音频、视频与更多素材，按大类清晰归位。原文件始终留在原位，标签、评分与合集只写入本地索引。</p>
          <div class="welcome-actions">
            <button class="btn btn-primary" data-action="add-dir">${ico('plus','icon-sm')} 添加管理目录</button>
            <button class="btn" data-nav="all">浏览全部媒体 ${ico('chevron-right','icon-sm')}</button>
          </div>
          <div class="safety-strip">${ico('shield','icon-sm')} 非破坏式管理 · 本地离线索引 · 从不自动删除或移动原文件</div>
        </div>
        <div class="welcome-art" aria-hidden="true">
          <div class="fan-card"><img src="${A}iceland-ridge.svg" alt=""/></div>
          <div class="fan-card"><img src="${A}tokyo-neon.svg" alt=""/></div>
          <div class="fan-card"><img src="${A}desert-arch.svg" alt=""/></div>
        </div>
      </div>

      <div class="section-heading"><h3>媒体分类 <span class="muted-inline">按大类自动归位，点选进入专属视图</span></h3><button class="text-link" data-nav="settings" data-settings-tab="types">配置分类规则 ${ico('chevron-right','icon-xs')}</button></div>
      <div class="category-showcase">
        ${Object.keys(CAT).map(key => {
          const c = CAT[key];
          return `<button class="category-card" data-category="${key}">
            <div class="category-card-top">
              <div class="category-icon-box" style="background:${c.soft};color:${c.color}">${ico(c.icon)}</div>
              <span class="category-ext-sample">${esc(c.sample)}</span>
            </div>
            <div class="category-card-title">${c.label}<strong>${c.count.toLocaleString()}</strong></div>
            <div class="category-card-sub">${c.desc}${key === 'image' || key === 'audio' || key === 'video' || key === 'font' ? ' · 默认扫描' : ''}</div>
          </button>`;
        }).join('')}
      </div>

      <div class="section-heading"><h3>最近添加</h3><button class="text-link" data-nav="recent">查看全部 ${ico('chevron-right','icon-xs')}</button></div>
      <div class="media-grid">${items.slice(0, 8).map(mediaCardHTML).join('')}</div>

      <div class="section-heading"><h3>精选合集 <span class="muted-inline">跨目录组织，不复制文件</span></h3><button class="text-link" data-nav="collections">全部合集 ${ico('chevron-right','icon-xs')}</button></div>
      <div class="collection-grid">${collections.slice(0, 3).map(collectionCardHTML).join('')}</div>
    </div>`;
  }

  function renderBrowsingView() {
    let title = '全部媒体', subtitle = '', catIcon = 'grid', catColor = 'var(--accent)';
    if (state.view === 'category') {
      const c = CAT[state.category];
      title = c.label; subtitle = `${c.desc} · ${c.count.toLocaleString()} 个已索引文件 · ${c.sample}`; catIcon = c.icon; catColor = c.color;
    } else if (state.view === 'recent') {
      title = '最近添加'; subtitle = '按加入映集索引的时间排序，文件修改日期保持不变'; catIcon = 'clock';
    } else if (state.view === 'favorites') {
      title = '我的收藏'; subtitle = '你在任何目录或分类中标记为心形的媒体'; catIcon = 'heart';
    } else if (state.view === 'offline') {
      title = '离线文件'; subtitle = '来源磁盘或网络位置当前不可达；缩略图与元数据仍可正常浏览'; catIcon = 'wifi-off';
    } else if (state.view === 'source') {
      const s = sources.find(s => s.id === state.sourceId);
      title = s ? s.name : '来源目录';
      subtitle = s ? `${s.path} · ${s.online ? '在线，实时监控中' : '当前离线，显示缓存索引'}` : '';
      catIcon = 'folder';
    } else if (state.view === 'collectionDetail') {
      const c = collections.find(c => c.id === state.currentCollectionId);
      title = c ? c.name : '合集';
      subtitle = c ? `${c.note}${c.smart ? ' · 智能规则：' + c.ruleText : ' · 跨分类手动收录'}` : '';
      catIcon = 'bookmark';
    } else {
      subtitle = '跨分类浏览所有已纳入目录的媒体；文件名、标签、格式与路径都可直接搜索';
    }

    return `<div class="view-page">
      <div class="page-header">
        <div>
          ${state.view === 'collectionDetail' ? `<button class="text-link" data-nav="collections" style="margin-bottom:8px">${ico('chevron-left','icon-xs')} 返回精选合集</button>` : ''}
          <div class="eyebrow">${state.view === 'category' ? CAT[state.category].label + ' CATEGORY' : 'REELSET LIBRARY'}</div>
          <h1 class="page-title"><span style="color:${catColor}">${ico(catIcon)}</span>${esc(title)}<span class="title-count">${getFilteredItems().length} 个示例可见</span></h1>
          <p class="page-subtitle">${esc(subtitle)}</p>
        </div>
        <div class="page-actions">
          <button class="btn btn-subtle" id="pageOpenFilterBtn">${ico('filter','icon-sm')} 筛选${activeFilterCount() ? ' (' + activeFilterCount() + ')' : ''}</button>
          <button class="btn btn-subtle" data-action="start-scan">${ico('refresh','icon-sm')} 增量扫描</button>
          <button class="btn btn-primary" data-action="add-dir">${ico('plus','icon-sm')} 添加目录</button>
        </div>
      </div>
      ${state.view === 'category' ? renderCategoryBanner(state.category) : ''}
      ${state.view === 'offline' && offlineFileCount() === 0 ? `<div class="callout safe" style="margin-bottom:16px">${ico('check-circle')}<div>所有来源目录当前均在线，没有离线丢失的文件。网络盘或移动硬盘断开后，文件会自动归入此处并保留缩略图。</div></div>` : ''}
      ${toolbarHTML()}
      ${renderGridOrList()}
    </div>`;
  }

  function offlineFileCount() {
    return items.filter(i => i.offline).length;
  }

  function renderCollectionsView() {
    return `<div class="view-page">
      <div class="page-header">
        <div><div class="eyebrow">SMART & MANUAL COLLECTIONS</div><h1 class="page-title">精选合集<span class="title-count">${collections.length}</span></h1><p class="page-subtitle">像相册一样跨目录组织文件，只保存引用关系，不在硬盘里复制或移动素材。</p></div>
        <div class="page-actions"><button class="btn btn-primary" id="newCollectionBtn">${ico('plus','icon-sm')} 新建合集</button></div>
      </div>
      <div class="callout safe" style="margin-bottom:20px">${ico('sparkle')}<div><strong>手动合集 + 智能合集：</strong>手动合集由你挑选素材；智能合集保存筛选规则（如「分类 = 音频 且 标签 = 播客」），后续扫描到新素材会自动收进合集。</div></div>
      <div class="collection-grid">${collections.map(collectionCardHTML).join('')}</div>
    </div>`;
  }

  const DUPE_GROUPS = [
    { id: 'g1', title: '组 01 · 完全重复（SHA-256 一致）', sub: '文件名不同但内容字节完全一致', sim: '100%', items: [
      { id: 'd1a', name: 'ICELAND_DSC_4821.RAF', path: 'D:\\Photos\\Archive\\ICELAND_DSC_4821.RAF', size: '48.20 MB', dim: '8256×5504 · 2026-12-24', img: 'iceland-ridge.svg', tag: '推荐保留（原目录主副本）' },
      { id: 'd1b', name: 'ICELAND_DSC_4821_副本.RAF', path: '\\\\NAS\\MediaBackup\\导出备份\\ICELAND_DSC_4821_副本.RAF', size: '48.20 MB', dim: '8256×5504 · 2026-12-20', img: 'iceland-ridge.svg' }
    ]},
    { id: 'g2', title: '组 02 · 相似构图（感知哈希 pHash 距离 = 4）', sub: '轻微裁剪或调色的同一构图，请人工核对', sim: '96%', items: [
      { id: 'd2a', name: 'TOKYO_NIGHT_0914.jpg', path: 'E:\\Design\\References\\TOKYO_NIGHT_0914.jpg', size: '12.80 MB', dim: '6000×4000 · 完整分辨率', img: 'tokyo-neon.svg', tag: '推荐保留（分辨率更高）' },
      { id: 'd2b', name: 'tokyo_ref_small.jpg', path: 'E:\\Design\\References\\参考收集\\tokyo_ref_small.jpg', size: '2.16 MB', dim: '2400×1600 · 网页保存版', img: 'tokyo-neon.svg' }
    ]},
    { id: 'g3', title: '组 03 · 相似构图（导出压缩版本）', sub: '格式与体积不同，画质可能有损', sim: '94%', items: [
      { id: 'd3a', name: 'DRONE_COAST_1108.dng', path: 'D:\\Photos\\Archive\\RAW\\DRONE_COAST_1108.dng', size: '42.10 MB', dim: 'RAW 原始底片', img: 'coast-aerial.svg', tag: '推荐保留（保留后期空间）' },
      { id: 'd3b', name: 'coast_export_1080.webp', path: 'E:\\Design\\References\\导出\\coast_export_1080.webp', size: '1.42 MB', dim: '1920×1280 · Web 导出', img: 'coast-aerial.svg' }
    ]}
  ];

  function renderDuplicatesView() {
    const remain = DUPE_GROUPS.filter(g => !state.dupeResolved.has(g.id));
    return `<div class="view-page">
      <div class="page-header">
        <div><div class="eyebrow">DEDUPLICATION & HEALTH</div><h1 class="page-title">重复与相似<span class="title-count">${remain.length} 组待处理</span></h1><p class="page-subtitle">先按内容哈希查完全重复，再用感知哈希找相似图片。映集从不替你擅自删除文件。</p></div>
        <button class="btn btn-subtle" id="rerunDupeScanBtn">${ico('refresh','icon-sm')} 重新检测</button>
      </div>
      <div class="smart-rule-card">
        <div><h3>${ico('shield','icon-sm')} 安全清理策略</h3><p>推荐保留原片、最高分辨率与主目录版本。确认后默认只加入「待清理清单」，需二次确认才会移入系统回收站；同时支持导出 CSV 清单手动核对。</p></div>
        <span class="badge badge-success">从不永久删除</span>
      </div>
      ${remain.length ? remain.map(g => `<div class="dupe-group" data-dupe-group="${g.id}">
        <div class="dupe-group-head"><div><strong>${esc(g.title)}</strong><span>${esc(g.sub)}</span></div><div><span class="badge badge-accent">相似度 ${g.sim}</span></div></div>
        <div class="dupe-items">
          ${g.items.map(opt => `<div class="dupe-option ${state.dupeKeep[g.id] === opt.id ? 'keep' : ''}" data-dupe-pick="${g.id}:${opt.id}">
            ${state.dupeKeep[g.id] === opt.id && opt.tag ? `<span class="recommend-tag">推荐</span>` : ''}
            <img src="${A + opt.img}" alt=""/>
            <div class="dupe-option-body"><strong>${esc(opt.name)}</strong><p>${esc(opt.path)}</p><p><span class="mono">${opt.size}</span> · ${esc(opt.dim)}</p></div>
            <div class="radio-dot"></div>
          </div>`).join('')}
        </div>
        <div style="display:flex;justify-content:flex-end;gap:8px;margin-top:12px">
          <button class="btn btn-ghost btn-sm" data-dupe-skip="${g.id}">暂时忽略</button>
          <button class="btn btn-subtle btn-sm" data-dupe-resolve="${g.id}">将未选中的 1 项加入待清理清单</button>
        </div>
      </div>`).join('') : `<div class="empty-state"><div class="empty-icon">${ico('check-circle','icon-lg')}</div><h3>示例重复项已全部处理</h3><p>所有处理记录都会写入可撤销日志。你可以点击下方按钮重置演示数据。</p><button class="btn btn-subtle" id="resetDupesDemoBtn">重置重复检测演示</button></div>`}
    </div>`;
  }

  function renderSettingsView() {
    const tabs = [
      { key: 'directories', label: '媒体目录', icon: 'folder' },
      { key: 'types', label: '文件类型与规则', icon: 'sliders' },
      { key: 'general', label: '通用与外观', icon: 'palette' },
      { key: 'performance', label: '性能与缓存', icon: 'cpu' },
      { key: 'privacy', label: '数据与隐私', icon: 'shield' }
    ];
    let content = '';
    if (state.settingsTab === 'directories') content = renderSettingsDirectories();
    else if (state.settingsTab === 'types') content = renderSettingsTypes();
    else if (state.settingsTab === 'general') content = renderSettingsGeneral();
    else if (state.settingsTab === 'performance') content = renderSettingsPerformance();
    else content = renderSettingsPrivacy();

    return `<div class="view-page">
      <div class="page-header"><div><div class="eyebrow">PREFERENCES</div><h1 class="page-title">设置</h1><p class="page-subtitle">管理扫描目录、文件类型边界、外观与本地数据策略。</p></div></div>
      <div class="settings-layout">
        <nav class="settings-nav">${tabs.map(t => `<button class="${state.settingsTab === t.key ? 'active' : ''}" data-settings-tab-btn="${t.key}">${ico(t.icon,'icon-sm')} ${t.label}</button>`).join('')}</nav>
        <div class="settings-stack">${content}</div>
      </div>
    </div>`;
  }

  function renderSettingsDirectories() {
    return `<div class="setting-card">
      <div class="setting-card-head"><div><h3>已添加的管理目录</h3><p>目录被添加后，映集只会读取符合启用规则的文件并建立本地索引。</p></div><button class="btn btn-primary btn-sm" data-action="add-dir">${ico('plus','icon-xs')} 添加目录</button></div>
      <div class="setting-card-body">
        ${sources.map(s => `<div class="dir-card">
          <div class="dir-card-top">
            <div class="dir-identity">
              <div class="dir-icon ${s.online ? '' : 'offline'}">${ico(s.online ? 'folder' : 'hard-drive')}</div>
              <div><div class="dir-name">${esc(s.name)} <span class="badge ${s.online ? 'badge-success' : 'badge-warn'}">${s.online ? '在线' : '离线 / 未挂载'}</span>${!s.enabled ? '<span class="badge badge-muted">已暂停扫描</span>' : ''}</div><div class="dir-path">${esc(s.path)}</div></div>
            </div>
            <div style="display:flex;gap:4px;align-items:center">
              <label class="switch" title="纳入定时与手动扫描"><input type="checkbox" data-dir-toggle="enabled" data-dir-id="${s.id}" ${s.enabled ? 'checked' : ''}/><span class="switch-slider"></span></label>
            </div>
          </div>
          <div class="dir-meta">
            <span>已索引 <strong>${s.count.toLocaleString()}</strong> 个文件</span><span>上次扫描 <strong>${esc(s.lastScan)}</strong></span>
            <span style="display:inline-flex;align-items:center;gap:6px">监控文件变动 <label class="switch"><input type="checkbox" data-dir-toggle="watch" data-dir-id="${s.id}" ${s.watch ? 'checked' : ''} ${!s.online ? 'disabled' : ''}/><span class="switch-slider"></span></label></span>
            <span style="display:inline-flex;align-items:center;gap:6px">包含子目录 <label class="switch"><input type="checkbox" data-dir-toggle="subdirs" data-dir-id="${s.id}" ${s.subdirs ? 'checked' : ''}/><span class="switch-slider"></span></label></span>
            <span class="spacer"></span>
            ${s.online ? `<button class="btn btn-ghost btn-sm" data-dir-scan="${s.id}">${ico('refresh','icon-xs')} 扫描</button>` : `<button class="btn btn-subtle btn-sm" data-dir-reconnect="${s.id}">模拟重新挂载</button>`}
            <button class="btn btn-ghost btn-sm" data-dir-edit="${s.id}">排除规则</button>
            <button class="btn btn-ghost btn-sm" data-dir-remove="${s.id}" style="color:var(--danger)">移除目录</button>
          </div>
        </div>`).join('')}
      </div>
    </div>
    <div class="callout safe">${ico('shield')}<div><strong>移除目录 ≠ 删除文件：</strong>从设置中移除目录，只会删除映集数据库里的索引记录，绝不会删除或格式化硬盘上的任何原始素材。</div></div>
    <div class="setting-card">
      <div class="setting-card-head"><div><h3>全局忽略与排除规则</h3><p>减少无效扫描，避开系统文件、临时文件与代码依赖目录。</p></div></div>
      <div class="setting-card-body">
        <div class="setting-row"><div class="setting-row-label"><strong>默认排除目录 / 文件名模式</strong><span>支持通配符 * 与 ?，目录名匹配后不进入该分支。</span></div></div>
        <div class="ext-tags" style="margin-top:12px">${exclusions.map((e, i) => `<span class="tag-pill mono">${esc(e)} <button data-remove-exclusion="${i}">${ico('x','icon-xs')}</button></span>`).join('')}</div>
        <div class="input-group-inline" style="margin-top:12px"><input class="text-input" id="newExclusionInput" placeholder="输入排除项，如 cache_* 或 *.part"/><button class="btn btn-subtle" id="addExclusionBtn">添加规则</button></div>
        <div class="setting-row" style="margin-top:8px"><div class="setting-row-label"><strong>跟随符号链接 / 快捷方式指向外部目录</strong><span>默认关闭，防止跨盘循环扫描或重复收录同一文件。</span></div><div class="setting-row-control"><label class="switch"><input type="checkbox" data-generic-switch="symlink"/><span class="switch-slider"></span></label></div></div>
        <div class="setting-row"><div class="setting-row-label"><strong>文件头魔数校验（Magic Bytes）</strong><span>扩展名可疑或伪装时读取文件头确认真实格式；同一文件优先按内容识别。</span></div><div class="setting-row-control"><label class="switch"><input type="checkbox" checked data-generic-switch="magic"/><span class="switch-slider"></span></label></div></div>
      </div>
    </div>`;
  }

  function renderSettingsTypes() {
    return `<div class="setting-card">
      <div class="setting-card-head"><div><h3>按大类管理扫描文件类型</h3><p>开关控制「扫描时是否纳入新文件」，已入库文件仍可正常浏览。图片、音频、视频与字体推荐默认开启。</p></div><button class="btn btn-subtle btn-sm" id="restoreDefaultRulesBtn">恢复推荐默认</button></div>
      <div class="setting-card-body">
        <div class="type-rule-grid">
          ${SCAN_TYPES.map(t => `<div class="type-rule-card">
            <div class="type-rule-top">
              <div class="type-rule-name"><span class="category-icon-box" style="width:30px;height:30px;background:${CAT[t.cat].soft};color:${CAT[t.cat].color}">${ico(CAT[t.cat].icon,'icon-sm')}</span>${t.label}</div>
              <label class="switch"><input type="checkbox" data-scan-rule="${t.key}" ${scanRules[t.key] ? 'checked' : ''}/><span class="switch-slider"></span></label>
            </div>
            <div class="ext-tags">${t.exts.slice(0, 12).map(e => `<span class="ext-code">.${e}</span>`).join('')}${t.exts.length > 12 ? `<span class="ext-code">+${t.exts.length - 12}</span>` : ''}</div>
            <div class="rule-priority"><span>${t.recommended ? '<span class="badge badge-accent" style="height:18px;font-size:10px">推荐默认开启</span>' : '按需开启 · 不影响核心媒体扫描'}</span><span>自动识别</span></div>
          </div>`).join('')}
        </div>
      </div>
    </div>
    <div class="setting-card">
      <div class="setting-card-head"><div><h3>自定义扩展名与格式优先级</h3><p>遇到专业软件或小众格式时，手动映射到对应大类。分类判定优先级：手动扩展名规则 → 文件头魔数 → 标准扩展名表。</p></div></div>
      <div class="setting-card-body">
        <div class="form-grid">
          <div class="field-group"><label>目标大类</label><select id="customExtTarget">${SCAN_TYPES.map(t => `<option value="${t.key}">${t.label}</option>`).join('')}</select></div>
          <div class="field-group"><label>扩展名（不含点号也可）</label><div class="input-group-inline"><input id="customExtInput" placeholder="例如 exr、obj、cue"/><button class="btn btn-subtle" id="addCustomExtBtn">添加</button></div></div>
        </div>
        ${customExts.length ? `<div class="ext-tags" style="margin-top:12px">${customExts.map((c, i) => `<span class="tag-pill mono">.${esc(c.ext)} → ${esc(c.target)} <button data-remove-custom-ext="${i}">${ico('x','icon-xs')}</button></span>`).join('')}</div>` : ''}
        <div class="setting-row" style="margin-top:10px"><div class="setting-row-label"><strong>RAW+JPG / RAW+HEIC 自动成组堆叠</strong><span>同一目录、同名主文件名的 RAW 与 JPG 归为一组，默认展示 JPG 预览并标记内含 RAW。</span></div><div class="setting-row-control"><label class="switch"><input type="checkbox" checked/><span class="switch-slider"></span></label></div></div>
        <div class="setting-row"><div class="setting-row-label"><strong>同名外挂字幕 / 歌词自动关联到音视频</strong><span>如 video.mp4 与 video.zh-CN.ass 同目录时，在视频详情页直接显示可切换字幕轨。</span></div><div class="setting-row-control"><label class="switch"><input type="checkbox" checked/><span class="switch-slider"></span></label></div></div>
      </div>
    </div>`;
  }

  function renderSettingsGeneral() {
    return `<div class="setting-card">
      <div class="setting-card-head"><div><h3>外观主题</h3><p>深色适合长时间看图审片，浅色适合文档与字体校对。所有界面样式实时生效。</p></div></div>
      <div class="setting-card-body">
        <div class="setting-row"><div class="setting-row-label"><strong>界面主题</strong><span>当前：${state.theme === 'dark' ? '深色工作室' : '浅色纸感'}</span></div>
          <div class="setting-row-control">
            <button class="btn ${state.theme === 'dark' ? 'btn-primary' : 'btn-subtle'} btn-sm" data-set-theme="dark">${ico('moon','icon-xs')} 深色工作室</button>
            <button class="btn ${state.theme === 'light' ? 'btn-primary' : 'btn-subtle'} btn-sm" data-set-theme="light">${ico('sun','icon-xs')} 浅色纸感</button>
          </div>
        </div>
        <div class="setting-row"><div class="setting-row-label"><strong>缩略图默认尺寸</strong><span>网格卡片最小宽度，可在任意媒体列表右上角拖动滑块实时调整。</span></div><div class="setting-row-control"><input type="range" min="164" max="280" value="${state.cardMin}" id="settingsCardSize" style="width:130px;accent-color:var(--accent)"/><span class="mono">${state.cardMin}px</span></div></div>
        <div class="setting-row"><div class="setting-row-label"><strong>界面语言</strong><span>中文名称「映集」，英文名称「ReelSet」。</span></div><div class="setting-row-control"><select class="select-input"><option>简体中文</option><option>English</option><option>繁體中文</option></select></div></div>
      </div>
    </div>
    <div class="setting-card">
      <div class="setting-card-head"><div><h3>桌面行为</h3><p>贴合桌面常驻工具的使用习惯。</p></div></div>
      <div class="setting-card-body">
        <div class="setting-row"><div class="setting-row-label"><strong>开机后自动启动映集</strong><span>后台静默启动并恢复目录变动监控。</span></div><label class="switch"><input type="checkbox" checked/><span class="switch-slider"></span></label></div>
        <div class="setting-row"><div class="setting-row-label"><strong>点击关闭按钮时最小化到系统托盘</strong><span>避免中断正在进行的缩略图生成或增量扫描；可从托盘菜单彻底退出。</span></div><label class="switch"><input type="checkbox" checked/><span class="switch-slider"></span></label></div>
        <div class="setting-row"><div class="setting-row-label"><strong>鼠标悬停媒体卡片时自动播放音频 / 视频静音预览</strong><span>关闭可减少 CPU 占用；推荐默认关闭，双击或悬停按钮再播放。</span></div><label class="switch"><input type="checkbox"/><span class="switch-slider"></span></label></div>
      </div>
    </div>
    <div class="setting-card">
      <div class="setting-card-head"><div><h3>键盘快捷键（原型已支持部分快捷键）</h3></div></div>
      <div class="setting-card-body">
        <table class="spec-table"><thead><tr><th>快捷键</th><th>功能</th><th>说明</th></tr></thead><tbody>
          <tr><td><kbd>Ctrl</kbd> + <kbd>K</kbd></td><td>全局搜索 / 命令面板</td><td>支持 type:video、tag:冰岛、ext:raw 等查询语法</td></tr>
          <tr><td><kbd>Esc</kbd></td><td>关闭浮层 / 详情 / 预览</td><td>按层级依次关闭最上层弹窗</td></tr>
          <tr><td><kbd>Space</kbd></td><td>打开当前详情媒体的大图预览</td><td>未在输入框打字时生效</td></tr>
          <tr><td><kbd>←</kbd> / <kbd>→</kbd></td><td>预览上一项 / 下一项</td><td>在全屏预览窗口中切换文件</td></tr>
        </tbody></table>
      </div>
    </div>`;
  }

  function renderSettingsPerformance() {
    return `<div class="setting-card">
      <div class="setting-card-head"><div><h3>本地缓存与磁盘占用</h3><p>缩略图、波形图与视频代理帧统一存放在应用数据目录，不写入素材文件夹。</p></div><button class="btn btn-subtle btn-sm" id="clearCacheBtn">清理闲置缓存</button></div>
      <div class="setting-card-body">
        <div class="cache-bar" id="cacheBar"><span></span><span></span><span></span></div>
        <div class="legend-row"><span><i style="background:#63b3ff"></i> 图片缩略图 4.2 GB</span><span><i style="background:#ab8cff"></i> 视频预览帧 2.6 GB</span><span><i style="background:#f06b4f"></i> 音频波形 1.2 GB</span></div>
        <div class="setting-row"><div class="setting-row-label"><strong>缓存上限</strong><span>超过上限时优先清理最久未访问且源文件离线的预览缓存（SQLite 元数据永不清理）。</span></div><select class="select-input"><option>10 GB（推荐）</option><option>5 GB</option><option>20 GB</option><option>50 GB</option></select></div>
        <div class="setting-row"><div class="setting-row-label"><strong>缓存存放位置</strong><span class="mono">%LOCALAPPDATA%\\ReelSet\\cache</span></div><button class="btn btn-ghost btn-sm" data-toast="桌面版此处将调用系统文件管理器打开缓存目录">在资源管理器中打开</button></div>
      </div>
    </div>
    <div class="setting-card">
      <div class="setting-card-head"><div><h3>扫描与解码性能</h3></div></div>
      <div class="setting-card-body">
        <div class="setting-row"><div class="setting-row-label"><strong>并发扫描与缩略图任务线程</strong><span>机械硬盘建议 2–4，NVMe 固态硬盘可设为 6–8。</span></div><div class="setting-row-control"><input type="range" min="1" max="12" value="4" id="threadRange" style="width:120px;accent-color:var(--accent)"/><span class="mono" id="threadVal">4</span></div></div>
        <div class="setting-row"><div class="setting-row-label"><strong>硬件加速解码（GPU）</strong><span>优先使用系统硬件解码加速 H.264 / H.265 / AV1 缩略图提取，失败自动回退 CPU。</span></div><label class="switch"><input type="checkbox" checked/><span class="switch-slider"></span></label></div>
        <div class="setting-row"><div class="setting-row-label"><strong>电脑空闲时才进行完整哈希与相似度计算</strong><span>首次扫描优先秒级显示文件名与目录，哈希与画质分析后台慢慢补齐。</span></div><label class="switch"><input type="checkbox" checked/><span class="switch-slider"></span></label></div>
      </div>
    </div>`;
  }

  function renderSettingsPrivacy() {
    return `<div class="setting-card">
      <div class="setting-card-head"><div><h3>本地优先与隐私</h3></div></div>
      <div class="setting-card-body">
        <div class="callout safe" style="margin:12px 0">${ico('shield')}<div><strong>100% 本地运行：</strong>目录扫描、标签、评分、缩略图与元数据检索全部在本机完成，不上传文件内容或目录清单。</div></div>
        <div class="setting-row"><div class="setting-row-label"><strong>匿名崩溃日志与使用统计</strong><span>默认关闭；开启后也只发送匿名错误堆栈，不包含文件名与路径。</span></div><label class="switch"><input type="checkbox"/><span class="switch-slider"></span></label></div>
        <div class="setting-row"><div class="setting-row-label"><strong>图像 OCR 文字识别索引</strong><span>可选功能：在本机识别截图与海报中的文字用于搜索（首次需下载本地模型）。</span></div><label class="switch"><input type="checkbox"/><span class="switch-slider"></span></label></div>
      </div>
    </div>
    <div class="setting-card">
      <div class="setting-card-head"><div><h3>索引备份与元数据导出</h3><p>换电脑或重装系统时，可恢复标签、评分、收藏与合集关系。</p></div></div>
      <div class="setting-card-body">
        <div class="setting-row"><div class="setting-row-label"><strong>导出当前媒体元数据（JSON）</strong><span>导出文件名、路径、标签、评分与分类。原型会真实下载一份示例 JSON 文件。</span></div><button class="btn btn-subtle btn-sm" id="exportMetadataBtn">${ico('download','icon-xs')} 导出 JSON</button></div>
        <div class="setting-row"><div class="setting-row-label"><strong>写入 XMP 侧车文件（供 Lightroom 等软件共享）</strong><span>默认关闭。只有明确开启后，才会在图片旁生成 .xmp 文件，不改动原图。</span></div><label class="switch"><input type="checkbox"/><span class="switch-slider"></span></label></div>
        <div class="setting-row"><div class="setting-row-label"><strong>重建全部索引</strong><span>清空数据库索引并重新读取所有启用目录（不触碰硬盘原文件，但会重置标签与评分，需先备份）。</span></div><button class="btn btn-danger btn-sm" id="rebuildIndexBtn">备份并重建索引</button></div>
      </div>
    </div>`;
  }

  /* ---------------- 自绘下拉组件（保留原生 select 值与 change 桥接） ---------------- */
  let openSelectCtx = null;
  let selectMenuEl = null;

  function ensureSelectMenu() {
    if (selectMenuEl) return selectMenuEl;
    selectMenuEl = document.createElement('div');
    selectMenuEl.id = 'rsSelectMenu';
    selectMenuEl.className = 'rs-select-menu hidden';
    selectMenuEl.setAttribute('role', 'listbox');
    document.body.appendChild(selectMenuEl);
    selectMenuEl.addEventListener('input', e => {
      if (e.target.classList.contains('rs-select-search-input') && openSelectCtx) {
        renderSelectOptionList(e.target.value);
      }
    });
    return selectMenuEl;
  }

  function syncSelectTrigger(ctx) {
    const prevLabelEl = ctx.trigger.querySelector('.rs-select-label');
    const prevLabel = prevLabelEl ? prevLabelEl.textContent : null;
    const opt = ctx.sel.options[ctx.sel.selectedIndex] || ctx.sel.options[0];
    const label = opt ? opt.textContent.trim() : '请选择';
    const lead = ctx.sel.id === 'sortSelect' ? `<span class="rs-select-leading">${ico('sort', 'icon-sm')}</span>` : '';
    ctx.trigger.innerHTML = `${lead}<span class="rs-select-label">${esc(label)}</span><span class="rs-select-chevron">${ico('chevron-down')}</span>`;
    ctx.trigger.title = label;
    if (prevLabel !== null && prevLabel !== label) {
      playAnim(ctx.trigger.querySelector('.rs-select-label'), [
        { opacity: .35, transform: 'translateY(-3px)' }, { opacity: 1, transform: 'translateY(0)' }
      ], { duration: 180, easing: MOTION.out });
    }
  }

  function enhanceSelects(root = document) {
    $$('select', root).forEach(sel => {
      if (sel.dataset.rsEnhanced) return;
      sel.dataset.rsEnhanced = '1';
      sel.classList.add('rs-native-select');
      sel.tabIndex = -1;
      sel.setAttribute('aria-hidden', 'true');
      const wrap = document.createElement('div');
      let cls = 'rs-select';
      if (sel.id === 'sortSelect') cls += ' rs-select-inline rs-select-sort';
      else if (sel.classList.contains('select-input')) cls += ' rs-select-inline';
      wrap.className = cls;
      sel.parentNode.insertBefore(wrap, sel);
      wrap.appendChild(sel);
      const trigger = document.createElement('button');
      trigger.type = 'button';
      trigger.className = 'rs-select-trigger';
      trigger.setAttribute('aria-haspopup', 'listbox');
      trigger.setAttribute('aria-expanded', 'false');
      wrap.appendChild(trigger);
      const ctx = { sel, wrap, trigger, kbIndex: sel.selectedIndex, visibleIndices: [] };
      wrap._rsCtx = ctx;
      syncSelectTrigger(ctx);

      trigger.addEventListener('click', e => {
        e.preventDefault();
        e.stopPropagation();
        if (openSelectCtx === ctx) closeSelectMenu();
        else openSelectMenu(ctx);
      });
      trigger.addEventListener('keydown', e => handleSelectTriggerKey(e, ctx));
      sel.addEventListener('change', () => syncSelectTrigger(ctx));
    });
  }

  function renderSelectOptionList(filterText = '') {
    if (!openSelectCtx) return;
    const ctx = openSelectCtx;
    const menu = ensureSelectMenu();
    let listEl = menu.querySelector('.rs-select-options');
    if (!listEl) {
      menu.innerHTML = '';
      if (ctx.sel.options.length >= 12) {
        const searchWrap = document.createElement('div');
        searchWrap.className = 'rs-select-search';
        searchWrap.innerHTML = `${ico('search')}<input type="text" class="rs-select-search-input" placeholder="输入关键词快速筛选…" autocomplete="off"/>`;
        const searchInput = searchWrap.querySelector('input');
        searchInput.addEventListener('keydown', e => handleSelectMenuSearchKey(e, ctx));
        menu.appendChild(searchWrap);
      }
      listEl = document.createElement('div');
      listEl.className = 'rs-select-options';
      menu.appendChild(listEl);
    }
    const q = filterText.trim().toLowerCase();
    ctx.visibleIndices = [];
    let html = '';
    Array.from(ctx.sel.options).forEach((opt, idx) => {
      const txt = opt.textContent.trim();
      if (q && !txt.toLowerCase().includes(q)) return;
      ctx.visibleIndices.push(idx);
      const selected = idx === ctx.sel.selectedIndex;
      html += `<div class="rs-select-opt ${selected ? 'selected' : ''} ${opt.disabled ? 'disabled' : ''}" role="option" aria-selected="${selected}" data-rs-index="${idx}"><span class="rs-opt-text">${esc(txt)}</span>${ico('check', 'rs-opt-check')}</div>`;
    });
    listEl.innerHTML = html || `<div class="rs-select-empty">没有匹配的选项</div>`;
    if (!ctx.visibleIndices.includes(ctx.kbIndex) && ctx.visibleIndices.length) {
      ctx.kbIndex = ctx.visibleIndices[0];
    }
    updateSelectKeyboardHighlight();
  }

  function updateSelectKeyboardHighlight() {
    if (!openSelectCtx || !selectMenuEl) return;
    $$('.rs-select-opt', selectMenuEl).forEach(el => {
      const on = Number(el.dataset.rsIndex) === openSelectCtx.kbIndex;
      el.classList.toggle('hovered', on);
      if (on) el.scrollIntoView({ block: 'nearest' });
    });
  }

  function moveSelectKeyboard(delta) {
    if (!openSelectCtx || !openSelectCtx.visibleIndices.length) return;
    const list = openSelectCtx.visibleIndices;
    const cur = list.indexOf(openSelectCtx.kbIndex);
    openSelectCtx.kbIndex = list[(cur + delta + list.length) % list.length];
    updateSelectKeyboardHighlight();
  }

  function openSelectMenu(ctx) {
    if (!ctx || !ctx.wrap.isConnected) return;
    closeSelectMenu();
    openSelectCtx = ctx;
    ctx.kbIndex = ctx.sel.selectedIndex >= 0 ? ctx.sel.selectedIndex : 0;
    ctx.wrap.classList.add('open');
    ctx.trigger.setAttribute('aria-expanded', 'true');
    renderSelectOptionList('');
    const menu = ensureSelectMenu();
    menu._menuToken = (menu._menuToken || 0) + 1;
    if (menu._closeAnim) { try { menu._closeAnim.cancel(); } catch (_) {} menu._closeAnim = null; }
    menu.classList.remove('hidden');
    menu.style.visibility = 'hidden';
    menu.style.opacity = '';
    menu.style.transform = '';
    const rect = ctx.trigger.getBoundingClientRect();
    const width = Math.min(Math.max(rect.width, 176), window.innerWidth - 24);
    menu.style.width = width + 'px';
    menu.style.minWidth = '0';
    const mh = menu.offsetHeight;
    let top = rect.bottom + 6;
    let dropUp = false;
    if (top + mh > window.innerHeight - 12 && rect.top - mh - 6 >= 8) {
      top = rect.top - mh - 6;
      dropUp = true;
    } else {
      top = Math.min(top, Math.max(8, window.innerHeight - mh - 12));
    }
    menu.classList.toggle('drop-up', dropUp);
    let left = Math.min(rect.left, window.innerWidth - width - 12);
    left = Math.max(12, left);
    menu.style.left = left + 'px';
    menu.style.top = top + 'px';
    menu.style.visibility = 'visible';
    playAnim(menu, [
      { opacity: 0, transform: `translate3d(0, ${dropUp ? 6 : -6}px, 0) scale(.98)` },
      { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' }
    ], { duration: 190, easing: MOTION.out });
    updateSelectKeyboardHighlight();
  }

  function closeSelectMenu() {
    if (openSelectCtx) {
      openSelectCtx.wrap.classList.remove('open');
      openSelectCtx.trigger.setAttribute('aria-expanded', 'false');
      openSelectCtx = null;
    }
    if (selectMenuEl && !selectMenuEl.classList.contains('hidden')) {
      const menu = selectMenuEl;
      const token = (menu._menuToken || 0) + 1;
      menu._menuToken = token;
      if (menu._closeAnim) { try { menu._closeAnim.cancel(); } catch (_) {} }
      const up = menu.classList.contains('drop-up');
      menu._closeAnim = playAnim(menu, [
        { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' },
        { opacity: 0, transform: `translate3d(0, ${up ? 4 : -4}px, 0) scale(.985)` }
      ], { duration: 120, easing: MOTION.exit, fill: 'forwards' });
      onAnimDone(menu._closeAnim, 120, () => {
        if (menu._menuToken !== token || openSelectCtx) return;
        menu.classList.add('hidden');
        menu.style.opacity = '';
        menu.style.transform = '';
        menu.innerHTML = '';
      });
    }
  }

  function chooseSelectOption(ctx, idx) {
    if (!ctx || !ctx.sel.options[idx] || ctx.sel.options[idx].disabled) return;
    ctx.sel.selectedIndex = idx;
    ctx.sel.value = ctx.sel.options[idx].value;
    syncSelectTrigger(ctx);
    closeSelectMenu();
    if (ctx.trigger.isConnected) ctx.trigger.focus({ preventScroll: true });
    ctx.sel.dispatchEvent(new Event('change', { bubbles: true }));
  }

  function handleSelectTriggerKey(e, ctx) {
    const isOpen = openSelectCtx === ctx;
    if (['ArrowDown', 'ArrowUp'].includes(e.key)) {
      e.preventDefault();
      if (!isOpen) openSelectMenu(ctx); else moveSelectKeyboard(e.key === 'ArrowDown' ? 1 : -1);
    } else if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      if (!isOpen) openSelectMenu(ctx);
      else chooseSelectOption(ctx, ctx.kbIndex);
    } else if (e.key === 'Escape' && isOpen) {
      e.preventDefault();
      e.stopPropagation();
      closeSelectMenu();
    } else if (e.key === 'Tab' && isOpen) {
      closeSelectMenu();
    }
  }

  function handleSelectMenuSearchKey(e, ctx) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault(); e.stopPropagation();
      moveSelectKeyboard(e.key === 'ArrowDown' ? 1 : -1);
    } else if (e.key === 'Enter') {
      e.preventDefault(); e.stopPropagation();
      chooseSelectOption(ctx, ctx.kbIndex);
    } else if (e.key === 'Escape') {
      e.preventDefault(); e.stopPropagation();
      closeSelectMenu();
      ctx.trigger.focus({ preventScroll: true });
    }
  }

  document.addEventListener('click', e => {
    if (!openSelectCtx) return;
    const menu = ensureSelectMenu();
    const optEl = e.target.closest('[data-rs-index]');
    if (optEl && menu.contains(optEl)) {
      e.preventDefault();
      e.stopPropagation();
      chooseSelectOption(openSelectCtx, Number(optEl.dataset.rsIndex));
      return;
    }
    if (e.target.closest('.rs-select-search')) return;
    if (menu.contains(e.target)) return;
    if (openSelectCtx.trigger.contains(e.target)) return;
    closeSelectMenu();
  }, true);

  window.addEventListener('scroll', e => {
    if (!openSelectCtx || !selectMenuEl) return;
    if (e.target !== selectMenuEl && !selectMenuEl.contains(e.target)) closeSelectMenu();
  }, true);
  window.addEventListener('resize', () => closeSelectMenu());

  function renderMain(preserveScroll = true, motion = null) {
    closeSelectMenu();
    const main = $('#mainContent');
    const opts = typeof motion === 'string' ? { kind: motion } : (motion || {});
    const scroll = preserveScroll ? main.scrollTop : 0;
    const nextRoute = currentRouteKey(), nextFilterSig = currentFilterSignature();

    let kind = opts.kind;
    let direction = opts.direction || 1;
    if (!kind) {
      if (!prevRenderState) kind = 'initial';
      else if (prevRenderState.routeKey !== nextRoute) kind = 'route';
      else if (state.view === 'settings' && prevRenderState.settingsTab !== state.settingsTab) kind = 'tab';
      else if (prevRenderState.layout !== state.layout) kind = 'layout';
      else if (prevRenderState.filterSig !== nextFilterSig) kind = 'filter';
      else kind = 'none';
    }
    if (!opts.direction && kind === 'route') {
      direction = state.view === 'collections' && prevRenderState && prevRenderState.routeKey.startsWith('collectionDetail|') ? -1 : 1;
    }

    // 跨页切换时，用旧页面克隆快照做平滑退场，避免旧页面瞬间消失
    const mainRect = main.getBoundingClientRect();
    const oldPage = main.querySelector('.view-page');
    if (routeGhostEl) {
      routeGhostEl._removeNow && routeGhostEl._removeNow();
    }
    if (kind === 'route' && oldPage && mainRect.width > 40 && !motionReduced()) {
      const cssVars = `--card-min:${getComputedStyle(main).getPropertyValue('--card-min') || state.cardMin + 'px'};`;
      const ghost = makeFixedGhost(oldPage, mainRect, 'route-ghost', cssVars);
      if (scroll > 0 && ghost.firstElementChild) ghost.firstElementChild.style.transform = `translate3d(0, ${-scroll}px, 0)`;
      routeGhostEl = ghost;
      let removed = false;
      const removeGhost = () => {
        if (removed) return;
        removed = true;
        if (ghost.isConnected) ghost.remove();
        if (routeGhostEl === ghost) routeGhostEl = null;
      };
      ghost._removeNow = () => {
        if (ghost._exitAnim) { try { ghost._exitAnim.cancel(); } catch (_) {} }
        removeGhost();
      };
      // 旧页面保留在底层轻微退远，由上层带底色的新页面做交叉淡化覆盖，避免亮度塌陷与重影
      const ga = playAnim(ghost, [
        { transform: 'scale(1)', opacity: 1 },
        { transform: 'scale(.985)', opacity: 1 }
      ], { duration: 250, easing: MOTION.out, fill: 'forwards' });
      ghost._exitAnim = ga;
      setTimeout(removeGhost, 265);
    }

    let html;
    if (state.view === 'overview') html = renderOverview();
    else if (state.view === 'collections') html = renderCollectionsView();
    else if (state.view === 'duplicates') html = renderDuplicatesView();
    else if (state.view === 'settings') html = renderSettingsView();
    else html = renderBrowsingView();
    main.innerHTML = html;
    enhanceSelects(main);
    main.style.setProperty('--card-min', state.cardMin + 'px');
    main.scrollTop = (kind === 'route' || kind === 'tab' || kind === 'initial') ? 0 : scroll;
    updateNavActive();
    renderSourceNav();
    $('#offlineCountNav').textContent = String(offlineFileCount());
    $('#favCountNav').textContent = String(items.filter(i => i.favorite).length);

    prevRenderState = { routeKey: nextRoute, settingsTab: state.settingsTab, layout: state.layout, filterSig: nextFilterSig };
    if (kind === 'route' && !motionReduced()) {
      const newPage = main.querySelector('.view-page');
      if (newPage) {
        newPage.style.position = 'relative';
        newPage.style.zIndex = '13';
        newPage.style.background = 'var(--bg)';
        playAnim(newPage, [{ opacity: 0 }, { opacity: 1 }], { duration: 230, easing: MOTION.std });
        setTimeout(() => {
          if (!newPage.isConnected) return;
          newPage.style.position = ''; newPage.style.zIndex = ''; newPage.style.background = '';
        }, 520);
      }
    }
    animateMainEntrance(kind, direction);
    syncNavGlider(kind !== 'none');
  }

  function renderSourceNav() {
    $('#sourceNav').innerHTML = sources.map(s => `<button class="nav-item ${state.view === 'source' && state.sourceId === s.id ? 'active' : ''} ${s.online ? '' : 'source-offline'}" data-source-nav="${s.id}" title="${esc(s.path)}">
      ${ico('folder')}<span>${esc(s.name)}</span>${s.online ? '' : '<i class="offline-dot" title="目录离线"></i>'}
    </button>`).join('');
  }

  function updateNavActive() {
    $$('.nav-item[data-nav], .nav-item[data-category]').forEach(btn => {
      const nav = btn.dataset.nav, cat = btn.dataset.category;
      let active = false;
      if (nav) {
        if (nav === 'settings') active = state.view === 'settings';
        else active = state.view === nav;
      }
      if (cat) active = state.view === 'category' && state.category === cat;
      btn.classList.toggle('active', active);
    });
    $$('.settings-nav [data-settings-tab-btn]').forEach(btn => btn.classList.toggle('active', btn.dataset.settingsTabBtn === state.settingsTab));
  }

  function navigate(opts = {}, motionOpts = {}) {
    if (opts.settingsTab) state.settingsTab = opts.settingsTab;
    if (opts.nav) {
      state.view = opts.nav;
      state.search = '';
      state.filters = { format: 'all', rating: 0, favorite: false, source: 'all', color: '', offlineOnly: false };
    }
    if (opts.category) {
      state.view = 'category';
      state.category = opts.category;
      state.search = '';
      state.filters = { format: 'all', rating: 0, favorite: false, source: 'all', color: '', offlineOnly: false };
    }
    state.selected.clear();
    renderMain(false, motionOpts);
  }

  /* ---------------- 详情检查器 ---------------- */
  function openInspector(id) {
    const item = items.find(i => i.id === id);
    if (!item) return;
    const box = $('#inspector');
    const prevId = state.inspectorId;
    const wasOpen = !box.classList.contains('hidden') && !!prevId;
    const firstCards = wasOpen ? null : captureCardRects();
    let dir = 1;
    if (prevId && prevId !== id) {
      dir = items.findIndex(i => i.id === id) >= items.findIndex(i => i.id === prevId) ? 1 : -1;
    }
    state.inspectorId = id;
    renderInspector(false);
    $$('.media-card').forEach(c => c.classList.toggle('inspecting', c.dataset.itemId === id));
    $$('.media-row').forEach(r => r.classList.toggle('inspecting', r.dataset.itemId === id));

    if (inspectorGhostEl) {
      if (inspectorGhostEl._cleanup) inspectorGhostEl._cleanup();
    }
    if (!wasOpen) {
      // 面板直接占位保证主区宽度立即正确，视觉滑动与网格 FLIP 同步进行
      playAnim(box, [
        { opacity: 0, transform: 'translate3d(44px, 0, 0)' },
        { opacity: 1, transform: 'translate3d(0, 0, 0)' }
      ], { duration: 320, easing: MOTION.out });
      playCardFLIP(firstCards, 340);
    } else if (prevId !== id) {
      playAnim($('.inspector-preview', box), [
        { opacity: 0, transform: `translate3d(${dir * 18}px, 0, 0) scale(.99)` },
        { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' }
      ], { duration: 270, easing: MOTION.out });
      playAnim($('.inspector-body', box), [
        { opacity: 0, transform: `translate3d(${dir * 14}px, 0, 0)` },
        { opacity: 1, transform: 'translate3d(0, 0, 0)' }
      ], { duration: 270, easing: MOTION.out });
    } else {
      popScale($('.inspector-preview', box), 1.012, 200);
    }
  }

  function closeInspector() {
    const box = $('#inspector');
    if (box.classList.contains('hidden')) { state.inspectorId = null; return; }
    const firstCards = captureCardRects();
    const rect = box.getBoundingClientRect();

    if (inspectorGhostEl && inspectorGhostEl._cleanup) inspectorGhostEl._cleanup();
    if (!motionReduced() && rect.width > 20) {
      const ghost = makeFixedGhost(box, rect, 'inspector-ghost');
      inspectorGhostEl = ghost;
      let cleaned = false;
      const cleanup = () => {
        if (cleaned) return;
        cleaned = true;
        if (ghost.isConnected) ghost.remove();
        if (inspectorGhostEl === ghost) inspectorGhostEl = null;
      };
      ghost._cleanup = cleanup;
      const ga = playAnim(ghost, [
        { opacity: 1, transform: 'translate3d(0, 0, 0)' },
        { opacity: 0, transform: `translate3d(${(rect.width + 20).toFixed(0)}px, 0, 0)` }
      ], { duration: 245, easing: MOTION.exit, fill: 'forwards' });
      onAnimDone(ga, 245, cleanup);
    }

    state.inspectorId = null;
    box.classList.add('hidden');
    $$('.media-card.inspecting, .media-row.inspecting').forEach(c => c.classList.remove('inspecting'));
    playCardFLIP(firstCards, 330);
  }

  function renderInspector(keepScroll = false) {
    const item = items.find(i => i.id === state.inspectorId);
    const box = $('#inspector');
    if (!item) { box.classList.add('hidden'); return; }
    const prevScroll = box.scrollTop;
    const prevTagInput = $('#inspectorTagInput');
    const keepTagValue = keepScroll && prevTagInput ? prevTagInput.value : '';
    const keepTagFocus = keepScroll && prevTagInput && document.activeElement === prevTagInput;
    box.classList.remove('hidden');
    const c = CAT[item.cat];
    const dimOrDur = item.duration ? `${formatDuration(item.duration)}（${item.duration} 秒）` : `${item.width} × ${item.height} px`;
    const preview = item.cat === 'audio'
      ? `<div class="waveform-box"><div class="big-wave">${waveBars(item.id, 44)}</div><div class="player-controls-mini"><button data-preview-item="${item.id}">${ico('play','icon-sm')}</button><span>00:00 / ${formatDuration(item.duration)}</span><span class="spacer"></span><span>44.1kHz</span></div></div>`
      : item.img
        ? `<img src="${item.img}" alt="${esc(item.name)}"/>`
        : `<div style="width:100%;height:100%;transform:scale(.88)">${thumbInner(item)}</div>`;

    const extraMeta = item.codec ? `<div class="meta-row"><dt>编码 / 规格</dt><dd>${esc(item.codec)}</dd></div>` : '';
    box.innerHTML = `<div class="inspector-header"><strong>${ico(c.icon,'icon-xs')} ${c.label}详情</strong><button class="icon-btn" id="closeInspectorBtn" title="关闭详情">${ico('x','icon-sm')}</button></div>
      <div class="inspector-preview" data-preview-item="${item.id}" title="点击全屏预览">
        ${preview}
        <span class="preview-zoom-hint">${ico('maximize','icon-xs')} 全屏预览</span>
      </div>
      <div class="inspector-body">
        <h3 class="inspector-filename">${esc(item.fileName)}</h3>
        <div class="inspector-subpath">${esc(item.path)}</div>
        <div class="inspector-quick-actions">
          <button class="btn btn-primary btn-sm" data-preview-item="${item.id}">${ico(item.cat === 'audio' || item.cat === 'video' ? 'play' : 'maximize','icon-sm')} ${item.cat === 'audio' || item.cat === 'video' ? '立即播放' : '全屏预览'}</button>
          <button class="btn btn-subtle btn-sm" data-inspector-fav="${item.id}">${ico('heart','icon-sm')} ${item.favorite ? '已收藏' : '加入收藏'}</button>
        </div>
        <div class="rating-row"><span style="color:var(--text-2);font-size:12px">个人评分</span><div class="star-rating">${[1,2,3,4,5].map(n => `<button class="${item.rating >= n ? 'lit' : ''}" data-rate="${n}" data-rate-id="${item.id}" title="${n} 星">${ico('star','icon-sm')}</button>`).join('')}</div></div>
        <div class="inspector-section">
          <div class="inspector-section-title"><span>标签</span><span style="font-weight:400">回车快速添加</span></div>
          <div class="tag-wrap">${item.tags.map(t => `<span class="tag-pill">#${esc(t)} <button data-remove-tag="${item.id}:${esc(t)}">${ico('x','icon-xs')}</button></span>`).join('') || '<span class="muted-text" style="margin:0">暂无标签</span>'}</div>
          <div class="tag-input-row"><input class="text-input" id="inspectorTagInput" placeholder="添加标签…"/><button class="btn btn-subtle btn-sm" data-add-tag="${item.id}">添加</button></div>
        </div>
        <div class="inspector-section">
          <div class="inspector-section-title"><span>颜色标记</span></div>
          <div class="color-label-row">
            ${[['red','#ef6461'],['orange','#f0a34a'],['green','#48c78e'],['blue','#63a9ff'],['purple','#ab8cff']].map(([k,v]) => `<button class="color-label-btn ${item.color === k ? 'active' : ''}" style="background:${v}" data-color="${k}" data-color-id="${item.id}" title="${k}"></button>`).join('')}
            <button class="text-link" data-color="" data-color-id="${item.id}" style="margin-left:4px;font-size:11px">清除</button>
          </div>
        </div>
        <div class="inspector-section">
          <div class="inspector-section-title"><span>文件元数据</span><span class="badge ${item.offline ? 'badge-warn' : 'badge-success'}" style="font-size:10px">${item.offline ? '来源离线' : '源文件在线'}</span></div>
          <dl class="meta-table">
            <div class="meta-row"><dt>格式类型</dt><dd>.${item.ext} · ${c.label}</dd></div>
            <div class="meta-row"><dt>文件大小</dt><dd>${esc(item.size)}</dd></div>
            <div class="meta-row"><dt>${item.duration ? '媒体时长' : '尺寸规格'}</dt><dd>${esc(dimOrDur)}</dd></div>
            ${item.extra ? `<div class="meta-row"><dt>拍摄 / 附加</dt><dd>${esc(item.extra)}</dd></div>` : ''}
            ${extraMeta}
            <div class="meta-row"><dt>修改时间</dt><dd class="mono">${esc(item.modified)}</dd></div>
            <div class="meta-row"><dt>收录时间</dt><dd class="mono">${esc(item.dateAdded)}</dd></div>
            <div class="meta-row"><dt>内容哈希</dt><dd class="mono">sha256:8f3c…${item.id.toUpperCase()}</dd></div>
          </dl>
        </div>
        <div style="display:flex;flex-direction:column;gap:6px;margin-top:18px">
          <button class="btn btn-subtle btn-sm" data-toast="桌面版将调用资源管理器并选中该文件：${esc(item.path)}">${ico('folder','icon-sm')} 在资源管理器中定位</button>
          <button class="btn btn-ghost btn-sm" data-toast="已通过系统默认应用打开（原型模拟）：${esc(item.fileName)}">${ico('external','icon-sm')} 用默认应用打开</button>
        </div>
        <div class="safety-strip" style="color:var(--muted);margin-top:14px">${ico('shield','icon-xs')} 标签与评分仅存于本地索引，未修改原文件</div>
      </div>`;
    box.scrollTop = keepScroll ? prevScroll : 0;
    if (keepScroll && keepTagValue) {
      const inp = $('#inspectorTagInput');
      if (inp) { inp.value = keepTagValue; if (keepTagFocus) inp.focus(); }
    }
  }

  function refreshAfterItemEdit(id) {
    renderInspector(true);
    $('#favCountNav').textContent = String(items.filter(i => i.favorite).length);
    const item = items.find(i => i.id === id);
    const domIds = $$(state.layout === 'grid' ? '.media-card[data-item-id]' : '.media-row[data-item-id]').map(el => el.dataset.itemId);
    const nextIds = getFilteredItems().map(i => i.id);
    const sameMembership = domIds.length === nextIds.length && domIds.every((v, idx) => v === nextIds[idx]);
    if (sameMembership && item) {
      // 列表成员未变化：只原位刷新卡片标签/评分/收藏，不整页重绘
      $$(`.media-card[data-item-id="${id}"]`).forEach(card => {
        const meta = $('.media-meta', card), tags = $('.card-tags', card);
        if (meta) { meta.innerHTML = cardMetaHTML(item); playAnim(meta, [{ opacity: .35, transform: 'translateY(3px)' }, { opacity: 1, transform: 'translateY(0)' }], { duration: 210 }); }
        if (tags) { tags.innerHTML = cardTagsHTML(item); popScale(tags, 1.05, 210); }
        popScale(card, 1.015, 220);
      });
      const box = $('#inspector');
      playAnim($('.inspector-preview', box), [{ opacity: .72 }, { opacity: 1 }], { duration: 210 });
      playAnim($('.inspector-body', box), [{ opacity: .72, transform: 'translateY(4px)' }, { opacity: 1, transform: 'translateY(0)' }], { duration: 210 });
    } else {
      renderMain(true, 'filter');
    }
  }

  /* ---------------- 全屏预览 ---------------- */
  function currentPreviewList() {
    return state.previewContext.length ? state.previewContext : items;
  }

  function openPreview(id, direction = 0) {
    const item = items.find(i => i.id === id);
    if (!item) return;
    const overlay = $('#previewOverlay');
    const wasOpen = isLayerOpen('previewOverlay');
    const oldStage = wasOpen && $('#previewStage').firstElementChild ? $('#previewStage').firstElementChild.cloneNode(true) : null;
    const filtered = getFilteredItems();
    state.previewContext = filtered.some(i => i.id === id) ? filtered.map(i => i.id) : items.map(i => i.id);
    state.previewId = id;
    state.previewZoom = false;
    stopPlayback();
    renderPreview();
    if (wasOpen) {
      if (direction && oldStage) {
        const stageEl = $('#previewStage');
        const ghostWrap = document.createElement('div');
        ghostWrap.className = 'preview-stage-ghost';
        ghostWrap.appendChild(oldStage);
        stageEl.appendChild(ghostWrap);
        const ga = playAnim(ghostWrap, [
          { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' },
          { opacity: 0, transform: `translate3d(${(-direction * 64).toFixed(0)}px, 0, 0) scale(.975)` }
        ], { duration: 210, easing: MOTION.exit, fill: 'forwards' });
        onAnimDone(ga, 210, () => { if (ghostWrap.isConnected) ghostWrap.remove(); });

        const cur = stageEl.firstElementChild;
        playAnim(cur, [
          { opacity: 0, transform: `translate3d(${(direction * 56).toFixed(0)}px, 0, 0) scale(.98)` },
          { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' }
        ], { duration: 300, easing: MOTION.out });
      }
      playAnim($('#previewTitle'), [{ opacity: .35, transform: 'translateY(3px)' }, { opacity: 1, transform: 'translateY(0)' }], { duration: 210 });
    } else {
      showLayerById('previewOverlay');
    }
  }

  function stopPlayback() {
    state.playing = false;
    if (playTimer) { clearInterval(playTimer); playTimer = null; }
  }

  function togglePlay() {
    state.playing = !state.playing;
    if (state.playing) {
      playTimer = setInterval(() => {
        state.playProgress = (state.playProgress + 1.2) % 100;
        const bar = $('#previewPlayProgress');
        if (bar) bar.value = state.playProgress;
        const timeEl = $('#previewTimeLabel');
        const item = items.find(i => i.id === state.previewId);
        if (timeEl && item) timeEl.textContent = `${formatDuration(Math.floor((item.duration || 180) * state.playProgress / 100))} / ${formatDuration(item.duration || 180)}`;
      }, 250);
    } else stopPlayback();
    updatePlayButtons();
  }

  function updatePlayButtons() {
    $$('[data-toggle-preview-play]').forEach(b => {
      const text = b.hasAttribute('data-text-btn') ? `<span>${state.playing ? '暂停' : '播放试听'}</span>` : '';
      b.innerHTML = ico(state.playing ? 'pause' : 'play') + text;
      popScale(b, 1.1, 200);
    });
  }

  function renderPreview() {
    const item = items.find(i => i.id === state.previewId);
    if (!item) return;
    $('#previewTitle').textContent = item.fileName;
    $('#previewSubtitle').textContent = `${item.name} · ${item.size} · ${item.path}`;
    let stage = '', bottom = '';

    if (item.cat === 'video') {
      stage = `<div class="video-player-frame" id="videoStageClick"><img src="${item.img}" alt=""/><button class="video-big-play" data-toggle-preview-play>${ico(state.playing ? 'pause' : 'play')}</button></div>`;
      bottom = `<button class="btn btn-ghost btn-sm" data-toggle-preview-play>${ico(state.playing ? 'pause' : 'play','icon-sm')}</button><span id="previewTimeLabel" class="mono">00:42 / ${formatDuration(item.duration || 180)}</span><input type="range" min="0" max="100" value="${state.playProgress}" id="previewPlayProgress" style="width:min(520px,45vw);accent-color:var(--accent)"/><span class="mono">${esc(item.codec || '')}</span>`;
    } else if (item.cat === 'audio') {
      stage = `<div class="preview-audio-card">
        <div class="preview-audio-head">${item.img ? `<img src="${item.img}" alt=""/>` : ''}<div><h3>${esc(item.name)}</h3><p>${esc(item.codec || '')} · ${esc(item.extra || '')}</p></div></div>
        <div class="waveform-box" style="background:#11131b"><div class="big-wave">${waveBars(item.id + 'big', 90)}</div></div>
      </div>`;
      bottom = `<button class="btn btn-primary btn-sm" data-toggle-preview-play data-text-btn>${ico(state.playing ? 'pause' : 'play','icon-sm')} ${state.playing ? '暂停' : '播放试听'}</button><span id="previewTimeLabel" class="mono">${formatDuration(Math.floor((item.duration || 180) * state.playProgress / 100))} / ${formatDuration(item.duration || 180)}</span><input type="range" min="0" max="100" value="${state.playProgress}" id="previewPlayProgress" style="width:min(420px,38vw);accent-color:var(--accent)"/><span>倍速 1.0× · 无损解码</span>`;
    } else if (item.cat === 'font') {
      stage = `<div class="preview-font-stage"><div style="font-size:12px;color:#777;letter-spacing:1px">实时字体试衣间 · 输入任意文字预览字形</div><input id="fontLiveInput" value="${esc(item.sample)}" style="font-family:${esc(item.fontFamily)}"/><div class="font-controls"><span>字体文件：${esc(item.fileName)}</span><span>·</span><span>${esc(item.extra || '')}</span></div></div>`;
      bottom = `<span>字重与字宽轴调节在桌面版中开放（Variable Font Axes）· 支持一键对比多个候选字体</span>`;
    } else if (item.img) {
      stage = `<img src="${item.img}" class="main-preview-img ${state.previewZoom ? 'zoomed' : ''}" id="mainPreviewImg" alt=""/>`;
      bottom = `<span>${item.width} × ${item.height} px</span><span>·</span><span>${esc(item.codec || '')}</span><span>·</span><span>${esc(item.extra || item.size)}</span><span>·</span><span>滚轮缩放（原型点击「100%」切换）</span>`;
    } else {
      stage = `<div style="width:min(560px,70vw);aspect-ratio:4/3;border-radius:14px;overflow:hidden">${thumbInner(item)}</div>`;
      bottom = `<span>${esc(item.extra || item.otherLine || item.size)}</span>`;
    }
    $('#previewStage').innerHTML = stage;
    $('#previewBottom').innerHTML = bottom;
    $('#zoomPreviewBtn span').textContent = state.previewZoom ? '165%' : '适应窗口';
  }

  function stepPreview(delta) {
    const list = currentPreviewList();
    const idx = list.indexOf(state.previewId);
    const next = list[(idx + delta + list.length) % list.length];
    if (next) openPreview(next, delta);
  }

  /* closeOverlayById 已在顶部动效核心中统一定义（带退场动画与打断令牌） */

  /* ---------------- 全局搜索面板 ---------------- */
  function openSearch(initial = '') {
    showLayerById('searchOverlay');
    const input = $('#commandInput');
    input.value = initial;
    commandFocusIndex = 0;
    renderCommandResults(initial);
    setTimeout(() => { if (isLayerOpen('searchOverlay')) { input.focus(); input.select(); } }, 40);
  }

  function renderCommandResults(q, animate = true) {
    const list = q.trim() ? items.filter(i => matchesQuery(i, q)) : items.filter(i => i.favorite || i.rating === 5).slice(0, 8);
    currentCommandResults = list.slice(0, 12);
    const pages = [];
    const pq = q.trim().toLowerCase();
    if (!pq || '设置'.includes(pq) || '目录'.includes(pq)) pages.push({ label: '打开「设置 → 媒体目录」', sub: '添加管理目录、排除规则与监控开关', action: 'page:directories' });
    if (!pq || '重复'.includes(pq)) pages.push({ label: '打开「重复与相似」检测', sub: '查找完全重复与视觉相似文件', action: 'page:duplicates' });
    const itemHtml = currentCommandResults.map((i, idx) => `<div class="command-result-item ${idx === commandFocusIndex ? 'focused' : ''}" data-cmd-item="${i.id}" data-cmd-idx="${idx}">
      ${i.img ? `<img src="${i.img}" alt=""/>` : `<div class="command-result-icon">${ico(CAT[i.cat].icon,'icon-sm')}</div>`}
      <div class="command-result-copy"><strong>${esc(i.name)}</strong><span>${esc(i.fileName)} · ${CAT[i.cat].label} · ${esc(i.size)}</span></div>
      <span class="badge badge-muted">${esc(i.ext)}</span>
    </div>`).join('');
    const pageHtml = pages.map(p => `<div class="command-result-item" data-cmd-action="${p.action}"><div class="command-result-icon">${ico('command','icon-sm')}</div><div class="command-result-copy"><strong>${p.label}</strong><span>${p.sub}</span></div></div>`).join('');
    $('#commandResults').innerHTML = (itemHtml || pageHtml ? itemHtml + pageHtml : `<div style="padding:28px;text-align:center;color:var(--muted)">没有找到匹配「${esc(q)}」的媒体，试试 <span class="mono">type:audio</span> 或标签关键词</div>`);
    if (animate) {
      $$('#commandResults .command-result-item').slice(0, 8).forEach((el, i) => {
        playAnim(el, [{ opacity: .25, transform: 'translateY(4px)' }, { opacity: 1, transform: 'translateY(0)' }], { duration: 170, delay: Math.min(i, 5) * 14, easing: MOTION.out, fill: 'backwards' });
      });
    }
  }

  /* ---------------- 模态框 ---------------- */
  function openActionModal(title, subtitle, bodyHTML, footerHTML) {
    closeSelectMenu();
    $('#actionModalTitle').innerHTML = `<strong>${title}</strong>${subtitle ? `<p>${subtitle}</p>` : ''}`;
    $('#actionModalBody').innerHTML = bodyHTML;
    $('#actionModalFooter').innerHTML = footerHTML || `<button class="btn btn-subtle" data-close="actionOverlay">完成</button>`;
    enhanceSelects($('#actionOverlay'));
    showLayerById('actionOverlay');
  }

  function openAddDirModal() {
    openActionModal('添加管理目录', '桌面版将调用系统原生目录选择器；此原型支持手动输入路径或尝试调用浏览器目录选择。', `
      <div class="form-grid">
        <div class="field-group full"><label>文件夹路径</label><div class="browse-row"><input id="newDirPath" placeholder="例如：D:\\素材库\\产品摄影 或 E:\\Movies"/><button class="btn btn-subtle" id="browseLocalDirBtn">浏览…</button></div><span class="field-hint">浏览器安全限制无法获取完整绝对路径，仅用于演示；正式桌面客户端可直接获取真实系统路径。</span></div>
        <div class="field-group"><label>显示名称（可选）</label><input id="newDirAlias" placeholder="默认使用文件夹名称"/></div>
        <div class="field-group"><label>初始扫描范围</label><select id="newDirScope"><option value="enabled">使用当前已启用的类型规则</option><option value="core">仅图片、音频、视频</option></select></div>
        <div class="field-group full"><div style="display:flex;gap:22px;margin-top:4px"><label style="font-weight:400;display:flex;align-items:center;gap:6px"><input type="checkbox" id="newDirSubdirs" checked/> 包含所有子文件夹</label><label style="font-weight:400;display:flex;align-items:center;gap:6px"><input type="checkbox" id="newDirWatch" checked/> 实时监控文件新增与修改</label></div></div>
      </div>
      <div class="callout safe" style="margin-top:16px">${ico('shield')}<div>首次扫描会优先快速列出文件名与格式，再在后台生成缩略图与内容哈希。<strong>只读操作，不移动、不重命名、不删除你的文件。</strong></div></div>
    `, `<button class="btn btn-subtle" data-close="actionOverlay">取消</button><button class="btn btn-primary" id="confirmAddDirBtn">${ico('plus','icon-sm')} 添加并开始扫描</button>`);
    setTimeout(() => { const el = $('#newDirPath'); if (el) el.focus(); }, 50);
  }

  async function tryBrowserPickDirectory() {
    if (!window.showDirectoryPicker) {
      toast('当前浏览器不支持目录选择器，请手动输入路径', 'warn');
      return;
    }
    try {
      const handle = await window.showDirectoryPicker({ mode: 'read' });
      const input = $('#newDirPath');
      if (input) input.value = `本地文件夹\\${handle.name}`;
      const alias = $('#newDirAlias');
      if (alias && !alias.value) alias.value = handle.name;
      toast(`已选择文件夹：${handle.name}`);
    } catch (err) {
      if (err && err.name !== 'AbortError') toast('浏览器目录选择未完成，可手动输入路径', 'warn');
    }
  }

  function openNewCollectionModal() {
    openActionModal('新建合集', '用合集跨目录整理灵感，不会在硬盘复制原文件。', `
      <div class="form-grid">
        <div class="field-group full"><label>合集名称</label><input id="newCollectionName" placeholder="例如：春季品牌片提案素材"/></div>
        <div class="field-group full"><label>合集类型</label><select id="newCollectionType"><option value="manual">手动合集 · 自己挑选素材加入</option><option value="smart">智能合集 · 按标签自动收录（示例：标签 = 参考）</option></select></div>
      </div>`, `<button class="btn btn-subtle" data-close="actionOverlay">取消</button><button class="btn btn-primary" id="confirmNewCollectionBtn">创建合集</button>`);
  }

  /* ---------------- 扫描模拟 ---------------- */
  function startSimulatedScan(sourceId = null, customName = '') {
    if (state.scanJob && state.scanJob.active) {
      toast('已有扫描任务正在进行中，可在任务中心查看', 'warn');
      openTaskDrawer();
      return;
    }
    const src = sourceId ? sources.find(s => s.id === sourceId) : null;
    state.scanJob = {
      active: true, paused: false, progress: 0, found: 0,
      sourceId: src ? src.id : null,
      name: customName || (src ? `增量扫描 · ${src.name}` : '全盘增量扫描 · 4 个启用目录'),
      current: '正在遍历目录树…'
    };
    $('#taskBadge').textContent = '1';
    popScale($('#taskBadge'), 1.35, 260);
    if (isLayerOpen('taskDrawer')) renderTaskDrawer();
    toast('已开始增量扫描，可在右上角任务中心查看进度');
    clearInterval(scanTimer);
    const samples = ['DSC_4920.RAF', 'clip_03_C004.mp4', 'ambient_pad_loop.wav', 'brand_spec_v2.pdf', 'font_family.otf'];
    scanTimer = setInterval(() => {
      const job = state.scanJob;
      if (!job || !job.active || job.paused) return;
      job.progress = Math.min(100, job.progress + (4 + Math.random() * 9));
      job.found += Math.floor(8 + Math.random() * 42);
      job.current = `正在解析：D:\\Photos\\Archive\\2026\\${samples[Math.floor(Math.random() * samples.length)]}`;
      if (job.progress >= 100) {
        clearInterval(scanTimer);
        job.active = false;
        job.found = Math.max(job.found, 128);
        state.taskHistory.unshift({ title: job.name, time: '刚刚', desc: `发现 ${job.found} 个媒体文件，更新索引并生成预览`, status: 'done' });
        const s = sources.find(x => x.id === job.sourceId);
        if (s) { s.lastScan = '刚刚'; s.count += job.found; }
        $('#taskBadge').textContent = String(state.taskHistory.filter(t => t.status === 'warn').length);
        toast(`扫描完成：共发现并更新 ${job.found} 个媒体文件`);
        if (isLayerOpen('taskDrawer')) renderTaskDrawer(true);
        if (state.view === 'settings' && state.settingsTab === 'directories') renderMain(true, 'none');
      } else if (isLayerOpen('taskDrawer')) {
        renderTaskDrawer();
      }
    }, 320);
  }

  function renderTaskDrawer(force = false) {
    const job = state.scanJob;
    const body = $('#taskDrawerBody');
    const sig = job && job.active ? 'active:' + (!!job.paused) : 'idle';
    if (!force && body.dataset.renderSig === sig && sig !== 'idle') {
      const bar = $('[data-job-progress]', body);
      if (bar) bar.style.width = `${job.progress}%`;
      const pct = $('[data-job-percent]', body);
      if (pct) pct.textContent = `${Math.round(job.progress)}%`;
      const found = $('[data-job-found]', body);
      if (found) found.textContent = `已发现 ${job.found} 个文件`;
      const log = $('[data-job-current]', body);
      if (log && log.textContent !== job.current) {
        log.textContent = job.current;
        playAnim(log, [{ opacity: .4 }, { opacity: 1 }], { duration: 180 });
      }
      return;
    }
    const activeHtml = job && job.active ? `<div class="task-card" style="border-color:var(--accent-border)">
      <div class="task-card-top"><strong>${ico('refresh','icon-sm')} ${esc(job.name)}</strong><span class="badge badge-accent" data-job-percent>${Math.round(job.progress)}%</span></div>
      <div class="progress-track"><span data-job-progress style="width:${job.progress}%"></span></div>
      <div class="task-stats"><span data-job-found>已发现 ${job.found} 个文件</span><span>${job.paused ? '已暂停' : '后台运行中'}</span></div>
      <div class="task-log"><span data-job-current>${esc(job.current)}</span></div>
      <div style="display:flex;gap:8px;margin-top:12px"><button class="btn btn-subtle btn-sm" data-task-action="${job.paused ? 'resume' : 'pause'}">${ico(job.paused ? 'play' : 'minus','icon-xs')} ${job.paused ? '继续任务' : '暂停任务'}</button><button class="btn btn-ghost btn-sm" data-task-action="cancel">取消扫描</button></div>
    </div>` : `<div class="callout safe" style="margin-bottom:14px">${ico('check-circle')}<div>当前没有正在运行的目录扫描。点击顶部「扫描目录」可随时手动增量扫描。</div></div>`;
    $('#taskDrawerBody').innerHTML = activeHtml + `
      <div class="task-card">
        <div class="task-card-top"><strong>${ico('image','icon-sm')} 缩略图与波形生成队列</strong><span class="badge badge-muted">后台持续运行</span></div>
        <div class="progress-track thin"><span style="width:76%"></span></div>
        <div class="task-stats"><span>已完成 684 / 900 个预览</span><span>剩余约 1 分钟</span></div>
      </div>
      <h4 style="font-size:12px;color:var(--muted);margin:20px 0 10px">历史记录与异常报告</h4>
      ${state.taskHistory.map(t => `<div class="task-card"><div class="task-card-top"><strong>${ico(t.status === 'done' ? 'check-circle' : 'alert','icon-sm')} ${esc(t.title)}</strong><span class="muted-text" style="margin:0">${esc(t.time)}</span></div><div class="muted-text">${esc(t.desc)}</div></div>`).join('')}
      <div class="task-card" style="border-color:rgba(234,179,86,.25)">
        <div class="task-card-top"><strong>${ico('alert','icon-sm')} 扫描跳过详情（3 项）</strong><span class="badge badge-warn">不影响主流程</span></div>
        <div class="task-log">
          <span>· 已忽略临时文件：~$Draft_01.tmp</span>
          <span>· 未启用格式（可在文件类型中添加）：render.cub</span>
          <span>· 无读取权限子目录：D:\\System Volume Information</span>
        </div>
      </div>`;
    body.dataset.renderSig = sig;
  }

  function openTaskDrawer() {
    closeOverlayById('filterDrawer');
    renderTaskDrawer(true);
    showLayerById('taskDrawer');
  }

  /* ---------------- 高级筛选抽屉 ---------------- */
  function renderFilterDrawer() {
    const f = state.filters;
    $('#filterDrawerBody').innerHTML = `
      <div class="filter-section"><label>具体扩展名格式</label><select id="fFormat"><option value="all">全部格式</option>${['RAW','JPG','PNG','WEBP','HEIC','MP4','MOV','MKV','FLAC','WAV','MP3','OGG','AIFF','OTF','TTF','WOFF2','PSD','AI','SKETCH','GLB','FBX','PDF','EPUB','CBZ','ASS','LRC','ZIP'].map(x => `<option value="${x}" ${f.format === x ? 'selected' : ''}>${x === 'RAW' ? 'RAW 原片（RAF/DNG/CR3 等）' : '.' + x}</option>`).join('')}</select></div>
      <div class="filter-section"><label>来源目录</label><select id="fSource"><option value="all">全部来源目录</option>${sources.map(s => `<option value="${s.id}" ${f.source === s.id ? 'selected' : ''}>${esc(s.name)}</option>`).join('')}</select></div>
      <div class="filter-section"><label>最低个人评分</label><div class="segmented-control">${[0,1,3,4,5].map(n => `<button data-filter-rating="${n}" class="${f.rating === n ? 'active' : ''}" style="flex:1">${n === 0 ? '不限' : n + '★+'}</button>`).join('')}</div></div>
      <div class="filter-section"><label>颜色标签</label><div class="swatch-row"><button class="chip ${f.color === '' ? 'active' : ''}" data-filter-color="">不限</button>${[['red','红色'],['orange','橙色'],['green','绿色'],['blue','蓝色'],['purple','紫色']].map(([k,l]) => `<button class="chip ${f.color === k ? 'active' : ''}" data-filter-color="${k}"><i class="color-dot-inline" style="background:${k}"></i>${l}</button>`).join('')}</div></div>
        <div class="filter-section"><label>更多条件</label><label style="display:flex;align-items:center;gap:8px;font-size:12px;color:var(--text-2);font-weight:400;padding:6px 0"><input type="checkbox" id="fFavOnly" ${f.favorite ? 'checked' : ''}/> 仅显示已收藏的文件</label><label style="display:flex;align-items:center;gap:8px;font-size:12px;color:var(--text-2);font-weight:400;padding:6px 0"><input type="checkbox" id="fOfflineOnly" ${f.offlineOnly ? 'checked' : ''}/> 仅显示来源离线的文件</label></div>`;
    enhanceSelects($('#filterDrawer'));
  }

  function openFilterDrawer() {
    closeOverlayById('taskDrawer');
    renderFilterDrawer();
    showLayerById('filterDrawer');
  }

  function applyFilterDrawerValues() {
    state.filters.format = $('#fFormat').value;
    state.filters.source = $('#fSource').value;
    state.filters.favorite = $('#fFavOnly').checked;
    state.filters.offlineOnly = $('#fOfflineOnly').checked;
    closeOverlayById('filterDrawer');
    renderMain(true, 'filter');
  }

  /* 批量选中状态局部同步：只动选中样式与浮动底栏，不刷新整页 */
  function syncSelectionDOM(changedId = null) {
    $$('.media-card[data-item-id]').forEach(c => {
      c.classList.toggle('selected', state.selected.has(c.dataset.itemId));
    });
    $$('.media-row[data-item-id]').forEach(r => {
      const on = state.selected.has(r.dataset.itemId);
      r.classList.toggle('selected', on);
      const cb = $('[data-row-check]', r);
      if (cb) cb.checked = on;
    });
    if (changedId) {
      const card = $(`.media-card[data-item-id="${changedId}"]`);
      if (card) popScale($('.check-box', card) || card, 1.22, 230);
    }
    const existing = $('.selection-bar');
    if (state.selected.size === 0) {
      if (existing) {
        existing.style.animation = 'none';
        const a = playAnim(existing, [
          { opacity: 1, transform: 'translateY(0) scale(1)' },
          { opacity: 0, transform: 'translateY(12px) scale(.97)' }
        ], { duration: 170, easing: MOTION.exit, fill: 'forwards' });
        onAnimDone(a, 170, () => { if (!state.selected.size && existing.isConnected) existing.remove(); });
      }
      return;
    }
    if (existing) {
      const strong = $('strong', existing);
      if (strong) { strong.textContent = String(state.selected.size); popScale(strong, 1.3, 230); }
    } else {
      const host = $('.media-grid, .media-list');
      if (host) {
        host.insertAdjacentHTML('afterend', selectionBarHTML());
        popScale($('.selection-bar strong'), 1.2, 220);
      }
    }
  }

  function dismissDupeGroup(gid, afterToast) {
    const groupEl = $(`.dupe-group[data-dupe-group="${gid}"]`);
    const commit = () => {
      if (state.dupeResolved.has(gid)) return;
      state.dupeResolved.add(gid);
      renderMain(true, 'subtle');
      if (afterToast) afterToast();
    };
    if (!groupEl || motionReduced() || groupEl.dataset.removing === '1') { commit(); return; }
    groupEl.dataset.removing = '1';
    const h = groupEl.offsetHeight, mb = getComputedStyle(groupEl).marginBottom;
    groupEl.style.overflow = 'hidden';
    const a = playAnim(groupEl, [
      { opacity: 1, transform: 'translateX(0)', height: `${h}px`, marginBottom: mb },
      { opacity: 0, transform: 'translateX(-26px)', height: '0px', marginBottom: '0px' }
    ], { duration: 215, easing: MOTION.exit, fill: 'forwards' });
    onAnimDone(a, 215, commit);
  }

  function downloadJSON(filename, data) {
    const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url; a.download = filename;
    document.body.appendChild(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  /* ---------------- 事件委托 ---------------- */
  document.addEventListener('click', e => {
    const t = e.target;

    // 关闭浮层
    const closeBtn = t.closest('[data-close]');
    if (closeBtn) { closeOverlayById(closeBtn.dataset.close); return; }
    if (t.id === 'searchOverlay' || t.id === 'actionOverlay') { closeOverlayById(t.id); return; }
    if (t.id === 'filterBackdrop') { closeOverlayById('filterDrawer'); return; }
    if (t.id === 'taskBackdrop') { closeOverlayById('taskDrawer'); return; }

    // 选择复选框（优先于卡片点击）：原位更新选中态，不整页刷新
    const selectBtn = t.closest('[data-action="toggle-select"]');
    if (selectBtn) {
      const id = selectBtn.dataset.id;
      if (state.selected.has(id)) state.selected.delete(id); else state.selected.add(id);
      syncSelectionDOM(id);
      return;
    }
    const rowCheck = t.closest('[data-row-check]');
    if (rowCheck) {
      const id = rowCheck.dataset.rowCheck;
      if (rowCheck.checked) state.selected.add(id); else state.selected.delete(id);
      syncSelectionDOM(id);
      return;
    }

    // 左侧主导航（按侧栏相对位置决定前进/后退方向）
    const navBtn = t.closest('[data-nav]');
    if (navBtn) {
      const nav = navBtn.dataset.nav;
      const st = navBtn.dataset.settingsTab;
      const dir = navDirectionFromButton(navBtn);
      if (st) state.settingsTab = st;
      navigate({ nav }, { direction: dir });
      return;
    }
    const catBtn = t.closest('[data-category]');
    if (catBtn) { navigate({ category: catBtn.dataset.category }, { direction: navDirectionFromButton(catBtn) }); return; }
    const srcNav = t.closest('[data-source-nav]');
    if (srcNav) {
      const dir = navDirectionFromButton(srcNav);
      state.view = 'source'; state.sourceId = srcNav.dataset.sourceNav; state.search = '';
      state.filters = { format: 'all', rating: 0, favorite: false, source: 'all', color: '', offlineOnly: false };
      renderMain(false, { kind: 'route', direction: dir }); return;
    }
    const settingsTabBtn = t.closest('[data-settings-tab-btn]');
    if (settingsTabBtn) {
      const order = ['directories', 'types', 'general', 'performance', 'privacy'];
      const nextTab = settingsTabBtn.dataset.settingsTabBtn;
      if (nextTab === state.settingsTab) return;
      const dir = order.indexOf(nextTab) > order.indexOf(state.settingsTab) ? 1 : -1;
      state.settingsTab = nextTab;
      renderMain(true, { kind: 'tab', direction: dir });
      return;
    }
    const collCard = t.closest('[data-collection-id]');
    if (collCard) { state.currentCollectionId = collCard.dataset.collectionId; state.view = 'collectionDetail'; state.search = ''; renderMain(false, { kind: 'route', direction: 1 }); return; }

    // 集合视图内专用
    if (t.closest('#newCollectionBtn')) { openNewCollectionModal(); return; }
    if (t.closest('#confirmNewCollectionBtn')) {
      const name = $('#newCollectionName').value.trim();
      if (!name) { toast('请填写合集名称', 'warn'); return; }
      const isSmart = $('#newCollectionType').value === 'smart';
      const c = { id: 'c' + Date.now(), name, note: isSmart ? '智能规则 · 标签包含「参考」' : '手动合集 · 刚刚创建', ids: isSmart ? items.filter(i => i.tags.includes('参考')).map(i => i.id) : [], smart: isSmart, ruleText: '标签 包含「参考」' };
      collections.unshift(c);
      closeOverlayById('actionOverlay'); renderMain(false); toast(`已创建合集「${name}」`); return;
    }

    // 重复检测
    const dupePick = t.closest('[data-dupe-pick]');
    if (dupePick) {
      const [g, opt] = dupePick.dataset.dupePick.split(':');
      state.dupeKeep[g] = opt; renderMain(true); return;
    }
    const dupeSkip = t.closest('[data-dupe-skip]');
    if (dupeSkip) { dismissDupeGroup(dupeSkip.dataset.dupeSkip, () => toast('已暂时忽略该组，下次可重新检测')); return; }
    const dupeResolve = t.closest('[data-dupe-resolve]');
    if (dupeResolve) {
      const gid = dupeResolve.dataset.dupeResolve;
      const g = DUPE_GROUPS.find(g => g.id === gid);
      const removedOpt = g.items.find(o => o.id !== state.dupeKeep[gid]);
      dismissDupeGroup(gid, () => toast(`已将 ${removedOpt.name} 加入待清理清单（原文件未删除）`)); return;
    }
    if (t.closest('#rerunDupeScanBtn')) { state.dupeResolved.clear(); renderMain(true); toast('已重新完成感知哈希比对（演示数据）'); return; }
    if (t.closest('#resetDupesDemoBtn')) { state.dupeResolved.clear(); renderMain(true); return; }

    // 通用动作
    if (t.closest('[data-action="add-dir"], #sidebarAddDir, #emptyAddDirBtn')) { openAddDirModal(); return; }
    if (t.closest('[data-action="start-scan"]')) { startSimulatedScan(); return; }

    // 目录设置操作
    const dirScan = t.closest('[data-dir-scan]');
    if (dirScan) { startSimulatedScan(dirScan.dataset.dirScan); return; }
    const dirReconn = t.closest('[data-dir-reconnect]');
    if (dirReconn) {
      const s = sources.find(s => s.id === dirReconn.dataset.dirReconnect);
      if (s) { s.online = true; toast(`目录 ${s.name} 已重新连接，将在下次扫描刷新在线状态`); renderMain(true); }
      return;
    }
    const dirRemove = t.closest('[data-dir-remove]');
    if (dirRemove) {
      const s = sources.find(s => s.id === dirRemove.dataset.dirRemove);
      if (!s) return;
      openActionModal(`移除目录「${esc(s.name)}」？`, '此操作只会移除映集中的索引记录。', `<div class="callout safe">${ico('shield')}<div>硬盘上的文件夹 <span class="mono">${esc(s.path)}</span> 及其所有原始文件<strong>不会被删除或改动</strong>。</div></div>`, `<button class="btn btn-subtle" data-close="actionOverlay">取消</button><button class="btn btn-danger" id="confirmRemoveDir" data-remove-path="${esc(s.id)}">仅从映集移除</button>`);
      return;
    }
    if (t.closest('#confirmRemoveDir')) {
      const id = $('#confirmRemoveDir').dataset.removePath;
      sources = sources.filter(s => s.id !== id);
      if (state.sourceId === id && state.view === 'source') state.view = 'all';
      closeOverlayById('actionOverlay'); renderMain(false); toast('已从映集移除该目录的索引，磁盘文件保持不变'); return;
    }
    const dirEdit = t.closest('[data-dir-edit]');
    if (dirEdit) {
      const s = sources.find(s => s.id === dirEdit.dataset.dirEdit);
      openActionModal(`目录专属排除规则 · ${esc(s.name)}`, esc(s.path), `
        <div class="field-group full"><label>仅对当前目录生效的排除规则（每行一条）</label><textarea id="dirExcludeText" placeholder="例如：\\Exports\\*&#10;*.part&#10;临时备份">${esc((state.customDirExcludes[s.id] || []).join('\n'))}</textarea></div>
        <p class="field-hint" style="margin-top:10px">排除规则仅影响扫描发现范围，不会移动或删除已存在的文件；保存后下次扫描生效。</p>
      `, `<button class="btn btn-subtle" data-close="actionOverlay">取消</button><button class="btn btn-primary" id="saveDirExcludeBtn" data-dir-id="${s.id}">保存规则</button>`);
      return;
    }
    if (t.closest('#saveDirExcludeBtn')) {
      const id = $('#saveDirExcludeBtn').dataset.dirId;
      state.customDirExcludes[id] = $('#dirExcludeText').value.split('\n').map(x => x.trim()).filter(Boolean);
      closeOverlayById('actionOverlay'); toast('目录专属排除规则已保存'); return;
    }

    // 文件类型规则
    if (t.closest('#restoreDefaultRulesBtn')) {
      SCAN_TYPES.forEach(tp => { scanRules[tp.key] = tp.recommended; });
      renderMain(true); toast('已恢复推荐的扫描类型默认开关'); return;
    }
    if (t.closest('#addCustomExtBtn')) {
      const raw = $('#customExtInput').value.trim().replace(/^\./, '').toLowerCase();
      const targetKey = $('#customExtTarget').value;
      if (!raw || !/^[a-z0-9]{1,10}$/.test(raw)) { toast('请输入合法的扩展名（字母或数字）', 'warn'); return; }
      customExts.push({ ext: raw, target: SCAN_TYPES.find(x => x.key === targetKey).label });
      const tp = SCAN_TYPES.find(x => x.key === targetKey);
      if (!tp.exts.includes(raw)) tp.exts.push(raw);
      renderMain(true); toast(`已将 .${raw} 加入「${tp.label}」扫描规则`); return;
    }
    const rmCustom = t.closest('[data-remove-custom-ext]');
    if (rmCustom) { customExts.splice(Number(rmCustom.dataset.removeCustomExt), 1); renderMain(true); return; }
    const rmExcl = t.closest('[data-remove-exclusion]');
    if (rmExcl) { exclusions.splice(Number(rmExcl.dataset.removeExclusion), 1); renderMain(true); return; }
    if (t.closest('#addExclusionBtn')) {
      const val = $('#newExclusionInput').value.trim();
      if (val && !exclusions.includes(val)) { exclusions.push(val); renderMain(true); toast(`已添加排除规则：${val}`); }
      return;
    }

    // 主题与其他设置
    const setTheme = t.closest('[data-set-theme]');
    if (setTheme) { setThemeMode(setTheme.dataset.setTheme, { x: e.clientX, y: e.clientY }); renderMain(true, 'none'); return; }
    if (t.closest('#clearCacheBtn')) {
      const spans = $('#cacheBar').children;
      if (spans[2]) spans[2].style.width = '0';
      toast('已清理闲置预览缓存（元数据与标签未受影响）'); return;
    }
    if (t.closest('#exportMetadataBtn')) {
      downloadJSON('reelset-metadata-sample.json', {
        app: 'ReelSet / 映集', exportedAt: new Date().toISOString(), nonDestructive: true,
        items: items.map(i => ({ fileName: i.fileName, path: i.path, category: CAT[i.cat].label, tags: i.tags, rating: i.rating, favorite: i.favorite }))
      });
      toast('已导出 reelset-metadata-sample.json'); return;
    }
    if (t.closest('#rebuildIndexBtn')) {
      openActionModal('重建全部索引？', '高破坏性的索引操作需要明确确认', `<div class="callout">${ico('alert')}<div>重建索引将重新读取全部目录并<strong>清空未导出的标签与评分</strong>。磁盘原始文件不会受影响。原型不会真正清空数据。</div></div>`, `<button class="btn btn-subtle" data-close="actionOverlay">取消</button><button class="btn btn-primary" id="confirmRebuild">导出备份并开始重建</button>`);
      return;
    }
    if (t.closest('#confirmRebuild')) {
      closeOverlayById('actionOverlay'); startSimulatedScan(); toast('已生成示例备份并开始重新扫描索引'); return;
    }

    // 浏览工具栏
    if (t.closest('[data-open-preview]')) { openPreview(t.closest('[data-open-preview]').dataset.openPreview); return; }
    const previewItemBtn = t.closest('[data-preview-item]');
    if (previewItemBtn) { openPreview(previewItemBtn.dataset.previewItem); return; }
    if (t.closest('#closeInspectorBtn')) { closeInspector(); return; }
    if (t.closest('#openFilterBtn, #pageOpenFilterBtn')) { openFilterDrawer(); return; }
    if (t.closest('#clearViewSearch')) {
      state.search = '';
      renderMain(true, 'filter');
      const inp = $('#viewSearchInput');
      if (inp) inp.focus();
      return;
    }
    if (t.closest('[data-reset-quick]')) {
      state.filters.format = 'all'; state.filters.favorite = false; renderMain(true, 'filter'); return;
    }
    const quickFmt = t.closest('[data-quick-format]');
    if (quickFmt) {
      const v = quickFmt.dataset.quickFormat;
      state.filters.format = state.filters.format === v ? 'all' : v;
      renderMain(true, 'filter'); return;
    }
    if (t.closest('[data-toggle-fav-filter]')) { state.filters.favorite = !state.filters.favorite; renderMain(true, 'filter'); return; }
    const layoutBtn = t.closest('[data-layout]');
    if (layoutBtn) {
      if (state.layout !== layoutBtn.dataset.layout) { state.layout = layoutBtn.dataset.layout; renderMain(true, 'layout'); }
      return;
    }
    const clearF = t.closest('[data-clear-filter]');
    if (clearF) {
      const k = clearF.dataset.clearFilter;
      state.filters[k] = k === 'format' || k === 'source' ? 'all' : k === 'color' ? '' : k === 'rating' ? 0 : false;
      renderMain(true, 'filter'); return;
    }
    if (t.closest('[data-reset-all-filters]')) {
      state.filters = { format: 'all', rating: 0, favorite: false, source: 'all', color: '', offlineOnly: false };
      renderMain(true, 'filter'); return;
    }

    // 筛选抽屉内部
    const fRate = t.closest('[data-filter-rating]');
    if (fRate) {
      state.filters.rating = Number(fRate.dataset.filterRating);
      $$('#filterDrawer [data-filter-rating]').forEach(b => b.classList.toggle('active', b === fRate));
      popScale(fRate, 1.06, 200);
      return;
    }
    const fColor = t.closest('[data-filter-color]');
    if (fColor) {
      state.filters.color = fColor.dataset.filterColor;
      $$('#filterDrawer [data-filter-color]').forEach(b => b.classList.toggle('active', b === fColor));
      popScale(fColor, 1.1, 200);
      return;
    }
    if (t.closest('#applyFiltersBtn')) { applyFilterDrawerValues(); return; }
    if (t.closest('#resetFiltersBtn')) { state.filters = { format: 'all', rating: 0, favorite: false, source: 'all', color: '', offlineOnly: false }; renderFilterDrawer(); return; }

    // 详情编辑
    const rateBtn = t.closest('[data-rate]');
    if (rateBtn) {
      const item = items.find(i => i.id === rateBtn.dataset.rateId);
      const n = Number(rateBtn.dataset.rate);
      if (item) {
        item.rating = n === item.rating ? 0 : n;
        refreshAfterItemEdit(item.id);
        $$('#inspector .star-rating button').forEach((b, idx) => {
          if (b.classList.contains('lit')) {
            playAnim(b, [{ transform: 'scale(.75)', opacity: .5 }, { transform: 'scale(1.18)', opacity: 1, offset: .6 }, { transform: 'scale(1)', opacity: 1 }], { duration: 300, delay: idx * 28, easing: MOTION.spring, fill: 'backwards' });
          }
        });
      }
      return;
    }
    const favBtn = t.closest('[data-inspector-fav]');
    if (favBtn) {
      const item = items.find(i => i.id === favBtn.dataset.inspectorFav);
      if (item) { item.favorite = !item.favorite; refreshAfterItemEdit(item.id); popScale($(`[data-inspector-fav="${item.id}"]`), 1.06, 220); toast(item.favorite ? '已加入收藏' : '已取消收藏'); }
      return;
    }
    const addTagBtn = t.closest('[data-add-tag]');
    if (addTagBtn) { addTagFromInput(addTagBtn.dataset.addTag); return; }
    const rmTag = t.closest('[data-remove-tag]');
    if (rmTag) {
      const [id, tag] = rmTag.dataset.removeTag.split(':');
      const item = items.find(i => i.id === id);
      if (item) { item.tags = item.tags.filter(x => x !== tag); refreshAfterItemEdit(id); }
      return;
    }
    const colBtn = t.closest('[data-color]');
    if (colBtn) {
      const item = items.find(i => i.id === colBtn.dataset.colorId);
      if (item) { item.color = colBtn.dataset.color; refreshAfterItemEdit(item.id); }
      return;
    }

    // 批量选择操作
    const selAction = t.closest('[data-selection-action]');
    if (selAction) {
      const act = selAction.dataset.selectionAction;
      if (act === 'clear') { state.selected.clear(); syncSelectionDOM(); }
      else if (act === 'favorite') { items.forEach(i => { if (state.selected.has(i.id)) i.favorite = true; }); state.selected.clear(); renderMain(true, 'none'); toast('已将所选文件标记为收藏'); }
      else if (act === 'tag') {
        openActionModal(`为 ${state.selected.size} 个项目添加标签`, '标签只写入映集索引。', `<div class="field-group"><label>标签名称</label><input id="batchTagInput" placeholder="例如：待修图"/></div>`, `<button class="btn btn-subtle" data-close="actionOverlay">取消</button><button class="btn btn-primary" id="applyBatchTagBtn">添加标签</button>`);
      } else if (act === 'collect') {
        openActionModal(`将 ${state.selected.size} 个项目加入合集`, '不复制文件，只建立引用。', `<div class="field-group"><label>选择目标合集</label><select id="batchCollectionSelect">${collections.map(c => `<option value="${c.id}">${esc(c.name)}</option>`).join('')}</select></div>`, `<button class="btn btn-subtle" data-close="actionOverlay">取消</button><button class="btn btn-primary" id="applyBatchCollectBtn">加入合集</button>`);
      }
      return;
    }
    if (t.closest('#applyBatchTagBtn')) {
      const tag = $('#batchTagInput').value.trim();
      if (!tag) { toast('请输入标签名称', 'warn'); return; }
      items.forEach(i => { if (state.selected.has(i.id) && !i.tags.includes(tag)) i.tags.push(tag); });
      state.selected.clear(); closeOverlayById('actionOverlay'); renderMain(true); toast(`已为所选项目添加标签 #${tag}`); return;
    }
    if (t.closest('#applyBatchCollectBtn')) {
      const cid = $('#batchCollectionSelect').value;
      const c = collections.find(c => c.id === cid);
      if (c) { state.selected.forEach(id => { if (!c.ids.includes(id)) c.ids.push(id); }); }
      state.selected.clear(); closeOverlayById('actionOverlay'); renderMain(true); toast(`已加入合集「${c ? c.name : ''}」`); return;
    }

    // 启用分类扫描横幅
    const enCat = t.closest('[data-enable-cat]');
    if (enCat) { scanRules[enCat.dataset.enableCat] = true; renderMain(true); toast('已开启此分类的自动扫描规则'); return; }

    // 预览控制
    if (t.closest('[data-toggle-preview-play]') || t.closest('#videoStageClick')) { togglePlay(); updatePlayButtons(); return; }
    if (t.closest('#prevPreviewBtn')) { stepPreview(-1); return; }
    if (t.closest('#nextPreviewBtn')) { stepPreview(1); return; }
    if (t.closest('#zoomPreviewBtn')) {
      state.previewZoom = !state.previewZoom;
      const img = $('#mainPreviewImg');
      if (img) img.classList.toggle('zoomed', state.previewZoom);
      $('#zoomPreviewBtn span').textContent = state.previewZoom ? '165%' : '适应窗口';
      return;
    }
    if (t.closest('#openExternalBtn')) {
      const item = items.find(i => i.id === state.previewId);
      if (item) toast(`原型提示：桌面版将用系统默认应用打开 ${item.fileName}`);
      return;
    }

    // 目录弹窗内部
    if (t.closest('#browseLocalDirBtn')) { tryBrowserPickDirectory(); return; }
    if (t.closest('#confirmAddDirBtn')) {
      const rawPath = $('#newDirPath').value.trim();
      if (!rawPath) { toast('请填写目录路径或使用「浏览…」', 'warn'); return; }
      if (sources.some(s => s.path.toLowerCase() === rawPath.toLowerCase())) { toast('该目录已在管理列表中', 'warn'); return; }
      const scope = $('#newDirScope').value;
      if (scope === 'core') { SCAN_TYPES.forEach(tp => { scanRules[tp.key] = ['image', 'audio', 'video'].includes(tp.key); }); }
      const alias = $('#newDirAlias').value.trim();
      const parts = rawPath.split(/[\\/]/).filter(Boolean);
      const s = {
        id: 's' + Date.now(), name: alias || parts[parts.length - 1] || '新建目录', path: rawPath, count: 0, lastScan: '扫描中…',
        online: true, enabled: true, watch: $('#newDirWatch').checked, subdirs: $('#newDirSubdirs').checked
      };
      sources.push(s);
      closeOverlayById('actionOverlay');
      state.view = 'settings'; state.settingsTab = 'directories';
      renderMain(false);
      startSimulatedScan(s.id);
      return;
    }

    // 任务中心操作
    const taskAction = t.closest('[data-task-action]');
    if (taskAction && state.scanJob) {
      const a = taskAction.dataset.taskAction;
      if (a === 'pause') state.scanJob.paused = true;
      if (a === 'resume') state.scanJob.paused = false;
      if (a === 'cancel') {
        state.scanJob.active = false; clearInterval(scanTimer);
        toast('已取消扫描任务，已建立的索引会保留');
      }
      renderTaskDrawer(); return;
    }

    // 全局搜索快捷词与结果
    const qBtn = t.closest('[data-query]');
    if (qBtn) {
      const input = $('#commandInput'); input.value = qBtn.dataset.query;
      commandFocusIndex = 0; renderCommandResults(input.value); input.focus(); return;
    }
    const cmdItem = t.closest('[data-cmd-item]');
    if (cmdItem) {
      const id = cmdItem.dataset.cmdItem;
      closeOverlayById('searchOverlay');
      const item = items.find(i => i.id === id);
      if (item) { state.view = 'category'; state.category = item.cat; renderMain(false); openInspector(id); }
      return;
    }
    const cmdAction = t.closest('[data-cmd-action]');
    if (cmdAction) {
      closeOverlayById('searchOverlay');
      const a = cmdAction.dataset.cmdAction;
      if (a === 'page:directories') { state.settingsTab = 'directories'; navigate({ nav: 'settings' }); }
      else if (a === 'page:duplicates') navigate({ nav: 'duplicates' });
      return;
    }

    // 简单 toast 提示
    const toastBtn = t.closest('[data-toast]');
    if (toastBtn) { toast(toastBtn.dataset.toast); return; }

    // 普通卡片点击（最后判断，避免按钮触发）
    const card = t.closest('.media-card, .media-row');
    if (card && card.dataset.itemId) { openInspector(card.dataset.itemId); return; }

    if (t.closest('#librarySwitch')) {
      openActionModal('媒体库管理', '可以为不同项目或客户建立相互隔离的媒体库。', `
        <div class="task-card" style="border-color:var(--accent-border)"><div class="task-card-top"><strong>${ico('database','icon-sm')} 个人素材库（当前）</strong><span class="badge badge-success">当前打开</span></div><div class="muted-text">1,892 个索引文件 · 位于 %APPDATA%\\ReelSet\\libraries\\personal</div></div>
        <div class="task-card"><div class="task-card-top"><strong>${ico('database','icon-sm')} 客户项目 A · 商业拍摄</strong><span class="badge badge-muted">未打开</span></div><div class="muted-text">独立的标签、合集与缓存空间</div></div>
      `, `<button class="btn btn-subtle" data-close="actionOverlay">关闭</button><button class="btn btn-primary" data-close="actionOverlay" data-toast="原型演示：桌面版将引导新建独立媒体库">新建媒体库</button>`);
    }
  });

  function addTagFromInput(id) {
    const input = $('#inspectorTagInput');
    if (!input) return;
    const val = input.value.trim().replace(/^#/, '');
    if (!val) return;
    const item = items.find(i => i.id === id);
    if (item && !item.tags.includes(val)) item.tags.push(val);
    refreshAfterItemEdit(id);
  }

  document.addEventListener('change', e => {
    const t = e.target;
    if (t.id === 'sortSelect') { state.sort = t.value; renderMain(true, 'filter'); }
    if (t.matches('[data-scan-rule]')) {
      const key = t.dataset.scanRule;
      scanRules[key] = t.checked;
      toast(`${SCAN_TYPES.find(x => x.key === key).label}：${t.checked ? '已开启目录扫描' : '已停止扫描新文件（已索引内容保留）'}`);
    }
    if (t.matches('[data-dir-toggle]')) {
      const s = sources.find(s => s.id === t.dataset.dirId);
      if (s) {
        s[t.dataset.dirToggle] = t.checked;
        renderMain(true, 'none');
        toast(`「${s.name}」设置已更新`);
      }
    }
  });

  document.addEventListener('input', e => {
    const t = e.target;
    if (t.id === 'commandInput') {
      commandFocusIndex = 0;
      renderCommandResults(t.value);
      return;
    }
    if (t.id === 'gridSizeRange' || t.id === 'settingsCardSize') {
      if (t.id === 'settingsCardSize') {
        state.cardMin = Number(t.value);
        renderMain(true, 'none');
      } else {
        const grid = $('.media-grid');
        if (grid) {
          const first = captureCardRects();
          state.cardMin = Number(t.value);
          grid.style.setProperty('--card-min', state.cardMin + 'px');
          $('#mainContent').style.setProperty('--card-min', state.cardMin + 'px');
          playCardFLIP(first, 220);
        }
      }
    }
    if (t.id === 'threadRange') { const el = $('#threadVal'); if (el) el.textContent = t.value; }
    if (t.id === 'fontLiveInput') {
      const st = $('.preview-font-stage');
      // 保持用户自定义输入实时显示
      if (st) t.style.fontFamily = t.style.fontFamily || '';
    }
    if (t.id === 'previewPlayProgress') state.playProgress = Number(t.value);
  });

  document.addEventListener('keydown', e => {
    const isInput = /INPUT|TEXTAREA|SELECT/.test(document.activeElement && document.activeElement.tagName);
    if (openSelectCtx) {
      if (e.key === 'Escape') { e.preventDefault(); closeSelectMenu(); return; }
      if (e.key === 'Tab') { closeSelectMenu(); return; }
    }
    if (document.activeElement && document.activeElement.classList && document.activeElement.classList.contains('rs-select-trigger')) return;
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); closeSelectMenu(); openSearch(); return; }
    if (e.key === 'Escape') {
      for (const id of ['actionOverlay', 'searchOverlay', 'previewOverlay', 'taskDrawer', 'filterDrawer']) {
        const el = document.getElementById(id);
        if (el && !el.classList.contains('hidden')) {
          if (el.dataset.closing !== '1') closeOverlayById(id);
          return;
        }
      }
      if (state.inspectorId) closeInspector();
      return;
    }
    if (document.activeElement && document.activeElement.id === 'commandInput') {
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        e.preventDefault();
        commandFocusIndex = (commandFocusIndex + (e.key === 'ArrowDown' ? 1 : -1) + Math.max(currentCommandResults.length, 1)) % Math.max(currentCommandResults.length, 1);
        renderCommandResults(document.activeElement.value, false);
        return;
      }
      if (e.key === 'Enter' && currentCommandResults[commandFocusIndex]) {
        const item = currentCommandResults[commandFocusIndex];
        closeOverlayById('searchOverlay');
        state.view = 'category'; state.category = item.cat; renderMain(false); openInspector(item.id); return;
      }
    }
    if (isInput) {
      if (e.key === 'Enter' && document.activeElement.id === 'inspectorTagInput') {
        addTagFromInput(state.inspectorId);
      }
      return;
    }
    if (state.previewId) {
      if (e.key === 'ArrowLeft') stepPreview(-1);
      if (e.key === 'ArrowRight') stepPreview(1);
      if (e.key === ' ') { e.preventDefault(); togglePlay(); updatePlayButtons(); }
    } else if (e.key === ' ' && state.inspectorId) {
      e.preventDefault(); openPreview(state.inspectorId);
    }
    if (e.key === 'Enter' && document.activeElement && document.activeElement.dataset.itemId) {
      openInspector(document.activeElement.dataset.itemId);
    }
    // 视图搜索框回车同步到筛选状态
    if (document.activeElement && document.activeElement.id === 'viewSearchInput' && e.key === 'Enter') {
      state.search = document.activeElement.value;
      renderMain(true, 'filter');
    }
  });

  // 视图搜索输入即时过滤（防抖）
  let searchDebounce = null;
  document.addEventListener('input', e => {
    if (e.target.id === 'viewSearchInput') {
      const val = e.target.value;
      clearTimeout(searchDebounce);
      searchDebounce = setTimeout(() => {
        state.search = val;
        const activeEl = document.activeElement;
        const pos = activeEl && activeEl.id === 'viewSearchInput' ? activeEl.selectionStart : null;
        renderMain(true, 'filter');
        const input = $('#viewSearchInput');
        if (input) { input.focus(); if (pos != null) input.setSelectionRange(pos, pos); }
      }, 220);
    }
  });

  document.addEventListener('dblclick', e => {
    const card = e.target.closest('.media-card, .media-row');
    if (card && card.dataset.itemId) openPreview(card.dataset.itemId);
  });

  $('#openSearch').addEventListener('click', () => openSearch());
  $('#quickScanBtn').addEventListener('click', () => startSimulatedScan());
  $('#openTaskDrawer').addEventListener('click', () => openTaskDrawer());
  $('#themeToggle').addEventListener('click', e => setThemeMode(state.theme === 'dark' ? 'light' : 'dark', { x: e.clientX, y: e.clientY }));

  function setThemeMode(mode, origin = {}) {
    if (mode !== 'dark' && mode !== 'light') return;
    const root = document.documentElement;
    if (state.theme === mode && root.getAttribute('data-theme') === mode) return;
    const btnRect = $('#themeToggle').getBoundingClientRect();
    const x = Number.isFinite(origin.x) && origin.x > 0 ? origin.x : btnRect.left + btnRect.width / 2;
    const y = Number.isFinite(origin.y) && origin.y > 0 ? origin.y : btnRect.top + btnRect.height / 2;
    const r = Math.ceil(Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y))) + 24;
    const applyTheme = () => {
      state.theme = mode;
      root.setAttribute('data-theme', mode);
      $('#themeIconUse').setAttribute('href', mode === 'dark' ? '#i-sun' : '#i-moon');
    };

    if (document.startViewTransition && !motionReduced()) {
      root.style.setProperty('--vt-x', `${x.toFixed(0)}px`);
      root.style.setProperty('--vt-y', `${y.toFixed(0)}px`);
      root.style.setProperty('--vt-r', `${r}px`);
      root.classList.add('theme-vt');
      try {
        const vt = document.startViewTransition(applyTheme);
        vt.finished.finally(() => { root.classList.remove('theme-vt'); }).catch(() => {});
      } catch (_) {
        root.classList.remove('theme-vt');
        applyTheme();
      }
    } else {
      root.classList.add('theme-css-fade');
      applyTheme();
      setTimeout(() => root.classList.remove('theme-css-fade'), 380);
    }
    playAnim($('#themeToggle'), [
      { transform: 'rotate(-65deg) scale(.78)', opacity: .55 },
      { transform: 'rotate(0deg) scale(1)', opacity: 1 }
    ], { duration: 360, easing: MOTION.spring });
  }

  // 支持通过 hash 直达特定设计页面，例如 index.html#cat-video、#settings-directories
  function applyHashView() {
    const h = location.hash.replace(/^#/, '');
    if (!h) return;
    if (h.startsWith('cat-') && CAT[h.slice(4)]) {
      navigate({ category: h.slice(4) });
    } else if (h.startsWith('settings-')) {
      state.settingsTab = h.slice('settings-'.length);
      navigate({ nav: 'settings' });
    } else if (['overview', 'all', 'recent', 'favorites', 'collections', 'duplicates', 'offline', 'settings'].includes(h)) {
      navigate({ nav: h });
    }
  }
  window.addEventListener('hashchange', applyHashView);
  applyHashView();

  // 初始化
  if (!$('#mainContent').innerHTML) renderMain(false);
  initNavGlider();
  syncNavGlider(false);
})();
