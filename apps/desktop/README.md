# SpecLens Desktop (`apps/desktop`)

本目录为 **SpecLens 软件本体** 的 Tauri v2 + Rust 工程骨架。

> **Phase 1 门禁说明**  
> 当前仓库处于 **UI 设计稿确认阶段**（见根目录 [AGENTS.md](../../AGENTS.md)）。在 `design/studio/` 的界面与交互获得确认前，此处不实现真实的 Windows 硬件采集、驱动调用或跑分后端代码。

## Phase 2 规划模块边界

```text
src-tauri/src/
├── main.rs            # 应用入口（仅调用 lib::run）
├── lib.rs             # Tauri Builder 与命令装配（<= 120 行）
├── collectors/        # Layer 0 无驱动采集器（CPU / GPU / SMBIOS / SMART / EDID / Battery）
├── diagnostics/       # 异常体检规则（与 @speclens/contracts 保持一致）
├── benchmark/         # 30s 轻量快速跑分引擎（rayon / 内存 / 磁盘临时文件 RAII 清理）
├── sensors/           # NVML / 可选 PawnIO 深度传感器（严禁捆绑 WinRing0）
└── commands/          # Tauri IPC 命令层，对接前端 TauriHardwareProvider
```
