# 技术选型决策（Tech Stack & ADR）

本文记录 **X-Spec（窗明几净）** 在客户端框架、前端工程、Rust 后端生态与发布工具上的选型依据与权衡结论。

## 1. 客户端框架对比

| 方案 | 界面表现力 | 硬件读取能力 | 产物体积与便携性 | 结论 |
| :--- | :--- | :--- | :--- | :--- |
| **Tauri v2（Rust + Vue 3 + Tailwind v4）** | **极高**，可精细控制字体、发丝线、动效、深浅色与配置图导出 | **强**，Rust 直调 Win32 / DXGI / SMBIOS / NVML，原生多线程跑分 | **优**（约 6–10 MB，复用 Win10/11 系统 WebView2） | **采用** |
| C# (.NET 8/9) + WinUI 3 / WPF | 高，原生 Fluent / Mica 风格 | 最强（可直接内嵌 `LibreHardwareMonitorLib`） | 中（自包含单文件约 30–60 MB） | 备选（偏微软原生生态） |
| Slint（纯 Rust） | 中高，轻量原生渲染 | 强 | 极优 | 不采用（复杂配置图导出与现代卡片排版迭代成本较高） |
| Electron | 极高 | 需 Node 原生插件或子进程 | 差（100 MB+，违背轻量便携目标） | 拒绝 |

**决策要点**：X-Spec 的核心差异化在于「**客观透明的一屏硬件概览 + 台式机/笔记本双端友好 + 便携无残留**」。Tauri v2 在颜值上限、单文件体积、原生跑分算力以及「UI 设计稿先于后端开发」的迭代效率上达到最优平衡。

## 2. 前端技术栈（`design/studio` & 未来 `apps/desktop`）

| 领域 | 选型 | 理由 |
| :--- | :--- | :--- |
| 框架 | **Vue 3.5+（`<script setup lang="ts">`）** | 响应式模型清晰，组件拆分成本低，社区生态成熟 |
| 类型系统 | **TypeScript（`strict: true`）** | 前后端契约强类型约束，降低 LLM 协作时的接口漂移风险 |
| 样式 | **Tailwind CSS v4（`@tailwindcss/vite`）** | 零 runtime 样式开销，配合语义 CSS Variables 实现深浅双色无缝切换 |
| 字体 | **`@fontsource-variable/inter` + `@fontsource-variable/jetbrains-mono`** | 仅打包 Latin 可变字体 WOFF2（约 87 KB 离线内嵌），中文回退系统字体，兼顾跨机颜值与便携体积 |
| 图标 | **`lucide-vue-next`** | 线性克制、统一描边粗细，契合 Linear / Raycast 极简美学 |
| 图表 | **自定义轻量原生 SVG Sparkline** | 实时监控仅需平滑折线与面积填充，避免引入数百 KB 的重型图表库 |
| 配置卡片导出 | **`html-to-image`** | 纯前端将 DOM 配置卡片导出为高清 PNG，与界面样式 100% 一致 |
| 构建工具 | **Vite** | 极速热更新，设计稿原型与桌面端可复用同一套构建配置 |

## 3. 后端技术栈规划（Phase 2+ `apps/desktop/src-tauri`）

| 职责 | 计划依赖 | 说明 |
| :--- | :--- | :--- |
| 桌面运行时 | `tauri` v2 | IPC 命令、窗口管理、资源打包 |
| Windows 系统 API | `windows`（官方 crate） | `GetSystemFirmwareTable`（SMBIOS）、DXGI、SetupAPI/EDID、`DeviceIoControl`、Power/Battery API |
| 基础系统信息 | `sysinfo` | 跨字段兜底：OS、内存占用、CPU 型号与负载 |
| WMI 补充查询 | `wmi` | 仅作特定字段（如 BIOS / 主板 / 网卡补充项）回退 |
| NVIDIA 显卡传感 | `nvml-wrapper` | 无需 Ring-0 驱动即可读取 NVIDIA 温度、功耗、显存与风扇转速 |
| 并发跑分 | `rayon` | 原生多线程 CPU 算力基准测试 |
| 错误与序列化 | `thiserror`、`serde`、`serde_json` | 强类型 IPC 与可定位错误传递 |

## 4. 版本与发布管理

- **包管理**：`pnpm` workspace（单一 lockfile，清晰隔离 `packages/contracts`、`design/studio`、`apps/desktop`）。
- **发布工具**：**`release-it` + `@release-it/conventional-changelog`**
  - 通过 `.release-it.json` 统一约束在 `main` 分支且工作区干净时发版。
  - `after:bump` 钩子自动同步根 `package.json`、各子包 `package.json`、`tauri.conf.json` 与 `Cargo.toml` 版本号。
  - 自动根据 Conventional Commits 生成中文 `CHANGELOG.md`、打 Tag（`vX.Y.Z`）并创建 GitHub Release。
