# X-Spec · 窗明几净

**简体中文** | [English](./README.en.md)

面向 Windows 台式机与笔记本的极简硬件透视与轻量快速跑分工具。

[![License: MIT](https://img.shields.io/badge/License-MIT-0284C7.svg)](./LICENSE)

> **当前阶段：Phase 2（纯原生 Rust + Slint Windows 桌面端已可用）**  
> 桌面端直接打包为无 WebView2 依赖的独立 `x-spec.exe`（默认内嵌 `requireAdministrator` UAC 清单）；同时保留独立 Vue 3 交互式 UI 设计稿用于视觉评审（参见 [AGENTS.md](./AGENTS.md)）。

## 命名寓意

- **X-Spec**：像 **X 光机**一样穿透机箱与外壳，客观、直白地看清一台陌生电脑的真实规格与硬件状态。
- **窗明几净**：既是面向 **Windows（窗）** 的工具，也代表它克制、纯净、不弹窗、不常驻后台的桌面体验。

## 核心特性

- **台式机 & 笔记本双端友好**：核心硬件（CPU / GPU / 内存 / 存储 / 显示器 / 主板与固件）一视同仁；底部卡片根据设备形态自适应呈现——笔记本显示「电池与供电 + 扩展与连接」，台式机显示「扩展槽位 + 网络与音频」。
- **客观呈现，不做说教打分**：移除传统管家类软件的“打分/告警横幅”，直接用清晰的数据事实呈现内存通道、标称与当前频率、PCIe 链路、SMART 寿命/通电时间、电池循环与扩展槽位，由你自主判断。
- **轻量快速跑分**：30 秒内完成 CPU / 内存 / 硬盘 / 基础 GPU 测试，给出可参考的物理指标与直观场景评级（日常办公 / 开发编译 / 4K 剪辑 / 1080P 游戏）。
- **实时与散热快测**：轻量 SVG 实时监控曲线（支持无驱动基础模式优雅降级）与 30 秒极速散热压测。
- **一键导出配置图**：支持深浅色配置名片 PNG 导出与 Markdown 文本复制。

## 仓库结构（UI 设计稿与软件本体分离）

```text
x-spec/
├── AGENTS.md                 # 工程约束、阶段门禁与 LLM 行为规范
├── docs/                     # 技术选型、架构、Windows API 方案与路线图
├── packages/
│   ├── contracts/            # 共享强类型契约、X-Score 算法与多场景 Mock 数据
│   └── ui/                   # 共享 Vue 3 组件库与语义样式令牌
├── design/
│   ├── DESIGN_SYSTEM.md      # 视觉与交互设计规范（颜色令牌、排版、布局）
│   └── studio/               # 独立可运行的交互式 UI 原型（Vue 3 + Tailwind v4）
└── apps/
    └── desktop/              # 纯原生 Rust + Slint Windows 桌面软件本体（零 WebView2）
```

## 快速开始

环境要求：Node.js `>= 24`、`pnpm >= 12`。

```bash
# 安装依赖
pnpm install

# 启动交互式 UI 设计稿（支持切换台式机/笔记本、视口尺寸、传感模式与深浅色）
pnpm dev:design

# 类型检查与构建（Web 设计稿）
pnpm typecheck
pnpm build

# 原生 Windows 桌面端构建（在 Windows MSVC 环境下于 apps/desktop/ 执行）
cargo build --release
```

## 文档导航

- [工程规范与 LLM 约束（AGENTS.md）](./AGENTS.md)
- [设计系统规范（DESIGN_SYSTEM.md）](./design/DESIGN_SYSTEM.md)
- [技术选型（docs/tech-stack.md）](./docs/tech-stack.md)
- [系统架构（docs/architecture.md）](./docs/architecture.md)
- [Windows 硬件采集与跑分方案（docs/windows-hardware-api.md）](./docs/windows-hardware-api.md)
- [X-Score v1 跑分算法规范（docs/benchmark-scoring.md）](./docs/benchmark-scoring.md)
- [路线图（docs/roadmap.md）](./docs/roadmap.md)

## 版本发布

仓库使用 [`release-it`](https://github.com/release-it/release-it) 与 `@release-it/conventional-changelog` 统一管理版本号、Tag 与 GitHub Release：

```bash
# 预览发布流程
pnpm release:dry

# 正式发布（仅限 main 分支且工作区干净）
pnpm release
```

## License

[MIT](./LICENSE) © 2026 InsHomePgup
