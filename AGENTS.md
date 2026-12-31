# AGENTS.md — SpecLens 工程约束与 LLM 行为规范

本文件是 **SpecLens** 仓库的强制性工程宪法。所有人类开发者与 AI/LLM 代理在规划、编码、重构、审查、构建和发布时，均须严格遵守以下规则。

---

## 1. 项目定位、阶段门禁与红线（Scope, Phase Gate & Non-Goals）

- **核心目标**：构建一个开源（MIT）、面向 **Windows** 的极简硬件查看、异常体检与轻量快速跑分工具，让用户在 **3 秒内摸清一台陌生电脑** 的真实规格、健康状况与性能定位。
- **技术栈**：Tauri v2（Rust 后端 + Vue 3 / TypeScript / Tailwind CSS v4 前端）。
- **Phase 1 门禁（当前生效）**：
  - 当前处于 **UI 设计稿与交互式 Mock 原型阶段**。
  - **在用户明确确认 UI 设计稿定稿并批准进入 Phase 2 之前，严禁在 `apps/desktop/src-tauri/` 中实现真实的 Windows 硬件采集、驱动调用、跑分或监控后端代码。**
  - `apps/desktop/` 在 Phase 1 仅保留可版本同步的工程骨架与模块占位说明。
- **明确不做的事（Non-Goals）**：
  - 不做游戏内 FPS 叠层、录屏、超频调参或显卡驱动安装器。
  - 不做“娱乐大师”式无意义百万跑分或常驻后台的垃圾清理/弹窗服务。
  - 不引入 Electron / Chromium 等重型运行时。
  - 不采用花哨的 RGB 霓虹灯效、拟物表盘或电竞风装饰。

---

## 2. Monorepo 单向依赖与模块边界

仓库严格分离 **共享契约**、**UI 设计稿** 与 **软件本体**，依赖方向必须保持单向：

```text
packages/contracts  (纯 TS 领域类型、HardwareProvider 契约、诊断规则、Mock 引擎)
       ▲
       ├── design/studio   (独立交互式 UI 设计稿：Vue 3 + Tailwind v4；零 Tauri 依赖)
       └── apps/desktop    (Tauri v2 软件本体：Phase 2 起接入 Rust 后端实现)

docs/               (ADR、架构说明、Windows API 方案与路线图)
design/DESIGN_SYSTEM.md (视觉与交互规范唯一真源)
```

### 2.1 硬性边界约束
- `packages/contracts/`：**禁止**导入 Vue、DOM、Node 内置模块或 `@tauri-apps/*`。必须是纯 TypeScript 逻辑与数据结构。
- `design/studio/`：**仅允许**依赖 `@speclens/contracts` 与前端 UI 生态；**严禁**导入 `@tauri-apps/*` 或 `apps/desktop/*`。
- `apps/desktop/`（Phase 2+）：前端视图组件**严禁**直接调用 `invoke()`，所有硬件/跑分/传感调用必须通过实现了 `HardwareProvider` 接口的适配器（如 `TauriHardwareProvider`）。
- 业务判断逻辑（如单通道内存检测、SSD 降速检测、电池损耗评级）必须放在纯函数模块（`packages/contracts/src/diagnostics/` 或 Phase 2 对应的 Rust 模块）中，禁止散落在 `.vue` 模板里。

---

## 3. 模块化与文件体积预算

为保持可维护性并防止 LLM 堆砌“上帝组件”或巨型单文件，严格执行以下体积预算：

| 文件类型 | 推荐目标 | 强制拆分阈值 |
| :--- | :--- | :--- |
| `.vue` 组件 / 视图 | `<= 250` 行 | `> 320` 行必须按职责拆分 |
| `.ts` 业务模块 / Composable | `<= 250` 行 | `> 320` 行必须按职责拆分 |
| `.rs` 业务模块（Phase 2+） | `<= 400` 行 | `> 500` 行必须按职责拆分 |
| `src-tauri/src/lib.rs` / `main.rs` | `<= 120` 行 | 仅作入口与模块装配 |

- 禁止在视图组件内直接编写定时器、数据生成或 I/O 逻辑，统一封装进 `composables/` 或 `HardwareProvider`。
- 禁止在代码中散落硬编码状态字符串（如 `"warning"`、`"basic"`）或重复魔法数字，统一引用 `@speclens/contracts` 的强类型联合与常量。

