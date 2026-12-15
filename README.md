# RynthV

<p align="center">
  <img src="assets/branding/app-icon.png" alt="RynthV 图标" width="96" height="96">
</p>

使用 Rust 开发的歌声合成工作站，提供 Windows、Linux、Android 和浏览器的 egui 编辑器，以及桌面端可脚本化的 Headless CLI。

```sh
rynthv song.svp
rynthv -cli --help
rynthv --cli project info song.svp --json
rynthv -cli render song.svp --compute-backend cpu --output song.wav
```

在终端执行 `rynthv -cli` 可进入 REPL，自动化程序可以使用子命令或 `rynthv -cli --stdio`。
见 [CLI 制作指南](docs/cli.md)、[Linux Headless 构建与资源配置](docs/headless.md)、
[Agent 集成](docs/agent-integration.md) 和 [机器接口](docs/cli-schema.md)。

## 桌面编辑器

默认的 `rynthv` 桌面窗口整合了 [aosumi-rena/rynthv 的 dev 分支（27651ee）](https://github.com/aosumi-rena/rynthv/tree/27651eee0aaa49b8acbf34d354d94b41d2c45c2e)。桌面代码位于 `studio/`。Android、Web 和原有 `-cli` 使用 `src/` 的跨平台编辑和合成模块。

- 桌面可打开 SVP 113–204，保存 SVP 204。需要保留 Rocoflex 设置和高级词典模型时使用 RVP。另支持 IXP、TLP/TLPX、MIDI，以及通过内置转换器导入 VSQX、VPR、USTX、MusicXML 等格式。运行转换器需要在 PATH 中安装 Node.js 20 或更高版本。
- 新增 R1/R2 Standard、RinstX 乐器、合唱、声线预设、效果器和脚本。R1 渲染由 Rust 实现。R2 Standard 还需要在可执行文件旁提供 `std-resources/r2/f0.dnni`。声库及对应版本的发音数据由使用者提供。部分导出格式依赖 FFmpeg，Rocoflex 需另行配置。
- JavaScript 和 Lua 脚本分别使用 Rust 的 Boa 和 OmniLua 执行。脚本可以修改工程，请仅使用可信脚本。转换器的许可与依赖声明见 [LICENSE](assets/project-import-LICENSE) 和 [NOTICE](assets/project-import-NOTICE.md)，信号处理参考许可见 [ciglet](assets/ciglet-LICENSE)。
- 桌面设置保存在配置目录的 `studio-workspace.json`、`studio-preferences.json` 和 `studio-synthesis.json`。CLI 与桌面的声库路径和推理设备分别配置。桌面按模型调度 WebGPU，使用专用整数运算的模型保留 CPU 计算。在 **设置 → 渲染 → 模型推理** 可查看本次设备会话中实际完成的 GPU 提交和 CPU 算子记录。

桌面、CLI、Android 和 Web 共用 SVP 204 保存格式。CLI 可直接读取和编辑桌面导出的 SVP 204，打开 SVP 196 后也会按 204 保存。RVP 为桌面专用格式。桌面合成工具可通过 `cargo run --release --locked -p rynthv-studio --bin rynthv-studio-synth -- --help` 查看。

## 构建与运行

需要 Rust 1.99.0，版本由 `rust-toolchain.toml` 指定。

Windows 和 Linux 均支持原生 x86-64 与 ARM64 构建。GitHub Actions 的 Build 工作流为 Windows 提供 MSI 和 ZIP，为 Linux 提供 AppImage，每种架构独立打包。

### Windows

需要支持 DX12 的显卡。MSVC 目标为 `x86_64-pc-windows-msvc` 和 `aarch64-pc-windows-msvc`，需要为目标架构安装 MSVC 工具和含 `rc.exe` 的 Windows SDK。Windows x86-64 也可以使用 MSYS2 GNU 工具链，其 `windres` 需在 `PATH` 中。

GitHub Actions 生成的 MSI 和 ZIP 静态链接 Visual C++ 运行库。

```powershell
cargo build --release --locked --bins
```

### Linux

Linux 目标为 `x86_64-unknown-linux-gnu` 和 `aarch64-unknown-linux-gnu`，支持 X11 / Wayland，使用 Vulkan 或 OpenGL。Ubuntu 24.04 构建示例：

```sh
sudo apt install build-essential pkg-config libasound2-dev libwayland-dev libxkbcommon-dev \
  fontconfig fonts-noto-cjk libvulkan1 libegl1 libgl1 xdg-desktop-portal xdg-desktop-portal-gtk
cargo build --release --locked --bins
./target/release/rynthv
```

AppImage 在 Ubuntu 24.04 上构建。运行依赖系统的 glibc 和 `libgcc_s.so.1`。编辑器还需要图形驱动、`libasound.so.2`（Ubuntu 上为 `libasound2t64`）、ALSA 音频设备和桌面对应的 XDG 门户后端（KDE 使用 `xdg-desktop-portal-kde`）。可用 `--appimage-extract` 解包，CLI 位于解包目录中的 `usr/bin/rynthv-synth`。

### Android

需要 Android 8.0 或更新版本。ARM64 手机和平板下载 `arm64-v8a` APK，x86-64 设备下载 `x86_64` APK。
从 [GitHub Releases](https://github.com/HELPMEEADICE/rynthv/releases) 或 [Android 工作流](https://github.com/HELPMEEADICE/rynthv/actions/workflows/android.yml) 获取对应架构的 APK。
工程导入、触控编辑、声库、CPU 和 Vulkan 推理、签名与设备验证见 [Android 指南](docs/android.md)。

### Web

从 [GitHub Releases](https://github.com/HELPMEEADICE/rynthv/releases) 或 [WebAssembly 工作流](https://github.com/HELPMEEADICE/rynthv/actions/workflows/web.yml) 获取 `rynthv-web.zip`。解压到 HTTPS 静态站点即可使用，声库、工程和推理均留在浏览器本地。

默认构建需要支持 WASM SIMD128、JSPI、OPFS 和 WebGL 2 的现代浏览器。歌声预览和导出默认使用 CPU，在设置中选择 WebGPU 后才请求 Worker 中的 WebGPU 设备。构建、导入、部署和实机验证见 [Web 指南](docs/web.md)。

## 声库与配置

在桌面设置的声库路径页面或移动端的 **设置 → 歌声资源** 中，选择 **导入声库…** 可打开原生 SV1 AI 的 `.svpk` 或 Flat 的 `.sfpk`、`.sfpks`。在 **发音词典目录（clf-data）** 下选择 **导入词典压缩包…**，可直接导入 `clf-data.zip` 或 `clf-data.7z` 并启用词典。已有资源目录也可在设置中选择，CLI 的资源路径用 `rynthv -cli config set` 配置。
声库、词典和用户模型上下文由用户提供。

| 声库类型 | Windows | Linux | Android | Web |
| --- | --- | --- | --- | --- |
| 一代声库 | 支持 | 支持 | 复用同一引擎，待真机验证 | `.svpk`、`.sfpk`、`.sfpks` 导入，待浏览器验证 |
| 二代声库 | 需要导入模型上下文 | 需要导入模型上下文 | 导入便携上下文文件或手动输入，待真机验证 | 导入资源目录与便携模型上下文，待浏览器验证 |

Windows ARM64 和 Linux 可通过上下文文件或手动输入导入二代声库所需的模型上下文。直接从原编辑器的本机会话文件或在线进程导入需要 Windows x64 的 CPUID 身份格式。

配置目录：Windows 为 `%LOCALAPPDATA%/RynthV`，Linux 为 `$XDG_CONFIG_HOME/RynthV`（未设置时为 `$HOME/.config/RynthV`）。模型上下文在 Windows 保存在 `%APPDATA%/RynthV/context.json`，Linux 保存在上述配置目录的 `context.json`。

底层合成和诊断工具的用法可通过 `cargo run --release --locked --bin rynthv-synth -- --help` 查看。

CPU / WebGPU 推理设置和性能对比方法见 [原生 WebGPU 推理指南](docs/webgpu-inference.md)。

SynthV Flat 明文声库的导入、模型目录配置、原生合成和兼容范围见 [SynthV Flat 指南](docs/synthv-flat.md)。
