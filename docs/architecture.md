# 系统架构（Architecture）

**X-Spec（窗明几净）** 采用 **「设计稿与软件本体分离、契约驱动视觉规范、纯原生 Rust + Slint 独立交付」** 的仓库架构。

## 1. 仓库结构与依赖关系

```text
x-spec/
├── packages/
│   ├── contracts/               # @x-spec/contracts — TS 数据契约、X-Score 算法与 Mock 引擎
│   └── ui/                      # @x-spec/ui — 共享 Vue 3 UI 组件与语义样式令牌
├── design/
│   ├── DESIGN_SYSTEM.md         # 视觉令牌与布局规范唯一真源
│   └── studio/                  # @x-spec/design-studio — 独立可运行 UI 设计稿
└── apps/
    └── desktop/                 # 纯原生 Rust + Slint Windows 桌面应用（零 WebView2）
        ├── ui/                  # 模块化 .slint 界面（theme / components / pages / modals）
        ├── src/                 # 硬件采集、原生跑分、实时传感、曲线渲染、偏好与离屏验收
        └── assets/              # UAC 清单、.rc 资源与官方 4 套图标
```

依赖规则：

```mermaid
flowchart TD
    Contracts["packages/contracts (Pure TS Types, X-Score & MockProvider)"]
    UI["packages/ui (Shared Vue 3 Components & Tokens)"]
    Design["design/studio (Interactive Mock Prototype)"]
    Spec["design/DESIGN_SYSTEM.md (Design Spec)"]
    DesktopUI["apps/desktop/ui (Slint Native UI)"]
    DesktopRust["apps/desktop/src (Rust Collectors / Benchmark / Sensors)"]

    UI --> Contracts
    Design --> UI
    Design --> Contracts
    Spec -. "Tokens & Layout Alignment" .-> UI
    Spec -. "Tokens & Layout Alignment" .-> DesktopUI
    DesktopRust --> DesktopUI
```

- `design/studio` **永远不依赖**桌面运行时，确保设计稿可在任意浏览器与 CI 环境独立预览和运行 Playwright 验收。
- `apps/desktop` 为独立纯原生 Rust + Slint 可执行文件（`x-spec.exe`），复用 `DESIGN_SYSTEM.md` 规定的色彩令牌、4 套无紫色图标、`960×640` 最小零滚动布局及 **X-Score v1** 数学公式。

## 2. 桌面端模块分工（`apps/desktop`）

- `src/collectors/`：按设备域拆分的 Windows 硬件采集器（`system`、`cpu_gpu`、`memory`、`storage`、`display`、`peripherals`、`wmi_helpers`）
- `src/sensors/`：每秒实时 CPU 负载、主频与内存占用采样（缺失传感器返回 `None`）
- `src/benchmark.rs`：**X-Score v1** 原生基准测试（CPU 单/多线程、内存带宽估算、临时文件顺序磁盘读写及 RAII 自动清理）
- `src/chart.rs`：纯 Rust 抗锯齿折线 + 渐变面积图光栅化器
- `src/prefs.rs`：主题深浅色与 4 套图标偏好的轻量持久化（`%APPDATA%\X-Spec\prefs.ini`）
- `src/shots.rs`：基于 `MinimalSoftwareWindow` 的离屏无头渲染器，支持 `--dump-shots <dir>` 自动输出 7 张关键验收图
- `src/app_state.rs`：硬件画像与跑分结果到 Slint 视图模型的映射以及 Markdown 报告生成

## 3. 优雅降级与部分失败模型

在陌生 Windows 电脑（台式机或笔记本）上，常出现虚拟机缺少 SMBIOS、旧显示器无 EDID、台式机无电池、缺少温度传感等情况。因此后端与 UI 遵守：

1. **字段级容错**：单个硬件采集器失败不得阻断整机概览页面渲染。
2. **强制管理员启动（`requireAdministrator`）**：
   - 官方发布版 Windows `.exe` 内嵌 UAC `requireAdministrator` 清单，启动即具备完整 SMBIOS、NVMe SMART、Battery IOCTL 及后续系统工具扩展所需权限；UI 不暴露“基础/深度”手动开关。
   - 若某台设备或虚拟机本身缺失某项硬件传感器，对应字段仍优雅降级为 `None`（UI 平静显示 `--`）。
3. **设备形态自适应**：
   - 存在电池信息的笔记本展示「电池与供电 + 扩展与连接」；
   - 无电池的台式机展示「扩展槽位 + 网络与音频」。
4. **无残留便携设计**：
   - 默认零注册表写入、零常驻后台服务。
   - 跑分产生的临时磁盘读写文件采用 RAII Guard 在完成、取消或异常时强制删除。
