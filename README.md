<div align="center">
  <img src="arts/phi-tklogo.png" width="104" alt="Phi TK" />

  <h1>Phi TK</h1>

  <p>把自制的谱面渲染成可以分享的视频</p>

  <p>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-dea584?style=flat-square" />
    <img alt="Vulkan" src="https://img.shields.io/badge/Vulkan-1.3-ac162d?style=flat-square" />
    <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24c8db?style=flat-square" />
    <img alt="Vue 3" src="https://img.shields.io/badge/Vue-3-42b883?style=flat-square" />
    <img alt="License" src="https://img.shields.io/badge/license-GPL--3.0-3f51b5?style=flat-square" />
  </p>
</div>

> [!WARNING]
> **本项目目前处于开荒状态。** 仓库里的代码随时在改，Releases 当前严重滞后。想拿最新可用版本，请到 Action CI 下载最近一次构建产物。

![Phi TK 主界面](img.png)
---

## 特性

- **开箱即用的渲染向导** — 选谱面 → 配置谱面 → 调渲染参数 → 导出，四步一条线走完
- **Vulkan 1.3 API** — 更高的性能上限与更快的渲染速度
- **硬件加速编码** — Windows 上自动探测 NVENC / AMF；另带内置 Vulkan 编码器（支持 AV1），都不可用时回落到 FFmpeg，编码器、分辨率、帧率、码率、采样数（MSAA）与 FXAA 均可在界面调整
- **多卡渲染（实验性）** — 在任意 N 张支持 Vulkan H.264 或 HEVC 编码的显卡上并行编码单个谱面；可在“设置 → 多卡渲染”中排除显卡、指定主卡、限制显卡数量并调整调度、关键帧间隔与预检超时，架构与设置说明见 [docs/multi-gpu.md](docs/multi-gpu.md)
- **批量渲染** — 一次排入多个谱面共用同一套参数，用封面网格管理，渲染失败的卡片会灰化标出
- **任务队列** — 每个任务带实时帧率、进度与剩余时间估计，支持取消，并能直接查看日志、定位输出文件
- **RPE 支持** — 绑定 RPE 目录后可直接列出并渲染其中的谱面工程
- **历史记录** — 记住打开过的谱面（压缩包 `.zip` / `.pez` 或已解压文件夹），下次一键续上
- **Material 3 界面** — 基于 mdui 组件与自绘弹簧动效，支持明 / 暗 / 跟随系统主题、从自定义壁纸取色；界面内置英文、简体中文与繁体中文
## 环境要求

| | 要求 |
| --- | --- |
| Node.js | 18 或更高 |
| pnpm | 10 或更高（仓库锁定 `pnpm@10.18.3`） |
| Rust | stable，Tauri 2 需要 1.77.2 以上 |

**平台**

- **Windows 10 / 11** — 另需 WebView2 运行时（新系统自带）与 MSVC 构建工具。
- **Linux** — 需要 GTK / WebKitGTK 等系统库，Ubuntu 上一条命令装齐：

  ```bash
  sudo apt install libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev \
    librsvg2-dev libasound2-dev libssl-dev libswresample-dev libavfilter-dev \
    libavdevice-dev pkg-config vainfo
  ```

- **macOS** — 代码层面没有平台绑定，但尚未纳入 CI 构建，属于未验证状态。

**FFmpeg**

渲染依赖 FFmpeg。程序会先在自身可执行文件同目录找 `ffmpeg` / `ffmpeg.exe`，找不到再从 `PATH` 里找；两者都没有时会报 `FFmpeg not found`。自行准备一份放到 exe 旁边即可，无需写进系统环境变量。

## 快速开始

```bash
git clone https://github.com/Winamin/Phi-TK.git
cd Phi-TK
pnpm install
```

