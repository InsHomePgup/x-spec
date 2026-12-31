# 系统架构（Architecture）

SpecLens 采用 **「契约优先、UI 设计稿与软件本体分离、适配器解耦后端」** 的分层 Monorepo 架构。

## 1. Monorepo 结构与单向依赖

```text
speclens/
├── packages/contracts/          # @speclens/contracts — 唯一数据契约真源
│   ├── src/types/               # HardwareProfile / Diagnostics / Benchmark / Vitals
│   ├── src/diagnostics/rules.ts # 纯函数异常体检规则引擎
│   ├── src/provider.ts          # HardwareProvider 接口定义
│   └── src/mocks/               # 3 台真实感模拟电脑 + MockHardwareProvider
├── design/
│   ├── DESIGN_SYSTEM.md         # 视觉令牌与布局规范
│   └── studio/                  # @speclens/design-studio — 独立可运行 UI 设计稿
└── apps/
    └── desktop/                 # @speclens/desktop — Tauri v2 软件本体骨架（Phase 2 接入）
```

依赖规则：

```mermaid
flowchart TD
    Contracts["packages/contracts (Pure TS Types, Rules, MockProvider)"]
    Design["design/studio (Vue 3 Interactive Mock Prototype)"]
    Desktop["apps/desktop (Tauri v2 Shell & UI)"]
    Rust["apps/desktop/src-tauri (Rust Collectors / Benchmark / Sensors)"]

    Design --> Contracts
    Desktop --> Contracts
    Desktop -. "IPC via TauriHardwareProvider (Phase 2+)" .-> Rust
```

- `design/studio` **永远不依赖** `@tauri-apps/*`，确保设计稿可在任意浏览器与 CI 环境独立预览、快速迭代。
- `apps/desktop` 在 Phase 2 复用经确认的 UI 组件与 `@speclens/contracts`，仅将注入的 `HardwareProvider` 从 `MockHardwareProvider` 切换为 `TauriHardwareProvider`。

## 2. `HardwareProvider` 适配器模式

UI 层只面向抽象接口编程，不关心数据来自 Mock 还是 Windows API：

- `getProfile(scenarioId?)`: 获取整机静态硬件配置快照
- `runDiagnostics(profile)`: 执行异常体检（复用纯函数规则或 Rust 侧规则）
- `runBenchmark(onProgress)`: 执行轻量快速跑分并推送阶段进度
- `sampleVitals(mode)`: 采集一帧实时传感器状态（遵循 `basic` / `deep` 权限模式）
- `startStressTick(elapsedSec, mode)`: 推进极速散热压测采样与降频判定
- `exportMarkdown(profile, health, benchmark?)`: 生成可分享的结构化 Markdown 报告

## 3. 优雅降级与部分失败模型

在陌生 Windows 电脑上，常出现权限受限、虚拟机缺少 SMBIOS、旧显示器无 EDID、笔记本无独立显卡等情况。因此后端与 UI 必须遵守：

1. **字段级容错**：单个硬件采集器失败不得阻断整机总览页面渲染。
2. **双层传感模式**：
   - `basic`（默认无驱动）：CPU 温度、CPU 封装功耗等需要 Ring-0 的字段返回 `null`，UI 平静显示 `需深度传感`。
   - `deep`（用户授权 PawnIO / 管理员权限）：完整展示 CPU/GPU 温度、功耗与散热降频判定。
3. **无残留便携设计**（Phase 2+）：
   - 默认零注册表写入、零常驻后台服务。
   - 跑分产生的临时磁盘读写文件采用 RAII Guard 在完成、取消或异常时强制删除。
