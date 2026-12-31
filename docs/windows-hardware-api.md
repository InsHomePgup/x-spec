# Windows 硬件采集与快速跑分方案

> 本文记录 **Phase 2–4** 的 Rust 后端实现技术方案。软件本体通过 Windows UAC 清单强制以 **管理员权限（`requireAdministrator`）** 启动。

## 1. 分层硬件采集策略

### Layer 0 — 管理员权限原生 API（无内核驱动）

软件启动时通过 `requireAdministrator` 获取完整权限，无需额外内核驱动即可准确读取一台陌生台式机或笔记本的硬件配置：

| 硬件维度 | Windows API / 来源 | 关键客观字段 | 备注 |
| :--- | :--- | :--- | :--- |
| CPU | CPUID + `GetLogicalProcessorInformationEx` + `sysinfo` | 型号、架构、物理/逻辑核心（含 P/E 核）、基础/加速频率、L2/L3 缓存 | 无需提权 |
| 显卡 | DXGI（`IDXGIFactory6` / `IDXGIAdapter3`）+ 注册表驱动版本 | 核显/独显型号、显存、位宽、PCIe 链路、驱动版本 | 区分集显与独显 |
| 内存 | SMBIOS Type 16/17（`GetSystemFirmwareTable('RSMB')`） | 总容量、代际（DDR4/5/LPDDR5X）、插槽占用、单/双通道、标称与实际频率、颗粒厂商 | 客观呈现是否板载/可扩展 |
| 硬盘 | `DeviceIoControl`（`IOCTL_STORAGE_QUERY_PROPERTY` / NVMe Pass-Through） | 型号、容量、协议、当前/最大 PCIe 链路、SMART 剩余寿命、通电小时、读写总量、温度 | 部分字段需管理员权限 |
| 显示器 | SetupAPI + EDID 解析 + `EnumDisplaySettingsExW` | 面板型号、物理尺寸、分辨率、当前/最高刷新率、色深、HDR | 客观呈现当前模式 |
| 主板/BIOS | SMBIOS Type 0/1/2 | 厂商、型号、芯片组、BIOS 版本与日期、引导模式、TPM | 无需驱动 |
| 电池（笔记本） | `CallNtPowerInformation` + Battery IOCTL | 设计容量、当前满充容量、健康度百分比、循环次数、供电状态 | 仅带电池设备展示 |
| 扩展与网络 | SMBIOS Type 9 + `GetAdaptersAddresses` + WASAPI/注册表 | 空余内存槽、空余 M.2/PCIe 槽、有线/无线网卡、音频编解码器 | 台式机与笔记本均适用 |

### 整机 / 主板标识判定（SMBIOS Type 1 vs Type 2）

用户加装内存或硬盘时最先需要查的是**精确型号**，Phase 2 后端须按以下规则生成 `SystemIdentity`：

- **笔记本 / 品牌整机**：优先读取 SMBIOS **Type 1**（`Manufacturer` + `ProductName` + `Version` + `SKUNumber`），例如 `Lenovo XiaoXin Pro 14 IAP7` / `82SJ`、`ThinkPad X1 Carbon Gen 12` / `21KCCTO1WW`，标记为 **`整机型号`**。
- **DIY 组装台式机**：若 Type 1 为空或命中常见 OEM 占位符（如 `"System Product Name"`、`"To be filled by O.E.M."`、`"Default string"`），自动提升 SMBIOS **Type 2**（`BaseBoardManufacturer` + `BaseBoardProduct`）为主标题，例如 `ASUS ROG STRIX X870-F GAMING WIFI`，并附带芯片组与插槽信息，标记为 **`主板型号`**。

### Layer 1 — 可选深度传感器（避免 Windows Defender 报毒）

- **历史陷阱**：开源社区过去普遍使用的 `WinRing0` 驱动已被 Windows Defender 标记为高危漏洞驱动（易触发拦截或蓝屏），**X-Spec 严禁捆绑 `WinRing0`**。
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

结果映射为 4 类直观场景评级：`日常办公`、`开发编译`、`4K 剪辑`、`1080P 游戏`，对应 `充裕` / `流畅` / `胜任` / `吃力`；总分与段位统一采用公开算法 [X-Score v1（benchmark-scoring.md）](./benchmark-scoring.md)。
