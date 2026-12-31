# 路线图（Roadmap）

## Phase 1 — 设计系统与交互式 Mock 原型（当前阶段）
- [x] 建立 pnpm Monorepo（分离 `design/studio` UI 设计稿与 `apps/desktop` 软件本体）
- [x] 确立 `AGENTS.md` 工程规范、LLM 行为约束与 `release-it` 发布配置
- [x] 编写 `docs/` 技术选型、架构、Windows API 方案与 `design/DESIGN_SYSTEM.md`
- [x] 实现 `packages/contracts` 强类型契约、异常体检规则引擎与 3 套模拟电脑数据
- [x] 构建可交互的 `design/studio`（总览体检 / 硬件详情 / 快速跑分 / 实时与散热 / 配置卡片导出）
- [ ] **阶段门禁**：由用户评审 UI 视觉、信息密度、交互细节并确认定稿

## Phase 2 — Tauri v2 桌面端接入与 Layer 0 无驱动采集
- [ ] 将确认后的 UI 迁移/挂载至 `apps/desktop`
- [ ] 实现 `TauriHardwareProvider` 与 `apps/desktop/src-tauri/src/collectors/`
- [ ] 接入 CPU / GPU（DXGI）/ 内存（SMBIOS）/ 硬盘（SMART/NVMe）/ 显示器（EDID）/ 电池 / 系统信息
- [ ] 复用/移植异常体检规则，在真实 Windows 机器完成首轮实测与容错打磨

## Phase 3 — 30 秒轻量快速跑分
- [ ] 实现 CPU 单核/多核（`rayon`）、内存带宽/延迟、硬盘顺序与 4K 随机读写（临时文件 RAII 清理）
- [ ] 实现基础 GPU Compute 跑分与不可用环境安全降级
- [ ] 建立常见基准参考系与场景评级标定

## Phase 4 — 实时监控、极速散热压测与可选深度传感
- [ ] 接入 NVML（NVIDIA 温度/功耗/风扇）
- [ ] 评估并可选接入带签名的 PawnIO 驱动（不捆绑 WinRing0）
- [ ] 实现 30 秒散热压测与降频检测报告

## Phase 5 — 便携单文件发布与自动化 CI
- [ ] 配置 GitHub Actions Windows x64 构建流水线
- [ ] 产出免安装便携版 `.exe` 与标准安装包
- [ ] 通过 `release-it` 发布 `v1.0.0`
