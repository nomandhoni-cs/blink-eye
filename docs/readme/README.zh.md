<div align="center">

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/logo.png" alt="Blink Eye 图标" width="96" />

# Blink Eye

**面向 Windows、macOS 和 Linux 的开源护眼与休息提醒应用**

Blink Eye 是一款极简的护眼提醒应用，能在长时间使用屏幕时减轻数字视疲劳（digital eye strain），也可以当作休息提醒工具。它遵循 **20-20-20 法则（20-20-20 rule）**：每过 20 分钟，一个全屏倒计时会盖住你的屏幕，提醒你望向远处、眨眨眼、伸展一下身体。

<kbd>Ctrl+Space</kbd> 关闭屏保 · 连按两次 <kbd>Esc</kbd> 跳过休息 · 内置 38 种语言

<p>
  <strong>🌍 用其他语言阅读：</strong>
  <a href="../../README.md">English</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.bn.md">বাংলা</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.pt.md">Português</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ur.md">اردو</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <strong>简体中文</strong>
</p>

[![最新版本](https://img.shields.io/github/v/release/nomandhoni-cs/blink-eye?label=release&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases/latest)
[![下载量](https://img.shields.io/github/downloads/nomandhoni-cs/blink-eye/total?label=downloads&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases)
![平台](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)
[![许可证](https://img.shields.io/badge/license-GPL--3.0%20%2B%20commercial%20restrictions-blue)](../../LICENSE)
[![星标](https://img.shields.io/github/stars/nomandhoni-cs/blink-eye?color=fe4c55&logo=github)](https://github.com/nomandhoni-cs/blink-eye/stargazers)
[![贡献者](https://img.shields.io/github/contributors/nomandhoni-cs/blink-eye?color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/graphs/contributors)

<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-windows.zh.svg" alt="下载 Windows 版 Blink Eye" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-macos.zh.svg" alt="下载 macOS 版 Blink Eye" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-linux.zh.svg" alt="下载 Linux 版 Blink Eye" height="88"></a>

**[官网](https://blinkeye.app)** · **[下载](https://blinkeye.app/en/download)** · **[更新日志](https://blinkeye.app/en/changelog)** · **[参与贡献](../../CONTRIBUTING.md)** · **[捐赠](https://www.buymeacoffee.com/nomandhoni)**

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/banner-reminder-popup.gif" width="100%" alt="macOS 上的 Blink Eye 仪表盘，随后全屏休息提醒带着 20 秒倒计时弹出到正在进行的工作上方。" />

</div>

> [!NOTE]
> Blink Eye 免费且开源。一次性购买的 **Premium** 许可证可以解锁全部附加功能（完整主题收藏、屏保、使用时长统计、工作日设置、多显示器背景），同时直接支持一位独立开发者。详见[许可证](#-许可证)。

## ✨ 为什么选择 Blink Eye？

Blink Eye 是一款面向 Windows、macOS 和 Linux 的开源休息提醒应用。它按照你自己设定的计划，显示带有 20 秒倒计时的全屏休息（full-screen break），让眼睛得到真正的休息，而不是一条被忽略的通知。它基于 Tauri 构建，足够轻量，可以全天在后台运行。 它面向开发者、上班族、学生，以及所有长时间面对屏幕的人。

- **🫁 默认就是健康的休息。** 带有可见倒计时的全屏休息会按你的计划准时到来。正忙于任务？连按两次 <kbd>Esc</kbd> 跳过（在**严格模式**下禁用），还可以直接从休息界面锁定电脑。
- **🎨 契合心情的休息画面。** 挑选休息主题，撰写自定义提醒文案，为更长的休息加上动画屏保。
- **📊 看懂自己的屏幕习惯。** 仪表盘显示下次休息、每周休息报告、连续达成记录和使用时长（screen time）统计。
- **🧩 与生俱来，而非外挂。** 开机自启、多显示器背景、任务提醒、应用内更新，以及 38 种语言的界面。

## 📥 下载与安装

最新版本：**[v2.9.4](https://github.com/nomandhoni-cs/blink-eye/releases/tag/v2.9.4)**（2026 年 12 月）。下方链接固定到该版本；更新版本请查看 [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) 页面，或使用始终保持最新的 `winget` 安装。

| 平台 | 安装包 | 下载 |
| --- | --- | --- |
| **Windows** 10 / 11 (x64) | 安装程序（推荐） | [Blink.Eye_2.9.4_x64-setup.exe](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe) |
| | MSI 安装包 | [Blink.Eye_2.9.4_x64_en-US.msi](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64_en-US.msi) |
| **macOS** 11+ | Apple Silicon | [Blink.Eye_2.9.4_aarch64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg) |
| | Intel | [Blink.Eye_2.9.4_x64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64.dmg) |
| **Linux** x64 | AppImage（免安装） | [Blink.Eye_2.9.4_amd64.AppImage](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage) |
| | Debian / Ubuntu | [Blink.Eye_2.9.4_amd64.deb](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.deb) |
| | Fedora / RHEL / openSUSE | [Blink.Eye-2.9.4-1.x86_64.rpm](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye-2.9.4-1.x86_64.rpm) |

在 macOS 上，打开 `.dmg` 并把 **Blink Eye** 拖入「应用程序」文件夹。

**Windows 包管理器：**

```console
winget install NomanDhoni.BlinkEye
```

历史版本的安装包都可以在 [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) 页面找到。

## 🚀 功能

| | |
| --- | --- |
| 🔔 **可自定义的提醒计时器** | 按自己的节奏设置提醒间隔和休息时长。 |
| 🖼️ **休息主题** | 从纯色暗屏到动态渐变，带有主题背景的全屏休息。完整收藏属于 Premium。 |
| ⌨️ **Escape-to-skip** | 正忙时连按两次 <kbd>Esc</kbd> 跳过休息。参见 [Escape-to-skip](../escape-to-skip.md)。 |
| 🔒 **从休息界面锁屏** | 不离开休息界面即可锁定电脑（macOS、Windows、Linux）。参见 [Lock screen](../lock-screen.md)。 |
| 🖥️ **多显示器** | 在所有连接的显示器上同步显示休息背景（Premium）。 |
| 💼 **工作日设置** | 设定工作时段，提醒只在实际工作的时间出现（Premium）。 |
| 📊 **使用时长** | 每日、每周和累计的屏幕使用时间统计（Premium）。 |
| ✅ **任务提醒** | 维护待办清单，休息时提醒未完成的任务（Premium）。 |
| 🔇 **自定义声音** | 自由选择提醒音和休息结束音（Premium）。 |
| 🚀 **开机自启** | 登录时 Blink Eye 自动启动。 |
| 🌐 **38 种语言** | 界面提供从阿拉伯语到越南语的 38 种语言，并支持从右到左书写的文字。 |
| 🔄 **应用内更新** | 收到新版本通知，并在应用内直接更新。 |

### 契合心情的休息画面

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-themes.webp" width="100%" alt="Blink Eye 休息主题选择界面，包含 Default、Aurora、Free Sprit、Bouncy Balls 等背景样式。" />

| | | |
| --- | --- | --- |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-default.webp" width="100%" alt="使用 Default 主题的休息屏幕。" /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-aurora.webp" width="100%" alt="使用 Aurora 主题的休息屏幕。" /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-meteor.webp" width="100%" alt="使用 Shooting Meteor 主题的休息屏幕。" /> |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-freesprit.webp" width="100%" alt="使用 Free Sprit 主题的休息屏幕。" /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-galaxy.webp" width="100%" alt="使用 Galaxy 主题的休息屏幕。" /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-silk.webp" width="100%" alt="使用 Silk 主题的休息屏幕。" /> |

### 适合长休息的屏保

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/screen-savers.webp" width="100%" alt="Blink Eye 屏保画廊，包含 Aurora、Beam of Life、Shooting Meteor 等动画背景。" />

### 像一场微型度假的休息

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/break-screen.webp" width="100%" alt="一台笔记本电脑正在显示 Blink Eye 的全屏休息画面，背景是日落场景和眼睛形状的倒计时圆环。" />

## ⏱️ 20-20-20 法则（20-20-20 rule）

**20-20-20 法则**是减轻长时间盯屏幕造成的视疲劳的经验法则：每看屏幕 **20 分钟**，就应该休息 **20 秒**，把目光投向至少 **20 英尺（6 米）**以外的地方。Blink Eye 把这条法则自动化：按你选择的间隔提醒你，并在全屏界面为你倒计时休息。

| 益处 | Blink Eye 如何帮忙 |
| --- | --- |
| **减轻视疲劳** | 按计划进行的全屏休息，避免不间断用屏带来的眼睛疲劳。 |
| **预防干眼** | 望向远处让你眨眼更频繁，保持眼睛湿润。 |
| **提升专注力** | 短而规律的休息能降低长时间工作中的精神疲惫和倦怠。 |
| **提高生产力** | 连续达成记录和每周报告让健康习惯变成看得见的日常。 |
| **支持时间管理** | 工作日设置让提醒只出现在工作时段，休息落在它该在的地方。 |
| **适配你的节奏** | 间隔、时长、主题、声音全部可自定义，从番茄钟式冲刺到宽松的日程。 |

## ❓ 常见问题

<details>
<summary><b>Blink Eye 是什么？</b></summary>

Blink Eye 是一款面向 Windows、macOS 和 Linux 的免费开源护眼与休息提醒应用。它按你选择的间隔（默认为 20-20-20 rule）显示全屏倒计时，统计屏幕使用时间，并提醒你望向远处、眨眼和伸展。
</details>

<details>
<summary><b>Blink Eye 是休息提醒应用还是护眼应用？</b></summary>

两者都是。Blink Eye 是一款休息提醒应用：它按你设定的间隔安排全屏休息，和其他工作休息提醒工具一样。同时它在这个类别中的专长是护眼，每次休息都遵循 20-20-20 法则，并提醒你眨眼、重新聚焦。无论你搜索的是休息提醒还是护眼提醒，找到的都是同一个应用。
</details>

<details>
<summary><b>Blink Eye 免费吗？</b></summary>

免费。Blink Eye 以 GPLv3 及附加商业限制开源，休息提醒的核心功能永久免费。可选的一次性 Premium 许可证可解锁完整主题收藏、屏保、使用时长统计、工作日设置和多显示器背景等附加功能，同时也支持开发者。
</details>

<details>
<summary><b>什么是 20-20-20 法则？</b></summary>

每 20 分钟，把目光投向至少 20 英尺（约 6 米）外的地方，持续 20 秒。这是被广泛引用的缓解数字视疲劳的指导原则。Blink Eye 用按计划进行的全屏休息把它自动化。
</details>

<details>
<summary><b>支持哪些平台？</b></summary>

Windows 10 和 11（EXE 安装程序或 MSI 安装包）、macOS 11 及以上（Apple Silicon 和 Intel 的 DMG）、Linux（AppImage、DEB 和 RPM 安装包）。Windows 用户也可以用 <code>winget install NomanDhoni.BlinkEye</code> 安装。
</details>

<details>
<summary><b>如何修改提醒频率？</b></summary>

在仪表盘打开<b>提醒设置</b>，设置提醒间隔和休息时长。也可以在这里开启严格模式，它会移除休息期间的跳过按钮。
</details>

<details>
<summary><b>可以跳过休息吗？</b></summary>

可以，严格模式开启时除外。允许跳过时，在休息界面连按两次 <kbd>Esc</kbd> 即可回到工作。参见 [Escape-to-skip](../escape-to-skip.md)。
</details>

<details>
<summary><b>有我的语言吗？</b></summary>

应用界面内置 38 种语言，包括阿拉伯语、波斯语、乌尔都语、希伯来语等从右到左书写的语言。可在首次引导时选择，也可以稍后在设置中更改。本 README 已翻译成 16 种语言，列表见下一节。
</details>

## 🌍 用其他语言阅读

| 语言 | 文件 |
| --- | --- |
| English（英语） | [README.md](../../README.md) |
| العربية（阿拉伯语） | [README.ar.md](README.ar.md) |
| বাংলা（孟加拉语） | [README.bn.md](README.bn.md) |
| Deutsch（德语） | [README.de.md](README.de.md) |
| Español（西班牙语） | [README.es.md](README.es.md) |
| Français（法语） | [README.fr.md](README.fr.md) |
| हिन्दी（印地语） | [README.hi.md](README.hi.md) |
| Bahasa Indonesia（印尼语） | [README.id.md](README.id.md) |
| 日本語（日语） | [README.ja.md](README.ja.md) |
| 한국어（韩语） | [README.ko.md](README.ko.md) |
| Português（葡萄牙语） | [README.pt.md](README.pt.md) |
| Русский（俄语） | [README.ru.md](README.ru.md) |
| Türkçe（土耳其语） | [README.tr.md](README.tr.md) |
| اردو（乌尔都语） | [README.ur.md](README.ur.md) |
| Tiếng Việt（越南语） | [README.vi.md](README.vi.md) |
| 简体中文 | [README.zh.md](README.zh.md) |

应用本身支持 38 种语言。每种翻译都保留一个小型**技术术语表**（应用和平台名称、`winget`、`AppImage`、`20-20-20 rule`、键盘快捷键等）的原样，让命令保持可复制、术语保持可搜索。共用术语表位于 [docs/readme/GLOSSARY.md](GLOSSARY.md)。

发现可以改进的翻译，或者缺少你的语言？欢迎[提交 issue](https://github.com/nomandhoni-cs/blink-eye/issues) 或 pull request，翻译贡献尤其受欢迎。

## 🛠️ 从源码构建

Blink Eye 是一个 [Tauri](https://tauri.app) 应用：Web 前端加 Rust 后端。

### 前置要求

| 工具 | 用途 | 安装 |
| --- | --- | --- |
| **Bun** | JavaScript 包管理器和脚本 | [bun.sh](https://bun.sh) |
| **Rust**（stable，含 `cargo`） | 构建桌面后端 | [rustup.rs](https://rustup.rs) |

在 Linux 上构建还需要常规的 Tauri 系统包（`libwebkit2gtk-4.1-dev`、`libappindicator3-dev`、`librsvg2-dev` 等）。

### 以开发模式运行桌面应用

```console
git clone https://github.com/nomandhoni-cs/blink-eye.git
cd blink-eye
bun install
bun run tauri dev
```

### 构建生产环境安装包

```console
bun run tauri build
```

安装包输出到 `src-tauri/target/release/bundle/`。

### 参与网站开发

[blinkeye.app](https://blinkeye.app) 网站位于 [`website/`](../../website)，基于 Next.js、Tailwind CSS 和 next-intl 构建。

```console
cd website
bun install
bun run dev
```

## 🤝 参与贡献

欢迎贡献！欢迎[提交 issue](https://github.com/nomandhoni-cs/blink-eye/issues) 或发起 pull request。改进仪表盘、增强可定制性以及**添加或改进翻译**的贡献尤其受欢迎。

具体步骤请阅读 [CONTRIBUTING.md](../../CONTRIBUTING.md)。

## 📄 许可证

- 开源使用：**GNU General Public License v3 + 附加商业限制**。参见 [LICENSE](../../LICENSE)。
- 商业使用：**商业许可证**。联系 [Dhoni Labs](https://github.com/DhoniLabs)：[alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20Commercial%20License)，或阅读 [COMMERCIAL_LICENSE.txt](../../COMMERCIAL_LICENSE.txt)。

## 💬 联系与支持

咨询和支持请联系 [Dhoni Labs](https://github.com/DhoniLabs)：

- 邮箱：[alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20)
- Twitter：[@nomandhoni](https://twitter.com/nomandhoni/)

如果 Blink Eye 让你的眼睛更舒服，请考虑[请开发者喝杯咖啡](https://www.buymeacoffee.com/nomandhoni) ☕ 或购买 [Premium 许可证](https://blinkeye.app/en/pricing)。这是项目保持活跃与免费的动力。

<div align="center">
  <sub>由 <a href="https://github.com/DhoniLabs">Dhoni Labs</a> 和世界各地的贡献者用 ❤️ 打造。</sub>
</div>
