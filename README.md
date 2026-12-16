# Snniip

**Snniip** 是一款面向 Windows 的原生超轻量截图工具——单文件仅 **~0.9 MB**，后台驻留内存低至 **0.07–0.13 MB**，融合 **Mac 微拟物质感、轻弹簧动效** 与 **Windows 11 原生圆角自适应**。

**Snniip** is an ultra-lightweight, native Windows screenshot utility (**~0.9 MB** single binary, **0.07–0.13 MB** idle background memory) crafted with a **Mac micro-skeuomorphic UI**, crisp spring animations, and **Windows 11 rounded-corner adaptation**.

[简体中文](#简体中文) · [English](#english)

---

## 简体中文

### 界面预览

| 首次使用欢迎页（浅色陶瓷 · 中文） | 首次使用欢迎页（深色玻璃 · English） |
| :---: | :---: |
| ![欢迎页浅色](docs/screenshots/welcome-zh-light.png) | ![欢迎页深色](docs/screenshots/welcome-en-dark.png) |

| 设置中心（浅色陶瓷 · 中文） | 设置中心（深色玻璃 · English） |
| :---: | :---: |
| ![设置页浅色](docs/screenshots/settings-zh-light.png) | ![设置页深色](docs/screenshots/settings-en-dark.png) |

| 自绘托盘右键菜单（浅色 / 深色） | 启动通知 Toast & 圆角标注重绘效果 |
| :---: | :---: |
| ![托盘菜单浅色](docs/screenshots/tray-menu-zh-light.png) ![托盘菜单深色](docs/screenshots/tray-menu-en-dark.png) | ![就绪通知浅色](docs/screenshots/toast-light.png)<br>![就绪通知深色](docs/screenshots/toast-dark.png)<br><br>![Win11圆角标注效果](docs/screenshots/annotated-capture.png) |

### 核心特性

- **极致轻量与零轮询后台**：采用进程隔离架构——常驻系统托盘的宿主进程完全不加载 D3D11 / DXGI / Direct2D 图形驱动，空闲私有工作集仅约 **0.13 MB**；截图遮罩、设置页与向导界面均以按需拉起的短生命周期硬件加速进程运行，用完即释放。
- **即按即截与即时反应**：按下全局快捷键（默认 `Alt + A`）瞬间抓屏并进入交互选区；支持 **11×11 像素放大镜** 与实时尺寸/圆角角标。
- **Windows 11 窗口圆角自适应**：自动识别鼠标悬停的桌面窗口，截图与导出时贴合 Win11 原生圆角并保留平滑抗锯齿透明边缘（可在设置中按需开关）。
- **Mac 微拟物双主题 & 中英双语**：支持 **浅色陶瓷** 与 **深色玻璃** 两种材质主题，以及 **简体中文 / English** 实时切换，配置保存在 `%APPDATA%\snniip\config.toml`。
- **实用标注与快捷工具栏**：提供矩形、椭圆、箭头、画笔、马赛克、序号标注与文字输入 7 种工具，支持细/中/粗三档线宽、6 色调色板与撤销/重做。
- **桌面贴图置顶（Pin）**：一键将截图悬浮置顶于桌面最前，支持鼠标滚轮缩放、左键拖拽移动、右键切换透明度（100% / 85% / 65%）、快速复制与另存为 PNG。
- **双格式剪贴板写入**：复制到剪贴板时同时写入透明通道 `PNG` 与兼容旧应用的 `CF_DIB` 格式，并支持开启「复制时自动归档保存」至默认目录（默认 `%USERPROFILE%\Pictures\Snniip`）。

### 实测基准（Release · Windows 11 · 1920×1200）

| 指标 | 实测结果 |
| --- | --- |
| Release 可执行文件体积 | `924.5 KB`（`0.90 MB`，单文件免安装） |
| 后台托盘空闲内存（Private Working Set） | `0.07 MB`（工作进程退出后稳定在 `0.13 MB`，仅 `33` 个系统模块） |
| 短生命周期 Worker（按需启动，关闭即释放） | Toast `5.74 MB` · 向导 `17.96 MB` · 设置 `18.00 MB` |
| 屏幕抓取耗时 | `18.72 ms` |
| Direct2D 覆盖层单帧渲染 | 平均 `0.462 ms`（最高 `0.949 ms`） |
| 自绘托盘菜单渲染 | 平均 `2.519 ms` |

### 内存占用可视化

![Snniip 内存占用可视化](docs/screenshots/memory-visualization.png)

```mermaid
flowchart LR
    Host["Tray Host 后台宿主\n0.07 - 0.13 MB · 33 个系统模块\n零 GPU 驱动常驻"] -->|快捷键 / 点击| Capture["--worker-capture\nD3D11 + Direct2D 截图遮罩"]
    Host -->|右键菜单| Settings["--worker-settings\n18.00 MB · 74 模块"]
    Host -->|首次启动| Welcome["--worker-welcome\n17.96 MB · 74 模块"]
    Host -->|状态通知| Toast["--worker-toast\n5.74 MB · 自动收起"]
    Capture -.->|"完成后退出 · 驱动内存 100% 回收"| Host
    Settings -.->|"关闭后退出 · 宿主回归 0.13 MB"| Host
    Welcome -.->|"完成后退出 · 宿主回归 0.13 MB"| Host
    Toast -.->|"消失后退出"| Host
```

### 快捷操作指南

#### 全局与托盘

- **默认截图快捷键**：`Alt + A`（可在首次使用向导或「设置」中自定义任意组合键）
- **左键点击 / 双击托盘图标**：立即开始截图
- **右键点击托盘图标**：打开微拟物右键菜单（立即截图、延迟 3 秒截图、打开保存目录、设置、开机自启动、退出）

#### 截图过程中

| 操作 / 快捷键 | 功能说明 |
| --- | --- |
| 移动鼠标 / 拖拽选区 | 自动识别窗口或自由框选区域 |
| `C`（选区确认前） | 复制当前放大镜中心像素的 `#RRGGBB` 颜色值 |
| 方向键 / `Shift + 方向键` | 分别以 `1 px` / `10 px` 微调选区位置 |
| `Ctrl + Z` / `Ctrl + Y` | 撤销 / 重做标注 |
| `Ctrl + T` | 将当前选区贴图置顶到桌面 |
| `Ctrl + S` | 另存为 PNG 文件 |
| `Enter` 或 `Ctrl + C` | 复制截图到剪贴板并完成 |
| `Esc` | 退出当前文字输入，或取消截图 |

#### 桌面贴图窗口

- **左键拖拽**：移动贴图位置
- **鼠标滚轮**：无级缩放贴图大小
- **右键点击**：复制到剪贴板、另存为 PNG、切换透明度（100% / 85% / 65%）、关闭贴图
- **`Esc`**：关闭当前贴图

### 使用方式与从源码构建

- **直接运行**：前往 GitHub Releases 下载本地打包发布的单文件 `snniip.exe`，双击即可运行。首次启动会自动弹出欢迎向导，可快速设置语言、截图快捷键、保存目录、外观主题及开机自启动。
- **从源码构建（需 Rust 工具链与 Windows 10/11）**：
  ```bash
  cargo build --release
  ```
  生成的可执行文件位于 `target/release/snniip.exe`。
- **端到端自检**：
  ```bash
  target/release/snniip.exe --e2e-verify artifacts/e2e
  ```

---

## English

### UI Showcase

| First-Run Setup (Light · 中文) | First-Run Setup (Dark · English) |
| :---: | :---: |
| ![Welcome Light](docs/screenshots/welcome-zh-light.png) | ![Welcome Dark](docs/screenshots/welcome-en-dark.png) |

| Settings (Light · 中文) | Settings (Dark · English) |
| :---: | :---: |
| ![Settings Light](docs/screenshots/settings-zh-light.png) | ![Settings Dark](docs/screenshots/settings-en-dark.png) |

| Custom Tray Menu (Light / Dark) | Toast Notification & Win11 Rounded Annotation Export |
| :---: | :---: |
| ![Tray Menu Light](docs/screenshots/tray-menu-zh-light.png) ![Tray Menu Dark](docs/screenshots/tray-menu-en-dark.png) | ![Toast Light](docs/screenshots/toast-light.png)<br>![Toast Dark](docs/screenshots/toast-dark.png)<br><br>![Annotated Win11 Capture](docs/screenshots/annotated-capture.png) |

### Key Highlights

- **Ultra-Light & Zero-Polling Background Footprint**: Built with a strict process-isolation architecture—the resident tray host never loads D3D11, DXGI, or Direct2D GPU drivers, keeping idle private working set around **0.13 MB**. Capture overlay, Settings, and First-Run Setup each launch in short-lived hardware-accelerated worker processes and exit cleanly when done.
- **Instant Capture & Snappy Response**: Press the global hotkey (default `Alt + A`) to freeze the desktop in milliseconds with a smooth spring selection box, an **11×11 pixel magnifier loupe**, and live pixel dimension/radius badges.
- **Windows 11 Rounded-Corner Adaptation**: Automatically detects desktop windows under the cursor and preserves anti-aliased Win11 rounded corners with transparent alpha edges (toggleable in Settings).
- **Mac Micro-Skeuomorphic UI & Bilingual Support**: Switch live between **Light** and **Dark** surfaces and **简体中文 / English** across the Welcome setup, Settings, tray menu, tooltips, dialogs, and toast notifications. Settings are stored in `%APPDATA%\snniip\config.toml`.
- **Focused Annotation Suite**: Rectangle, Ellipse, Arrow, Freehand Pen, Mosaic blur, Step counter badges, and Text annotations with 3 stroke weights, a 6-color palette, and Undo/Redo.
- **Always-on-Top Desktop Pin**: Float any capture above all windows; drag to move, scroll to zoom, right-click to adjust opacity (`100%` / `85%` / `65%`), copy, or save as PNG.
- **Dual-Format Clipboard Output**: Writes both alpha-preserving `PNG` and legacy-compatible `CF_DIB` simultaneously, with optional **Auto-Save on Copy** to your default folder (`%USERPROFILE%\Pictures\Snniip` by default).

### Measured Benchmarks (Release · Windows 11 · 1920×1200)

| Metric | Measured Result |
| --- | --- |
| Release Binary Size | `924.5 KB` (`0.90 MB`, single portable executable) |
| Idle Tray Host Memory (Private Working Set) | `0.07 MB` (`0.13 MB` after worker exit, `33` system modules) |
| Transient Workers (Spawned on Demand, Freed on Close) | Toast `5.74 MB` · Welcome `17.96 MB` · Settings `18.00 MB` |
| Full-Screen Capture Latency | `18.72 ms` |
| Direct2D Overlay Frame Render | `0.462 ms` avg (`0.949 ms` max) |
| Custom Tray Menu Render | `2.519 ms` avg |

### Memory Footprint Visualization

![Snniip Memory Visualization](docs/screenshots/memory-visualization.png)

```mermaid
flowchart LR
    Host["Persistent Tray Host\n0.07 - 0.13 MB · 33 System DLLs\nZero GPU Driver Resident"] -->|Hotkey / Click| Capture["--worker-capture\nD3D11 + Direct2D Overlay"]
    Host -->|Tray Menu| Settings["--worker-settings\n18.00 MB · 74 Modules"]
    Host -->|First Launch| Welcome["--worker-welcome\n17.96 MB · 74 Modules"]
    Host -->|Notifications| Toast["--worker-toast\n5.74 MB · Auto-dismiss"]
    Capture -.->|"Exits on finish · 100% GPU memory reclaimed"| Host
    Settings -.->|"Exits on close · Host returns to 0.13 MB"| Host
    Welcome -.->|"Exits on finish · Host returns to 0.13 MB"| Host
    Toast -.->|"Exits on dismiss"| Host
```

### Controls & Shortcuts

#### Global & System Tray

- **Default Global Shortcut**: `Alt + A` (customizable in First-Run Setup or Settings)
- **Left-click / Double-click Tray Icon**: Start capture immediately
- **Right-click Tray Icon**: Open custom tray menu (Capture Now, Capture in 3s, Open Save Folder, Settings, Launch at Startup, Quit Snniip)

#### During Capture

| Action / Shortcut | Description |
| --- | --- |
| Move cursor / Drag selection | Auto-detect windows or select a custom region |
| `C` (before selecting) | Copy `#RRGGBB` hex color under the magnifier crosshair |
| Arrow keys / `Shift + Arrow` | Nudge selection bounds by `1 px` / `10 px` |
| `Ctrl + Z` / `Ctrl + Y` | Undo / Redo annotation |
| `Ctrl + T` | Pin selection onto desktop |
| `Ctrl + S` | Save capture as PNG |
| `Enter` or `Ctrl + C` | Copy capture to clipboard and finish |
| `Esc` | Exit text input or cancel capture |

#### Pinned Window

- **Drag**: Reposition pinned image
- **Mouse Wheel**: Zoom in or out smoothly
- **Right-click**: Copy to Clipboard, Save as PNG, Opacity (`100%` / `85%` / `65%`), Close Pin
- **`Esc`**: Close the pinned window

### Usage & Building from Source

- **Run Directly**: Download the locally built `snniip.exe` from GitHub Releases and launch it. On first launch, the **First-Run Setup** wizard lets you pick your language, capture shortcut, default save folder, appearance, and startup preference.
- **Build from Source** (requires Rust toolchain on Windows 10/11):
  ```bash
  cargo build --release
  ```
  The compiled binary will be output to `target/release/snniip.exe`.
- **Run End-to-End Verification**:
  ```bash
  target/release/snniip.exe --e2e-verify artifacts/e2e
  ```