---

## 4. 审美与交互铁律

所有界面变更必须先对照 `design/DESIGN_SYSTEM.md`：

1. **视觉基准**：Linear / Raycast / macOS「关于本机」极简现代卡片风，支持浅色与深色双模式。
2. **配色克制**：低饱和中性灰底色 + 细腻 1px 发丝线边框 + 单一克制主色（Indigo）+ 语义告警色（Emerald 健康 / Amber 注意 / Rose 严重）。禁止彩虹渐变、大面积荧光发光和厚重阴影。
3. **数字排版强制规则**：所有频率、温度、功耗、百分比、跑分、容量、通电小时与时间戳**必须使用 `tabular-nums`**，防止实时刷新时数字抖动。
4. **优雅降级呈现**：当传感器处于无驱动基础模式（如缺少管理员权限或 PawnIO）时，不得展示虚假数值或报错崩溃，必须展示清晰的占位说明（如 `需深度传感`）。
5. **窗口基准**：默认窗口 `1080×720`，最小支持 `880×600`。所有页面在这两种尺寸下**不得出现横向滚动条、内容裁切或文字重叠**。
6. **文案约束**：简洁、直白、工程化中文；严禁出现“智能赋能”“炫酷”“电竞级”“现代感十足”等营销腔或 AI 说明腔。

---

## 5. 代码质量与 Windows 后端红线

### 5.1 TypeScript / Vue（全程生效）
- 启用 `strict: true`，**禁止**使用 `any`、`as any`、`@ts-ignore` 或关闭严格检查。
- 优先使用 `<script setup lang="ts">`，明确声明 `props` / `emits` 类型。
- 图表优先使用轻量原生 SVG（避免在原型与小工具中引入重型图表库造成包体积膨胀）。

### 5.2 Rust / Windows 后端（Phase 2+ 预埋铁律）
- 生产路径**禁止** `.unwrap()`、`.expect()`、`panic!()`、`todo!()`、`unimplemented!()`；统一使用 `thiserror` 定义错误并通过 `Result<T, E>` 向上返回。
- **部分失败不得拖垮全局**：单项采集器（如 EDID、SMART、电池）失败时仅将对应字段降级为不可用/原因提示，严禁阻断整机总览展示。
- **双层传感安全红线**：
  - **Layer 0（默认，无驱动）**：使用 `GetSystemFirmwareTable`、DXGI、EDID/SetupAPI、`DeviceIoControl`、Power/Battery API、`sysinfo`、`wmi`。
  - **Layer 1（可选，深度传感）**：显卡优先使用 NVML / ADL，CPU/主板温度仅在用户显式授权下使用带签名的 **PawnIO** 驱动方案。**严禁**捆绑已被 Windows Defender 拦截报毒的 `WinRing0`。
- **便携性与无残留**：临时测试文件（如硬盘测速文件）必须在退出与异常路径下强制清理；默认不写注册表、不装开机自启服务。

---

## 6. LLM 协作流程与完成定义（DoD）

1. **契约先行**：涉及数据结构或跨包接口改动时，先更新 `docs/` 或 `packages/contracts/`，再改 UI 或实现层。
2. **最小必要改动**：只修改与当前任务直接相关的文件；不要擅自重排无关代码或升级无关依赖。
3. **禁止捏造验证结果**：完成任何代码修改后，必须实际运行以下门禁并确认通过：
   - `pnpm typecheck`（零类型错误）
   - `pnpm build`（完整构建通过）
   - 如新增/修改 `.vue` / `.ts`，核查文件行数是否遵守第 3 节预算。
4. **提交与发布规范**：
   - 严格遵循 Conventional Commits（`feat:`、`fix:`、`perf:`、`refactor:`、`docs:`、`chore:`、`test:`）。
   - 版本号升级、CHANGELOG 与 GitHub Release 统一通过 `pnpm release`（`release-it`）执行，禁止手动零散改版本号。
   - **严禁提交**：`node_modules/`、`dist/`、`target/`、`*.exe`、`*.msi`、真实用户本机序列号/敏感日志或本地密钥文件。
