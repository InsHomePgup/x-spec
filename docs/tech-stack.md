# 技术选型决策（Tech Stack & ADR）

本文记录 **X-Spec（窗明几净）** 在客户端框架、UI 设计稿工程、Rust 原生桌面栈与发布工具上的选型依据与权衡结论。

## 1. 客户端框架对比与演进

| 方案 | 界面表现力 | 硬件读取能力 | 产物体积与便携性 | 结论 |
| :--- | :--- | :--- | :--- | :--- |
| **Slint（`1.19.1`，纯 Rust 原生）** | **高**，矢量 Path 图标、发丝线卡片、深浅双色、4 套主色令牌、离屏软件渲染截图验收 | **强**，Rust 直调 Win32 / WMI / DXGI / SMART，原生多线程跑分 | **极优**（独立免安装单文件，**零 WebView2 依赖**） | **采用（最终桌面端）** |
| Tauri v2（Rust + Vue 3 + Tailwind v4） | 极高 | 强 | 优（依赖系统 WebView2） | 已废弃（调试/打包易受 `devUrl` / `custom-protocol` 及 WebView2 环境差异影响） |
| C# (.NET 8/9) + WinUI 3 / WPF | 高，原生 Fluent / Mica 风格 | 最强（可直接内嵌 `LibreHardwareMonitorLib`） | 中（自包含单文件约 30–60 MB） | 备选（偏微软原生生态） |
| Electron | 极高 | 需 Node 原生插件或子进程 | 差（100 MB+，违背轻量便携目标） | 拒绝 |

**决策要点**：X-Spec 的核心差异化在于「**客观透明的一屏硬件概览 + 台式机/笔记本双端友好 + 开箱即用的便携单文件**」。实测后团队决定将桌面本体切换为与 `peregrine-x` 同构的 **纯原生 Rust + Slint**，彻底消除 WebView2 依赖与“无法访问 localhost”类打包隐患；同时保留 `design/studio`（Vue 3 + Tailwind v4）作为高保真交互式设计稿与视觉基准。

## 2. UI 设计稿技术栈（`design/studio` & `packages/ui`）

| 领域 | 选型 | 理由 |
| :--- | :--- | :--- |
| 框架 | **Vue 3.5+（`<script setup lang="ts">`）** | 响应式模型清晰，组件拆分成本低，社区生态成熟 |
| 类型系统 | **TypeScript（`strict: true`）** | 契约强类型约束，降低 LLM 协作时的接口漂移风险 |
| 样式 | **Tailwind CSS v4（`@tailwindcss/vite`）** | 零 runtime 样式开销，配合语义 CSS Variables 实现深浅双色无缝切换 |
| 字体 | **`@fontsource-variable/inter` + `@fontsource-variable/jetbrains-mono`** | 仅打包 Latin 可变字体 WOFF2（约 89 KB 离线内嵌），中文回退系统字体 |
| 图标 | **`lucide-vue-next`** | 线性克制、统一描边粗细，契合 Linear / Raycast 极简美学 |
| 图表 | **自定义轻量原生 SVG Sparkline** | 实时监控仅需平滑折线与面积填充，避免引入重型图表库 |
| 配置卡片导出 | **`html-to-image`** | 纯前端将 DOM 配置卡片导出为高清 PNG |
| 构建与验收 | **Vite + Playwright** | 极速热更新，配合 `pnpm audit:ui` 自动验证零滚动与视觉一致性 |

## 3. 原生桌面端技术栈（`apps/desktop`）

| 职责 | 依赖 | 说明 |
| :--- | :--- | :--- |
| 原生 GUI | `slint = "1.19.1"` | 声明式 `.slint` 组件、矢量 `Path` 图标、深浅双色与 4 套品牌令牌；支持 `MinimalSoftwareWindow` 离屏截图（`--dump-shots`） |
| Windows 系统 API | `windows = "0.58"` | `GetSystemFirmwareTable`（SMBIOS）、DXGI、GDI 显示模式枚举、权限检测 |
| WMI 查询 | `wmi = "0.14"` | 内存条 SPD/插槽、主板/BIOS、存储与电池、网卡/音频补充信息 |
| 基础系统信息 | `sysinfo = "0.33"` | CPU 负载、主频、内存实时占用、运行时长兜底 |
| 实时曲线渲染 | 自研 RGBA 光栅化（`src/chart.rs`） | 抗锯齿折线与渐变面积填充，零重型绘图依赖 |
| 剪贴板 / 截图编码 | `arboard = "3"`、`png = "0.18"` | 一键复制型号/战绩/Markdown 与 `--dump-shots` PNG 输出 |
| UAC 清单与图标 | `embed-resource = "3.0"` | 默认内嵌 `requireAdministrator` 清单与官方 `.ico`（仅开发验收可通过 `X_SPEC_NO_UAC=1` 切换） |
| 错误与序列化 | `thiserror = "2"`、`serde`、`chrono = "0.4"` | 强类型错误与结构化报告，生产路径零 `unwrap()`/`expect()`/`panic!()` |

## 4. 版本与发布管理

- **包管理**：`pnpm` workspace 管理 TS/Vue 包（`packages/contracts`、`packages/ui`、`design/studio`）；`apps/desktop` 由独立 Cargo 管理。
- **发布工具**：**`release-it` + `@release-it/conventional-changelog`**
  - 通过 `.release-it.json` 统一约束在 `main` 分支且工作区干净时发版。
  - `after:bump` 钩子自动同步根 `package.json`、子包 `package.json`、`apps/desktop/Cargo.toml` 与 `apps/desktop/assets/x-spec.manifest` 版本号。
  - 自动根据 Conventional Commits 生成中文 `CHANGELOG.md`、打 Tag（`vX.Y.Z`）并创建 GitHub Release。
