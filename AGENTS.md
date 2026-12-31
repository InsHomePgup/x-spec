# AGENTS.md — X-Spec（窗明几净）工程约束与 LLM 行为规范

本文件是 **X-Spec（窗明几净）** 仓库的强制性工程宪法。所有人类开发者与 AI/LLM 代理在规划、编码、重构、审查、构建和发布时，均须严格遵守以下规则。

---

## 1. 项目定位、阶段门禁与红线（Scope, Phase Gate & Non-Goals）

- **核心目标**：构建一个开源（MIT）、面向 **Windows 台式机与笔记本双端** 的极简硬件透视与轻量快速跑分工具，像 X 光机一样冷静、客观、清晰地呈现一台陌生电脑的真实规格、扩展空间与性能水平。
- **品牌规范**：英文名 **`X-Spec`**，中文名 **`窗明几净`**。
- **技术栈**：
  - **软件本体（`apps/desktop`）**：纯原生 **Rust + Slint（`1.19.1`）**（零 WebView2 依赖、便携单文件、原生 Win32/WMI/DXGI/SMART 采集与基准跑分）。
  - **交互式 UI 设计稿（`design/studio`）**：Vue 3 / TypeScript / Tailwind CSS v4 + `@x-spec/ui`（独立于桌面端，用于视觉评审与 Playwright 无头验收）。
- **阶段状态（Phase 2 原生 Slint 桌面端已落地）**：
  - Phase 1（UI 设计稿与交互式 Mock 原型）已完成 Playwright 全视图与 `960×640` / `1080×720` 零滚动验收并定稿。
  - 当前为 **Phase 2：纯原生 Rust + Slint 桌面应用 + Windows 真实硬件采集后端**。
- **强制管理员启动（`requireAdministrator`）**：
  - 软件本体（Windows `.exe`）**必须内嵌 `requireAdministrator` UAC 清单**，启动即以管理员权限运行，以便完整读取 SMBIOS、NVMe SMART、Battery IOCTL 及支持后续系统工具能力扩展。
  - UI 不再提供“基础无驱动 / 深度传感”手动开关；若某台设备/虚拟机缺失某项硬件传感器，仍须优雅显示 `--` / `不支持`（**仍严禁**捆绑被 Windows Defender 拦截报毒的 `WinRing0`）。
- **明确不做的事（Non-Goals）**：
  - **不做“健康打分/告警横幅/管家式说教”**。所有硬件状态（单通道、实际/标称频率、PCIe 链路、硬盘寿命与通电小时、电池循环）只做客观、平静的事实呈现。
  - 不做游戏内 FPS 叠层、录屏、超频调参或显卡驱动安装器。
  - 不做“娱乐大师”式无意义百万跑分或常驻后台的清理/弹窗服务。
  - 不引入 Electron / Chromium 等重型运行时。
  - 不采用花哨的 RGB 霓虹灯效、拟物表盘或电竞风装饰。

---

## 2. Monorepo 单向依赖与模块边界

仓库严格分离 **共享契约**、**UI 设计稿** 与 **软件本体**，依赖方向必须保持单向：

```text
packages/contracts  (纯 TS 领域类型、HardwareProvider 契约、Mock 引擎)
       ▲
       ├── packages/ui     (共享 Vue 3 UI 组件库与语义样式令牌)
       └── design/studio   (独立交互式 UI 设计稿：Vue 3 + Tailwind v4；零桌面依赖)

apps/desktop        (纯原生 Rust + Slint Windows 桌面软件本体：零 WebView2)
docs/               (ADR、架构说明、Windows API 方案与路线图)
design/DESIGN_SYSTEM.md (视觉与交互规范唯一真源)
```

### 2.1 硬性边界约束
- `packages/contracts/`：**禁止**导入 Vue、DOM、Node 内置模块或桌面运行时依赖。必须是纯 TypeScript 逻辑与数据结构。
- `design/studio/`：**仅允许**依赖 `@x-spec/contracts`、`@x-spec/ui` 与前端 UI 生态；**严禁**依赖 `apps/desktop/*`。
- `apps/desktop/`：纯原生 Rust + Slint 工程（独立于 pnpm workspace），所有 UI 视图位于 `ui/*.slint`，硬件采集、跑分与传感逻辑位于 `src/`。

---

## 3. 模块化与文件体积预算

为保持可维护性并防止 LLM 堆砌“上帝组件”或巨型单文件，严格执行以下体积预算：

| 文件类型 | 推荐目标 | 强制拆分阈值 |
| :--- | :--- | :--- |
| `.vue` 组件 / 视图 | `<= 250` 行 | `> 320` 行必须按职责拆分 |
| `.ts` 业务模块 / Composable | `<= 250` 行 | `> 320` 行必须按职责拆分 |
| `.slint` 界面模块 | `<= 300` 行 | `> 350` 行必须按职责拆分 |
| `.rs` 业务模块 | `<= 400` 行 | `> 500` 行必须按职责拆分 |
| `apps/desktop/src/main.rs` | `<= 500` 行 | 仅作窗口装配、定时器与回调桥接 |

- 禁止在视图组件内直接编写定时器、数据生成或 I/O 逻辑，统一封装进 `composables/` 或 `HardwareProvider`。
- 禁止在代码中散落硬编码状态字符串或重复魔法数字，统一引用 `@x-spec/contracts` 的强类型联合与常量。

---

## 4. 审美、双端适配与交互铁律

