# SpecLens

面向 Windows 的极简硬件查看、异常体检与轻量快速跑分工具——**3 秒看懂一台陌生电脑**。

[![License: MIT](https://img.shields.io/badge/License-MIT-indigo.svg)](./LICENSE)

> **当前阶段：Phase 1（UI 设计稿与交互式 Mock 原型）**  
> 在界面与交互通过确认前，暂不进入 Windows 底层硬件采集与跑分后端开发（参见 [AGENTS.md](./AGENTS.md)）。

## 核心理念

- **一屏看清**：告别娱乐化高分和重度游戏监控噪音，打开即呈现核心规格与潜在隐患（单通道内存、未开 XMP/EXPO、SSD 降速 PCIe 通道、硬盘健康度/通电时间、电池损耗）。
- **轻量快测**：30 秒内完成 CPU / 内存 / 硬盘 / 基础 GPU 评估，并给出直观的场景胜任度评级（日常办公 / 开发编译 / 4K 剪辑 / 1080P 游戏）。
- **克制可靠**：现代极简卡片风格（深浅双色），支持一键导出配置卡片 PNG 或 Markdown 报告；软件本体规划为免安装便携式 Tauri v2 应用，不常驻后台。

## 仓库结构（UI 设计稿与软件本体分离）

```text
speclens/
├── AGENTS.md                 # 工程约束、阶段门禁与 LLM 行为规范
├── docs/                     # 技术选型、架构、Windows API 方案与路线图
├── packages/
│   └── contracts/            # 共享强类型契约、异常诊断规则与多场景 Mock 数据
├── design/
│   ├── DESIGN_SYSTEM.md      # 视觉与交互设计规范（颜色令牌、排版、布局）
│   └── studio/               # 独立可运行的交互式 UI 原型（Vue 3 + Tailwind v4）
└── apps/
    └── desktop/              # 软件本体骨架（Tauri v2 + Rust，Phase 2 接入）
```

## 快速开始

环境要求：Node.js `>= 24`、`pnpm >= 12`。

```bash
# 安装依赖
pnpm install

# 启动交互式 UI 设计稿（支持切换 3 台模拟电脑、视口尺寸、传感模式与深浅色）
pnpm dev:design

# 类型检查与构建
pnpm typecheck
pnpm build
```

## 文档导航

- [工程规范与 LLM 约束（AGENTS.md）](./AGENTS.md)
- [设计系统规范（DESIGN_SYSTEM.md）](./design/DESIGN_SYSTEM.md)
- [技术选型（docs/tech-stack.md）](./docs/tech-stack.md)
- [系统架构（docs/architecture.md）](./docs/architecture.md)
- [Windows 硬件采集与跑分方案（docs/windows-hardware-api.md）](./docs/windows-hardware-api.md)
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
