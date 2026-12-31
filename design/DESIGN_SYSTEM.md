# SpecLens 设计系统规范（DESIGN_SYSTEM.md）

本文件是 SpecLens UI 设计的视觉与交互唯一真源，面向 `design/studio` 及后续 `apps/desktop`。

## 1. 视觉气质关键词

- **冷静、精确、克制**：参考 Linear、Raycast 与 macOS「关于本机」。
- **发丝线优先**：依赖 `1px` 低对比边框与明度层级建立结构，避免厚重投影。
- **反游戏化**：禁止 RGB 霓虹灯效、发光边框、拟物汽车仪表盘和娱乐化大红大绿。

## 2. 色彩令牌（Semantic Tokens）

### 浅色模式（Light）
| Token | 色值 | 用途 |
| :--- | :--- | :--- |
| `--sl-canvas` | `#F4F5F7` | Studio 画布外背景 |
| `--sl-bg` | `#FAFAFB` | 应用主背景 |
| `--sl-surface` | `#FFFFFF` | 卡片、表格、弹窗表面 |
| `--sl-surface-muted` | `#F3F4F6` | 分段导航槽、标签底色、悬停底 |
| `--sl-border` | `#E5E7EB` | 主发丝线边框 |
| `--sl-border-subtle` | `#EEF0F3` | 表格内部行分隔线 |
| `--sl-text` | `#111827` | 主文字（高对比） |
| `--sl-text-secondary` | `#4B5563` | 次要说明文字 |
| `--sl-text-muted` | `#6B7280` | 字段标签与元数据 |
| `--sl-accent` | `#4F46E5` | 克制主色（Indigo 600） |
| `--sl-accent-soft` | `#EEF2FF` | 主色浅底高亮 |

### 深色模式（Dark）
| Token | 色值 | 用途 |
| :--- | :--- | :--- |
| `--sl-canvas` | `#09090B` | Studio 画布外背景 |
| `--sl-bg` | `#0C0D10` | 应用主背景 |
| `--sl-surface` | `#14161B` | 卡片、表格、弹窗表面 |
| `--sl-surface-muted` | `#1D2027` | 分段导航槽、标签底色、悬停底 |
| `--sl-border` | `#242832` | 主发丝线边框 |
| `--sl-border-subtle` | `#1D2027` | 表格内部行分隔线 |
| `--sl-text` | `#F3F4F6` | 主文字 |
| `--sl-text-secondary` | `#A1A7B3` | 次要说明文字 |
| `--sl-text-muted` | `#747C8B` | 字段标签与元数据 |
| `--sl-accent` | `#818CF8` | 克制主色（Indigo 400） |
| `--sl-accent-soft` | `#1E1B4B` | 主色深底高亮 |

### 语义状态色
- **健康 / 充裕（Emerald）**：Light `#059669` / Dark `#34D399`
- **注意 / 胜任（Amber）**：Light `#D97706` / Dark `#FBBF24`
- **严重 / 吃力（Rose）**：Light `#E11D48` / Dark `#FB7185`

## 3. 排版规范

- **UI 字体**：`-apple-system, BlinkMacSystemFont, "Segoe UI", "MiSans", "PingFang SC", "Microsoft YaHei", sans-serif`
- **等宽/参数字体**：`"Maple Mono", "JetBrains Mono", ui-monospace, SFMono-Regular, monospace`
- **强制 `tabular-nums`**：所有温度、频率、功耗、分数、带宽、通电小时、容量百分比必须启用 `font-variant-numeric: tabular-nums`。
- **圆角节奏**：
  - 窗口外壳：`14px`
  - 主卡片：`12px`
  - 内部子卡 / 输入 / 按钮：`8px`
  - 状态胶囊 / 标签：`6px` 或 `9999px`

## 4. 窗口与信息架构

- **默认窗口尺寸**：`1080 × 720`
- **最小窗口尺寸**：`880 × 600`（所有视图在此尺寸下零横向溢出）
- **顶级导航**：无冗余侧边栏，顶部居中 4 项分段导航：
  1. **总览体检（Overview）**：整机名片 + 健康评分 + 异常体检面板 + 6 格核心硬件 Bento 卡片（含内存插槽图示、SSD 健康条）。
  2. **硬件详情（Details）**：8 大硬件分类的键值参数表（支持单项/整组一键复制）、内存插槽明细卡、硬盘 SMART 明细卡。
  3. **快速跑分（Benchmark）**：综合分 + 5 阶段进度条 + 物理指标参考对比 + 4 大场景胜任度评级。
  4. **实时与散热（Vitals）**：传感模式指示（PawnIO 深度 vs 基础无驱动优雅降级）+ 轻量 SVG 实时曲线 + 30 秒极速散热压测与降频结论。
- **全局动作**：右上角提供「导出配置图」弹窗（实时预览 + PNG 下载 + Markdown 复制）与深浅色切换。

## 5. Design Studio 辅助栏（仅设计稿环境）

仅在 `design/studio` 中显示于窗口外壳上方，用于评审时快速切换：
- 模拟电脑场景：`高性能台式机` / `二手告警本` / `办公轻薄本`
- 预览视口：`1080×720` / `880×600` / `全屏`
- 传感模式：`深度传感 PawnIO` / `基础无驱动`
- 深浅主题切换