所有界面变更必须先对照 `design/DESIGN_SYSTEM.md`：

1. **视觉基准**：Linear / Raycast / macOS「关于本机」极简现代卡片风，支持浅色与深色双模式。
2. **配色克制**：低饱和中性灰底色 + 细腻 1px 发丝线边框 + 可在设置中切换的 **4 套官方无紫色图标/主色方案**（`青蓝 X 光` 默认 / `冷冽石墨` / `钛青芯片` / `极简黑白`，源 SVG 位于 `assets/icons/`）。语义色仅用于必要的状态指示（如运行中/降温/基础模式降级），禁止大面积告警红黄堆砌、彩虹渐变、荧光发光和厚重阴影。
3. **双端一视同仁（Laptop & Desktop Parity）**：
   - 首屏固定呈现 **6 格核心硬件**：处理器、显卡、内存、存储、显示器、主板与固件。
   - 核心网格下方根据设备形态自适应展示双列补充卡片：笔记本为「电池与供电 + 扩展与连接」，台式机为「扩展槽位 + 网络与音频」。
4. **数字排版强制规则**：所有频率、温度、功耗、百分比、跑分、容量、通电小时与时间戳**必须使用 `tabular-nums`**，防止实时刷新时数字抖动。
5. **优雅降级呈现**：当传感器处于无驱动基础模式（如缺少管理员权限或 PawnIO）时，不得展示虚假数值或报错崩溃，必须展示清晰的占位说明（如 `需深度传感`）。
6. **窗口基准与一屏零滚动（Zero-Scroll）**：默认窗口 `1080×720`，最小支持 **`960×640`**（完整兼容 14" 1080P Windows 笔记本在 150% DPI 缩放下的可用区域）。桌面窗口内严禁使用易在 `960px` 下触发折行的响应式断点（如 `lg:`），统一使用确定性多列网格，确保默认与最小尺寸下均**一屏完整呈现、零滚动条、零裁切、零重叠**。
7. **文案约束**：简洁、直白、工程化中文；严禁出现营销腔或 AI 说明腔。

---

## 5. 代码质量与 Windows 后端红线

### 5.1 TypeScript / Vue（全程生效）
- 启用 `strict: true`，**禁止**使用 `any`、`as any`、`@ts-ignore` 或关闭严格检查。
- 优先使用 `<script setup lang="ts">`，明确声明 `props` / `emits` 类型。
- 图表优先使用轻量原生 SVG（避免在原型与小工具中引入重型图表库造成包体积膨胀）。

### 5.2 Rust / Windows 后端（Phase 2+ 预埋铁律）
- 生产路径**禁止** `.unwrap()`、`.expect()`、`panic!()`、`todo!()`、`unimplemented!()`；统一使用 `thiserror` 定义错误并通过 `Result<T, E>` 向上返回。
- **部分失败不得拖垮全局**：单项采集器（如 EDID、SMART、电池）失败时仅将对应字段降级为不可用/原因提示，严禁阻断整机概览展示。
- **双层传感与管理员安全红线**：
  - **默认强制管理员启动（`requireAdministrator`）**：通过 UAC 清单直接获取完整读取权限，覆盖 `GetSystemFirmwareTable`（SMBIOS）、DXGI、EDID/SetupAPI、`DeviceIoControl`（NVMe SMART）、Power/Battery API、`sysinfo`、`wmi`。
  - **显卡与可选深度传感**：显卡优先使用 NVML / ADL，CPU/主板温度仅在后续按需接入带签名的 **PawnIO** 驱动方案。**严禁**捆绑已被 Windows Defender 拦截报毒的 `WinRing0`。
- **便携性与无残留**：临时测试文件（如硬盘测速文件）必须在退出与异常路径下强制清理；默认不写注册表、不装开机自启服务。

---

## 6. LLM 协作流程与完成定义（DoD）

1. **契约先行**：涉及数据结构或跨包接口改动时，先更新 `docs/` 或 `packages/contracts/`，再改 UI 或实现层。
2. **最小必要改动**：只修改与当前任务直接相关的文件；不要擅自重排无关代码或升级无关依赖。
3. **禁止捏造验证结果**：完成任何代码修改后，必须实际运行以下门禁并确认通过：
   - `pnpm typecheck`（Web 设计稿零类型错误）
   - `pnpm build`（Web 设计稿完整构建通过）
   - `pnpm audit:ui`（Playwright 无头验收：零 console 报错、零溢出/滚动条、关键截图人工复核）
   - 修改 `apps/desktop/ui/*.slint` 或 `apps/desktop/src/*.rs` 后，必须重新构建并运行 `x-spec.exe --dump-shots <dir>` 逐张检查截图，官方发布版 `.exe` 必须不带 `X_SPEC_NO_UAC` 构建以保留 `requireAdministrator` 清单。
   - 如新增/修改 `.vue` / `.ts` / `.slint` / `.rs`，核查文件行数是否遵守第 3 节预算。
4. **提交与发布规范**：
   - 严格遵循 Conventional Commits（`feat:`、`fix:`、`perf:`、`refactor:`、`docs:`、`chore:`、`test:`）。
   - 版本号升级、CHANGELOG 与 GitHub Release 统一通过 `pnpm release`（`release-it`）执行，禁止手动零散改版本号。
   - **严禁提交**：`node_modules/`、`dist/`、`target/`、`*.exe`、`*.msi`、真实用户本机序列号/敏感日志或本地密钥文件。
