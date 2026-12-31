# 路线图（Roadmap）

## Phase 1 — 设计系统与交互式 Mock 原型（已完成）
- [x] 建立 pnpm Monorepo（分离 `design/studio` UI 设计稿与 `apps/desktop` 软件本体）
- [x] 确立品牌名 **X-Spec · 窗明几净**、4 套官方 SVG 图标与双语 README（中 / 英）
- [x] 确立 `AGENTS.md` 工程规范、LLM 行为约束与 `release-it` 发布配置
- [x] 移除说教式“体检/健康打分”，重构为台式机 & 笔记本双端友好的客观硬件透视界面
- [x] 内嵌 `Inter` + `JetBrains Mono` 轻量可变字体（~89 KB），确立 `960×640` 最小零滚动视口
- [x] 实现 **X-Score v1** 公开跑分算法与一键战绩分享
- [x] 确定强制管理员启动（`requireAdministrator`）策略并完成 Playwright 全视图 UI 验收

## Phase 2 — 纯原生 Rust + Slint 桌面端与 Layer 0 采集（核心已完成）
- [x] 抽离共享 `@x-spec/ui` 包，保留 `design/studio`（Mock）作为独立视觉基准
- [x] 弃用 Tauri/WebView2，切换为纯原生 **Rust + Slint（`1.19.1`）** 桌面应用，彻底消除 WebView2 依赖
- [x] 内嵌强制管理员启动清单（`requireAdministrator`）与 4 套官方图标（设置中实时切换并持久化）
- [x] 完成 `apps/desktop/src/` 模块化采集器（CPU / DXGI GPU / SMBIOS 内存 / Storage SMART / 显示器 / 主板与 BIOS / 电池 / 扩展与网卡）
- [x] 内置 `--dump-shots` 离屏截图验收并在真实 Windows 笔记本（Dell G15 5511）完成构建与单测验证
- [ ] 在真实 Windows 提权环境下完成首轮实机交互核验与显示器 EDID 型号增强

## Phase 3 — 30 秒轻量快速跑分
- [ ] 实现 CPU 单核/多核（`rayon`）、内存带宽/延迟、硬盘顺序与 4K 随机读写（临时文件 RAII 清理）
- [ ] 实现基础 GPU Compute 跑分与不可用环境安全降级
- [ ] 建立常见基准参考系与场景评级标定

## Phase 4 — 实时监控、极速散热压测与可选深度传感
- [ ] 接入 NVML（NVIDIA 温度/功耗/风扇）
- [ ] 评估并可选接入带签名的 PawnIO 驱动（不捆绑 WinRing0）
- [ ] 实现 30 秒散热压测与降频观察结论

## Phase 5 — 便携单文件发布与自动化 CI
- [ ] 配置 GitHub Actions Windows x64 构建流水线
- [ ] 产出免安装便携版 `.exe` 与标准安装包
- [ ] 通过 `release-it` 发布 `v1.0.0`
