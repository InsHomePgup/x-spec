# 系统架构（Architecture）

**X-Spec（窗明几净）** 采用 **「契约优先、UI 设计稿与软件本体分离、适配器解耦后端」** 的分层 Monorepo 架构。

## 1. Monorepo 结构与单向依赖

```text
x-spec/
├── packages/contracts/          # @x-spec/contracts — 唯一数据契约真源
│   ├── src/types/               # HardwareProfile / Expansion / Benchmark / Vitals
│   ├── src/provider.ts          # HardwareProvider 接口定义
│   └── src/mocks/               # 3 台台式机/笔记本模拟场景 + MockHardwareProvider
├── design/
│   ├── DESIGN_SYSTEM.md         # 视觉令牌与布局规范
│   └── studio/                  # @x-spec/design-studio — 独立可运行 UI 设计稿
└── apps/
    └── desktop/                 # @x-spec/desktop — Tauri v2 软件本体骨架（Phase 2 接入）
```

依赖规则：

```mermaid
flowchart TD
    Contracts["packages/contracts (Pure TS Types & MockProvider)"]
    Design["design/studio (Vue 3 Interactive Mock Prototype)"]
    Desktop["apps/desktop (Tauri v2 Shell & UI)"]
    Rust["apps/desktop/src-tauri (Rust Collectors / Benchmark / Sensors)"]

    Design --> Contracts
    Desktop --> Contracts
    Desktop -. "IPC via TauriHardwareProvider (Phase 2+)" .-> Rust
```

- `design/studio` **永远不依赖** `@tauri-apps/*`，确保设计稿可在任意浏览器与 CI 环境独立预览、快速迭代。
- `apps/desktop` 在 Phase 2 复用经确认的 UI 组件与 `@x-spec/contracts`，仅将注入的 `HardwareProvider` 从 `MockHardwareProvider` 切换为 `TauriHardwareProvider`。

## 2. `HardwareProvider` 适配器模式

UI 层只面向抽象接口编程，不关心数据来自 Mock 还是 Windows API：

- `getProfile(scenarioId?)`: 获取整机静态硬件配置与扩展槽位快照
- `getBaselineBenchmark(profileId)`: 获取参考基准跑分结果
- `runBenchmark(profileId, onProgress)`: 执行轻量快速跑分并推送阶段进度
- `sampleVitals(profile, mode, tick, isStressing)`: 采集一帧实时传感器状态（遵循 `basic` / `deep` 权限模式）
- `evaluateStressSnapshot(profile, mode, elapsedSec, durationSec)`: 推进极速散热压测采样与降频结论
- `exportMarkdown(profile, benchmark?)`: 生成可分享的结构化 Markdown 硬件报告

## 3. 优雅降级与部分失败模型

在陌生 Windows 电脑（台式机或笔记本）上，常出现权限受限、虚拟机缺少 SMBIOS、旧显示器无 EDID、台式机无电池等情况。因此后端与 UI 遵守：

1. **字段级容错**：单个硬件采集器失败不得阻断整机概览页面渲染。
2. **强制管理员启动（`requireAdministrator`）**：
   - Windows `.exe` 内嵌 UAC `requireAdministrator` 清单，启动即具备完整 SMBIOS、NVMe SMART、Battery IOCTL 及后续系统工具扩展所需权限；UI 不再暴露“基础/深度”手动开关。
   - 若某台设备或虚拟机本身缺失某项硬件传感器，对应字段仍优雅降级为 `null`（UI 平静显示 `--`）。
3. **设备形态自适应**：
   - 存在电池信息的笔记本展示「电池与供电 + 扩展与连接」；
   - 无电池的台式机展示「扩展槽位 + 网络与音频」。
4. **无残留便携设计**（Phase 2+）：
   - 默认零注册表写入、零常驻后台服务。
   - 跑分产生的临时磁盘读写文件采用 RAII Guard 在完成、取消或异常时强制删除。
