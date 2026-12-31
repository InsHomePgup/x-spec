# Windows 硬件采集、跑分与异常体检方案

> 本文记录 **Phase 2–4** 的 Rust 后端实现技术方案。Phase 1 期间不实现真实采集代码（详见 `AGENTS.md`）。

## 1. 分层硬件采集策略

### Layer 0 — 默认无驱动（普通权限或按需提权）

无需安装任何内核驱动，即可覆盖 90% 的「快速摸清陌生电脑」需求：

| 硬件维度 | Windows API / 来源 | 关键字段 | 备注 |
| :--- | :--- | :--- | :--- |
| CPU | CPUID + `GetLogicalProcessorInformationEx` + `sysinfo` | 型号、架构、物理/逻辑核心（含 P/E 核）、基础/加速频率、L2/L3 缓存 | 无需提权 |
| 显卡 | DXGI（`IDXGIFactory6` / `IDXGIAdapter3`）+ 注册表驱动版本 | 核显/独显型号、独立显存、PCIe 通道、驱动版本 | 区分集显与独显 |
| 内存 | SMBIOS Type 16/17（`GetSystemFirmwareTable('RSMB')`） | 总容量、代际（DDR4/5/LPDDR5X）、插槽占用、**单/双通道**、**额定 vs 实际频率（识别未开 XMP/EXPO）**、颗粒厂商 | 极高价值体检项 |
| 硬盘 | `DeviceIoControl`（`IOCTL_STORAGE_QUERY_PROPERTY` / NVMe Pass-Through） | 型号、容量、协议、**当前/最大 PCIe 链路**、**SMART 健康度**、**通电时间**、读写总量、温度 | 部分字段需管理员权限 |
| 显示器 | SetupAPI + EDID 解析 + `EnumDisplaySettingsExW` | 面板型号、物理尺寸、分辨率、当前/最大刷新率、位深 | 识别高刷屏是否误设 60Hz |
| 主板/BIOS | SMBIOS Type 1/2/0 | 厂商、型号、芯片组、BIOS 版本与日期、启动模式（UEFI/Secure Boot） | 无需驱动 |
| 电池 | `CallNtPowerInformation` + Battery IOCTL | 设计容量、当前满充容量、健康度百分比、循环次数 | 仅笔记本/带电池设备 |

### Layer 1 — 可选深度传感器（解决 Windows Defender 报毒问题）

- **历史陷阱**：开源社区过去普遍使用的 `WinRing0` 驱动已被 Windows Defender 标记为高危漏洞驱动（易触发拦截或蓝屏），**SpecLens 严禁捆绑 `WinRing0`**。
- **显卡传感器**：NVIDIA 优先通过 `nvml-wrapper` 读取温度/功耗/风扇转速；AMD 规划接入 ADLX。
- **CPU/主板传感器**：默认在无驱动模式下优雅降级为 `null`（UI 提示 `需深度传感`）；后续仅在用户显式同意时支持带数字签名的 **PawnIO** 驱动作为可选模块。

## 2. 30 秒轻量快速跑分设计

目标不是给出玄学大数字，而是 **15–30 秒内回答“这台机器大概什么水平”**：

| 阶段 | 测试内容 | 物理指标 | 时长预算 |
| :--- | :--- | :--- | :--- |
| `cpu-single` | 单线程加密哈希 + 整数/浮点混合算子 | 分数（基准归一化） | ~5s |
| `cpu-multi` | `rayon` 多线程并行压缩/矩阵运算 | 分数 + 多核倍率 | ~6s |
| `memory` | 顺序读写流拷贝 + 随机指针追踪延迟 | `GB/s` 与 `ns` | ~5s |
| `storage` | 自动清理的 512MB 临时文件顺序读写 + 4K 随机读写（Direct I/O） | `MB/s` 与 IOPS | ~7s |
| `gpu` | 轻量 WebGPU / Compute Shader 算力（不可用时安全降级跳过） | 算力分数 | ~5s |

结果映射为 4 类直观场景评级：`日常办公`、`开发编译`、`4K 剪辑`、`1080P 游戏`，对应 `充裕` / `流畅` / `胜任` / `吃力`。

## 3. 异常体检规则表（已实现于 `packages/contracts/src/diagnostics/rules.ts`）

| 规则 ID | 触发条件 | 级别 | 给用户的 actionable 建议 |
| :--- | :--- | :--- | :--- |
| `ram-single-channel` | 可插拔内存仅 1 条启用且存在空槽 | `warning` | 建议加装同规格内存组成双通道，显著提升核显与带宽表现 |
| `ram-xmp-disabled` | 实际频率低于标称频率 10% 以上（且非 LPDDR） | `warning` | 建议进入 BIOS 开启 XMP / EXPO 内存超频配置文件 |
| `storage-pcie-downgrade` | NVMe 实际 PCIe 通道宽度或代数低于硬件上限 | `warning` | 检查 M.2 插槽是否走芯片组共享通道或存在接触不良 |
| `storage-health-low` | SSD 健康度 `< 85%`（`< 70%` 升为 `critical`） | `warning` / `critical` | 提前备份重要数据，关注写入放大与剩余寿命 |
| `storage-high-poh` | 硬盘通电时间 `>= 3,500` 小时 | `info` / `warning` | 二手验机提示：该硬盘已有较长累计使用时间 |
| `battery-wear` | 电池健康度 `< 80%` 或循环 `>= 400` 次 | `warning` / `critical` | 笔记本续航将明显衰减，购机/二手验机需评估更换成本 |
| `display-low-hz` | 显示器当前刷新率低于最高支持刷新率 | `warning` | 在 Windows 显示设置中调回高刷新率 |