> [!IMPORTANT]
> **渲染内核不在本仓库内。** `src-tauri/Cargo.toml` 里的 `prpr` 与 `macroquad` 指向本地目录（如 `D:/Github/Phi-TK-render-lib/prpr`），需要先把 [Phi-TK-render-lib](https://github.com/Winamin/Phi-TK-render-lib) 与 prpr-macroquad 克隆到对应位置；也可以改用文件里注释掉的 git 依赖，代价是每次都要拉取上游。

启动开发模式（前端热更新 + Rust 侧自动重编）：

```bash
pnpm tauri dev
```

## 构建

```bash
pnpm tauri build
```

产物位置：

| 平台 | 路径 |
| --- | --- |
| Windows | `src-tauri/target/release/Phi-TK.exe`，安装包在 `target/release/bundle/msi/` 或 `bundle/nsis/` |
| Linux | `target/release/phi-tk`，安装包在 `bundle/deb/` 或 `bundle/appimage/` |

推送 `v*` 标签会触发 `.github/workflows/tauri.yaml`，在 Windows 与 Ubuntu 上自动打包发布。

## 目录结构

```
Phi-TK/
├── src/                       Vue 3 前端
│   ├── App.vue                应用外壳：侧边导航 + 路由出口
│   ├── RenderView.vue         渲染向导、历史谱面轮播
│   ├── BatchRenderView.vue    批量渲染
│   ├── TasksView.vue          任务队列
│   ├── RPEView.vue            RPE 谱面
│   ├── Setting.vue            设置（输出路径、壁纸、主题、多卡渲染）
│   ├── multiGpuSettings.ts    多卡渲染设置的读写、清洗与显卡选择逻辑
│   ├── components/            通用组件（配置面板、日志窗、预览等）
│   ├── styles/                SCSS：断点、动效曲线、交互状态层
│   └── router/                路由
├── src-tauri/                 Rust 后端
│   ├── src/lib.rs             Tauri 入口与命令注册
│   ├── src/render.rs          渲染管线与 FFmpeg 封装
│   ├── src/vulkan_*.rs        Vulkan 编码与回读
│   ├── src/task.rs            任务队列
│   ├── src/multi_gpu/         多卡并行渲染（设备策略、调度、协调器、worker，见 docs/multi-gpu.md）
│   └── assets/                内置资源（字体、音效、respack）
└── arts/                      文档图片
```

## 开发脚本

| 命令 | 说明 |
| --- | --- |
| `pnpm dev` | 只启动前端开发服务器（不含 Tauri 外壳） |
| `pnpm tauri dev` | 完整开发模式 |
| `pnpm build` | 类型检查 + 前端构建 |
| `pnpm build-only` | 只做前端构建 |
| `pnpm type-check` | `vue-tsc` 类型检查 |
| `pnpm lint` | ESLint 检查并自动修复 |
| `pnpm prettier` | 按仓库配置格式化 |
| `pnpm gen-springs` | 重新生成 CSS `linear()` 弹簧曲线 |

## 常见问题

**渲染没反应 / 提示 FFmpeg not found**
按上文准备 FFmpeg，确认 `ffmpeg -version` 能跑通。

**硬件加速选项打不开**
多为显卡驱动或编码器支持问题，关掉硬件加速走 FFmpeg 即可；日志里会写明实际选中的编码器。

**历史里的谱面变灰**
表示原文件被移动或删除了，右键可以把它从历史里清掉。

**界面语言不是中文**
首次启动时按系统语言在英文 / 简体 / 繁体之间选择，系统语言不在支持范围内则回落英文；目前还没有做界面内的语言切换开关。

## 许可证

[GPL-3.0](LICENSE)。

## 字体许可

界面内嵌的 HarmonyOS Sans 字体（Regular / Medium / Bold）版权归 Huawei Device Co., Ltd. 所有（© 2021），依 [HarmonyOS Sans Fonts License Agreement](src/assets/fonts/LICENSE.txt) 随本软件原样分发，未作任何修改。

## 致谢

渲染基于 [prpr](https://github.com/Winamin/Phi-TK-render-lib) 与 prpr-macroquad；界面使用 [mdui](https://www.mdui.org/) 的 Material Design 3 组件；外壳为 [Tauri](https://tauri.app/)，前端为 [Vue 3](https://vuejs.org/)。
