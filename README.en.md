# X-Spec · 窗明几净

[简体中文](./README.md) | **English**

A minimalist Windows hardware inspection and quick-benchmark tool built for both **laptops** and **desktops**.

[![License: MIT](https://img.shields.io/badge/License-MIT-0284C7.svg)](./LICENSE)

> **Current Phase: Phase 2 (Pure Native Rust + Slint Windows App)**  
> The desktop app builds to a standalone `x-spec.exe` with **zero WebView2 dependency** and embeds a mandatory `requireAdministrator` UAC manifest. The standalone Vue 3 Design Studio remains available for visual review (see [AGENTS.md](./AGENTS.md)).

## What's in the Name?

- **X-Spec**: Like an **X-ray machine** for PC specs—see straight through the chassis to inspect real, objective hardware facts in seconds.
- **窗明几净 (Chuāng Míng Jī Jìng)**: Literally *"bright windows and a spotless desk."* It plays on **Windows** while reflecting the app's philosophy: clean, calm, portable, and free of background bloat or pop-ups.

## Highlights

- **First-class Laptop & Desktop Parity**: Always shows the 6 core hardware pillars (CPU, GPU, Memory, Storage, Display, Motherboard & BIOS). A dedicated adaptive row beneath switches automatically based on form factor:
  - **Laptops**: Battery & Power + Upgradeability & Connectivity
  - **Desktops**: Expansion Slots (free DIMM / M.2 / PCIe) + Network & Audio
- **Objective Facts, No Gimmicky Scores**: No arbitrary "health scores" or nagging alert banners. Memory channel mode, rated vs. actual speed, PCIe link negotiation, SSD SMART wear / power-on hours, and battery cycle count are presented plainly so you decide what matters.
- **30-Second Quick Benchmark**: Lightweight CPU, memory bandwidth/latency, storage seq + 4K, and GPU compute evaluation mapped to practical workload tiers (Office, Dev/Compile, 4K Editing, 1080P Gaming).
- **Live Vitals & Quick Thermal Check**: Ultra-lightweight SVG sparklines (gracefully degrading when running driver-free) and a 30-second thermal stability test.
- **Shareable Spec Cards**: Export clean light/dark PNG hardware cards or copy structured Markdown reports in one click.

## Monorepo Structure

```text
x-spec/
├── AGENTS.md                 # Engineering rules, phase gates & LLM constraints
├── docs/                     # Tech stack ADR, architecture, Windows API plan & roadmap
├── packages/
│   ├── contracts/            # Pure TS domain types, X-Score algorithm & mock data
│   └── ui/                   # Shared Vue 3 UI components & semantic tokens
├── design/
│   ├── DESIGN_SYSTEM.md      # Visual tokens, typography & layout spec
│   └── studio/               # Standalone interactive UI mock studio (Vue 3 + Tailwind v4)
└── apps/
    └── desktop/              # Pure native Rust + Slint Windows app (zero WebView2)
```

## Quick Start

Requirements: Node.js `>= 24`, `pnpm >= 12`.

```bash
# Install dependencies
pnpm install

# Run the interactive UI Design Studio
pnpm dev:design

# Typecheck and build the Design Studio
pnpm typecheck
pnpm build

# Build the native Windows desktop app (Windows MSVC toolchain in apps/desktop/)
cargo build --release
```

## Documentation

- [Engineering Constitution (AGENTS.md)](./AGENTS.md)
- [Design System (DESIGN_SYSTEM.md)](./design/DESIGN_SYSTEM.md)
- [Tech Stack & ADRs (docs/tech-stack.md)](./docs/tech-stack.md)
- [Architecture (docs/architecture.md)](./docs/architecture.md)
- [Windows Hardware API & Benchmark Plan (docs/windows-hardware-api.md)](./docs/windows-hardware-api.md)
- [X-Score v1 Scoring Algorithm (docs/benchmark-scoring.md)](./docs/benchmark-scoring.md)
- [Roadmap (docs/roadmap.md)](./docs/roadmap.md)

## Releases

Versioning, tags, changelog generation, and GitHub Releases are managed with [`release-it`](https://github.com/release-it/release-it) and `@release-it/conventional-changelog`:

```bash
pnpm release:dry
pnpm release
```

## License

[MIT](./LICENSE) © 2026 InsHomePgup
