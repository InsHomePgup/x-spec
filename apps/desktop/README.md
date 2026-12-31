# X-Spec · 窗明几净 Desktop (`apps/desktop`)

纯原生 **Rust + Slint (`1.19.1`)** Windows 硬件透视与轻量快速跑分软件本体。

- **零 WebView2 / 零端口依赖**：单文件原生窗口，老 Win10 / LTSC / U 盘便携环境秒开。
- **强制管理员启动（`requireAdministrator`）**：通过 `assets/x-spec.manifest` 嵌入 UAC 提权清单。
- **离线视觉自检**：支持 `X_SPEC_NO_UAC=1` 编译调试版并运行 `--dump-shots <dir>` 离屏截取全部页面 PNG 核验排版。
