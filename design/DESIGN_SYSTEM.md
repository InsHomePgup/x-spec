# X-Spec · 窗明几净 设计系统规范（DESIGN_SYSTEM.md）

本文件是 **X-Spec（窗明几净）** UI 设计的视觉与交互唯一真源，同时约束 `design/studio`（Vue 3 设计稿）与 `apps/desktop/ui`（原生 Slint 桌面端）。

## 1. 视觉气质关键词

- **冷静、精确、窗明几净**：参考 Linear、Raycast 与 macOS「关于本机」。
- **客观透明**：不做评分、不弹告警横幅；所有参数以事实方式平铺直叙。
- **发丝线优先**：依赖 `1px` 低对比边框与明度层级建立结构，避免厚重投影。
- **反游戏化**：禁止 RGB 霓虹灯效、发光边框、拟物汽车仪表盘。

## 2. 色彩令牌（Semantic Tokens）

### 浅色模式（Light）
| Token | 色值 | 用途 |
| :--- | :--- | :--- |
| `--xs-canvas` | `#EEF0F3` | Studio 画布外背景 |
| `--xs-bg` | `#F8F9FB` | 应用主背景 |
| `--xs-surface` | `#FFFFFF` | 卡片、表格、弹窗表面 |
| `--xs-surface-muted` | `#F2F4F7` | 分段导航槽、标签底色、悬停底 |
| `--xs-border` | `#E4E7EC` | 主发丝线边框 |
| `--xs-border-subtle` | `#EDF0F4` | 表格内部行分隔线 |
| `--xs-text` | `#101828` | 主文字（高对比） |
| `--xs-text-secondary` | `#475467` | 次要说明文字 |
| `--xs-text-muted` | `#667085` | 字段标签与元数据 |
| `--xs-accent` | `#0284C7` | 默认主色（青蓝 X 光，可在设置内切换 4 套方案） |
| `--xs-accent-soft` | `#F0F9FF` | 主色浅底高亮 |

### 深色模式（Dark）
| Token | 色值 | 用途 |
| :--- | :--- | :--- |
| `--xs-canvas` | `#060709` | Studio 画布外背景 |
| `--xs-bg` | `#0C0E12` | 应用主背景 |
| `--xs-surface` | `#13161C` | 卡片、表格、弹窗表面 |
| `--xs-surface-muted` | `#1B1F27` | 分段导航槽、标签底色、悬停底 |
| `--xs-border` | `#252A35` | 主发丝线边框 |
| `--xs-border-subtle` | `#1B2029` | 表格内部行分隔线 |
| `--xs-text` | `#F3F5F8` | 主文字 |
| `--xs-text-secondary` | `#A7B0BE` | 次要说明文字 |
| `--xs-text-muted` | `#757F90` | 字段标签与元数据 |
| `--xs-accent` | `#38BDF8` | 默认主色（青蓝 X 光，可在设置内切换 4 套方案） |
| `--xs-accent-soft` | `rgba(14, 165, 233, 0.14)` | 主色深底高亮 |

## 3. 排版规范

采用 **方案 A（内嵌轻量英数可变字体 + 中文系统回退）**，在陌生 Windows 电脑上零联网、仅约 **87 KB** 体积即可获得跨机器一致的精密仪器级排版：

- **UI 字体栈**：`"Inter", "MiSans", "HarmonyOS Sans SC", "PingFang SC", "Microsoft YaHei UI", "Microsoft YaHei", sans-serif`（仅内嵌 `inter-latin-wght-normal.woff2` ~48 KB，开启 `font-feature-settings: "cv02", "cv03", "cv04", "cv11"`）
- **等宽/参数字体栈（`.font-mono-num`）**：`"JetBrains Mono", "Maple Mono", "Cascadia Mono", ui-monospace, SFMono-Regular, Consolas, monospace`（仅内嵌 `jetbrains-mono-latin-wght-normal.woff2` ~39 KB，开启 `zero` 斜杠零，清晰区分 `0/O` 与 `1/I/l`）
- **强制 `tabular-nums`**：所有温度、频率、功耗、分数、带宽、通电小时、容量百分比必须启用 `font-variant-numeric: tabular-nums`。
- **圆角节奏**：窗口外壳 `14px`、主卡片 `12px`、内部子卡/按钮 `8px`、胶囊标签 `6px` / `9999px`。

## 4. 窗口与信息架构（台式机 & 笔记本双端友好）

- **默认窗口尺寸**：`1080 × 720`
- **最小窗口尺寸**：`960 × 640`（兼容 14" 1080P @ 150% Windows DPI 缩放，逻辑桌面约 `1280 × 720`）
- **一屏零滚动原则**：应用主区域（`1080×720` 下 `636px`、`960×640` 下 `556px` 可用高度）严格禁用滚动条，全部 4 个视图采用确定性多列桌面网格（不依赖 `lg:` 断点折行），在默认与最小尺寸下均完整呈现。
- **顶级导航**：顶部居中 4 项分段导航：
  1. **硬件概览（Overview）**：
     - 整机名片（设备形态标识 + 系统版本 + 运行时长 + 刷新按钮）
     - 固定 **6 格核心硬件 Bento**（CPU / GPU / 内存插槽图示 / 存储 SMART 与通电小时 / 显示器 / 主板与固件）
     - **形态自适应双列卡片**：笔记本呈现「电池与供电 + 扩展与连接」，台式机呈现「扩展槽位 + 网络与音频」
  2. **详细规格（Details）**：分类键值参数表（含「网络与扩展」及「电池」），支持一键复制。
  3. **快速跑分（Benchmark）**：综合分 + 5 阶段进度条 + 物理指标参考对比 + 4 大场景胜任度评级。
  4. **实时与散热（Vitals）**：管理员状态精简条 + 轻量 SVG 实时曲线（缺失传感器优雅显示 `--`）+ 30 秒极速散热压测。
- **全局动作**：右上角提供「导出配置图」（PNG 卡片导出 + Markdown 复制）、深浅色切换与 **「设置」齿轮图标**（外观模式、4 套内置应用图标与主色切换、权限与运行模式说明，偏好自动持久化）。

## 5. 内置 4 套官方图标与主色方案（`assets/icons/`）

| ID | 名称 | 浅色 / 深色主色 | 文件 |
| :--- | :--- | :--- | :--- |
| `xray-blue`（默认） | 青蓝 X 光 | `#0284C7` / `#38BDF8` | `assets/icons/x-spec-xray-blue.svg` |
| `graphite-lens` | 冷冽石墨 | `#1E293B` / `#E2E8F0` | `assets/icons/x-spec-graphite-lens.svg` |
| `silicon-teal` | 钛青芯片 | `#0F766E` / `#2DD4BF` | `assets/icons/x-spec-silicon-teal.svg` |
| `pure-mono` | 极简黑白 | `#18181B` / `#F4F4F5` | `assets/icons/x-spec-pure-mono.svg` |
