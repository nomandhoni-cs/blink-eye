<div align="center">

<img src="docs/readme/img/logo.png" alt="Blink Eye logo" width="96" />

# Blink Eye

**The open-source eye care and break reminder app for Windows, macOS, and Linux**

Blink Eye is a minimalist eye care reminder app that reduces eye strain during long screen sessions and doubles as a break time reminder. It follows the **20-20-20 rule**: every 20 minutes it covers your screen with a full-screen break countdown so you look away, blink, and stretch.

<kbd>Ctrl+Space</kbd> closes a screen saver · <kbd>Esc</kbd> ×2 skips a break · 38 languages built in

<p>
  <strong>🌍 Read me in:</strong>
  <a href="#-read-me-in-your-language">English</a> ·
  <a href="docs/readme/README.ar.md">العربية</a> ·
  <a href="docs/readme/README.bn.md">বাংলা</a> ·
  <a href="docs/readme/README.de.md">Deutsch</a> ·
  <a href="docs/readme/README.es.md">Español</a> ·
  <a href="docs/readme/README.fr.md">Français</a> ·
  <a href="docs/readme/README.hi.md">हिन्दी</a> ·
  <a href="docs/readme/README.id.md">Bahasa Indonesia</a> ·
  <a href="docs/readme/README.ja.md">日本語</a> ·
  <a href="docs/readme/README.ko.md">한국어</a> ·
  <a href="docs/readme/README.pt.md">Português</a> ·
  <a href="docs/readme/README.ru.md">Русский</a> ·
  <a href="docs/readme/README.tr.md">Türkçe</a> ·
  <a href="docs/readme/README.ur.md">اردو</a> ·
  <a href="docs/readme/README.vi.md">Tiếng Việt</a> ·
  <a href="docs/readme/README.zh.md">简体中文</a>
</p>

[![Latest release](https://img.shields.io/github/v/release/nomandhoni-cs/blink-eye?label=release&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases/latest)
[![Total downloads](https://img.shields.io/github/downloads/nomandhoni-cs/blink-eye/total?label=downloads&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases)
![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)
[![License](https://img.shields.io/badge/license-GPL--3.0%20%2B%20commercial%20restrictions-blue)](./LICENSE)
[![Stars](https://img.shields.io/github/stars/nomandhoni-cs/blink-eye?color=fe4c55&logo=github)](https://github.com/nomandhoni-cs/blink-eye/stargazers)
[![Contributors](https://img.shields.io/github/contributors/nomandhoni-cs/blink-eye?color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/graphs/contributors)

<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe"><img src="docs/readme/img/badge-download-windows.svg" alt="Download Blink Eye for Windows" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg"><img src="docs/readme/img/badge-download-macos.svg" alt="Download Blink Eye for macOS" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage"><img src="docs/readme/img/badge-download-linux.svg" alt="Download Blink Eye for Linux" height="88"></a>

**[Website](https://blinkeye.app)** · **[Download](https://blinkeye.app/en/download)** · **[Changelog](https://blinkeye.app/en/changelog)** · **[Contributing](CONTRIBUTING.md)** · **[Donate](https://www.buymeacoffee.com/nomandhoni)**

<img src="docs/readme/img/banner-reminder-popup.gif" width="100%" alt="Blink Eye dashboard on macOS, then a full-screen break reminder with a 20-second countdown popping up over the work in progress." />

</div>

> [!NOTE]
> Blink Eye is free and open source. A one-time **Premium** license unlocks the extra goodies (full theme collection, screen savers, screen-time tracking, workday setup, multi-monitor backgrounds) and directly supports an indie developer. See [License](#-license).

## ✨ Why Blink Eye?

Blink Eye is an open-source break reminder app for Windows, macOS, and Linux. It shows a full-screen reminder with a 20-second countdown on a schedule you choose, so your eyes get a real break instead of an ignored notification. It is built with Tauri, so it is lightweight enough to leave running all day. It is made for developers, office workers, students, and anyone who spends long hours in front of a screen.

- **🫁 Healthy breaks by default.** A full-screen break with a visible countdown lands on your schedule. Skip it with a double press of <kbd>Esc</kbd> when you are mid-task (disabled in **Strict Mode**), and lock your computer straight from the break screen.
- **🎨 Breaks that fit your mood.** Pick a reminder theme, write your own reminder text, and add animated screen savers for longer pauses.
- **📊 Understand your screen habits.** The dashboard shows your next break, a weekly break report, break streaks, and screen-time stats.
- **🧩 Built in, not bolted on.** Launch on startup, multi-monitor backgrounds, task reminders, built-in updates, and an interface in 38 languages.

## 📥 Download & Install

Latest release: **[v2.9.4](https://github.com/nomandhoni-cs/blink-eye/releases/tag/v2.9.4)** (December 2026). The links below are pinned to this release; for newer versions always check the [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) page or install via `winget`, which stays up to date.

| Platform | Installer | Download |
| --- | --- | --- |
| **Windows** 10 / 11 (x64) | Installer (recommended) | [Blink.Eye_2.9.4_x64-setup.exe](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe) |
| | MSI package | [Blink.Eye_2.9.4_x64_en-US.msi](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64_en-US.msi) |
| **macOS** 11+ | Apple Silicon | [Blink.Eye_2.9.4_aarch64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg) |
| | Intel | [Blink.Eye_2.9.4_x64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64.dmg) |
| **Linux** x64 | AppImage (portable) | [Blink.Eye_2.9.4_amd64.AppImage](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage) |
| | Debian / Ubuntu | [Blink.Eye_2.9.4_amd64.deb](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.deb) |
| | Fedora / RHEL / openSUSE | [Blink.Eye-2.9.4-1.x86_64.rpm](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye-2.9.4-1.x86_64.rpm) |

On macOS, open the `.dmg` and drag **Blink Eye** into your Applications folder.

**Windows package manager:**

```console
winget install NomanDhoni.BlinkEye
```

All previous installers remain available on the [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) page.

## 🚀 Features

| | |
| --- | --- |
| 🔔 **Customizable reminder timers** | Pick the reminder interval and break duration that match your rhythm. |
| 🖼️ **Reminder themes** | Full-screen breaks backed by themed backgrounds, from a plain dark screen to animated gradients. The full collection is part of Premium. |
| ⌨️ **Escape-to-skip** | Skip a break with a double press of <kbd>Esc</kbd> when you are mid-task. See [Escape-to-skip](docs/escape-to-skip.md). |
| 🔒 **Lock screen from the break** | Lock your computer without leaving the break screen (macOS, Windows, Linux). See [Lock screen](docs/lock-screen.md). |
| 🖥️ **Multi-monitor support** | Mirror your break background on every connected display (Premium). |
| 💼 **Workday setup** | Define your work hours so reminders only fire while you are actually working (Premium). |
| 📊 **Usage time tracking** | Daily, weekly, and lifetime screen-time stats (Premium). |
| ✅ **Task reminders** | Keep a to-do list and get pending task reminders during breaks (Premium). |
| 🔇 **Custom sounds** | Choose your own reminder and break-end sounds (Premium). |
| 🚀 **Launch on startup** | Blink Eye starts automatically when you log in. |
| 🌐 **38 languages** | The interface ships in 38 languages, from Arabic to Vietnamese, including right-to-left scripts. |
| 🔄 **Built-in updates** | Get notified about new versions and update from inside the app. |

### Reminder screens that fit your mood

<img src="docs/readme/img/reminder-themes.webp" width="100%" alt="Blink Eye reminder theme picker with background styles such as Default, Aurora, Free Sprit, and Bouncy Balls." />

Every theme is a full-screen break with a live countdown and your own reminder text. Pick a look for your breaks:

| | | |
| --- | --- | --- |
| <img src="docs/readme/img/reminder-default.webp" width="100%" alt="Default reminder theme: a dark screen with a white countdown ring." /> | <img src="docs/readme/img/reminder-aurora.webp" width="100%" alt="Aurora reminder theme: soft blue and grey light bands behind the countdown." /> | <img src="docs/readme/img/reminder-meteor.webp" width="100%" alt="Shooting Meteor reminder theme: meteors crossing a starry night sky." /> |
| <img src="docs/readme/img/reminder-freesprit.webp" width="100%" alt="Free Sprit reminder theme: glowing white squiggles flowing over a dark background." /> | <img src="docs/readme/img/reminder-galaxy.webp" width="100%" alt="Galaxy reminder theme: colorful star streaks racing outward from the center." /> | <img src="docs/readme/img/reminder-silk.webp" width="100%" alt="Silk reminder theme: flowing silver fabric waves behind the countdown." /> |

### Screen savers for longer pauses

<img src="docs/readme/img/screen-savers.webp" width="100%" alt="Blink Eye screen saver gallery with animated backgrounds like Aurora, Beam of Life, and Shooting Meteor." />

### A break that feels like a mini getaway

<img src="docs/readme/img/break-screen.webp" width="100%" alt="A laptop showing a full-screen Blink Eye break with a sunset scene and an eye countdown ring." />

## ⏱️ The 20-20-20 Rule

The **20-20-20 rule** is a guideline to reduce eye strain caused by staring at screens for extended periods. It suggests that for every **20 minutes** spent looking at a screen, you should take a **20-second break** and focus your eyes on something at least **20 feet (6 meters) away**. Blink Eye automates the rule: it reminds you at your chosen interval and counts down your break in full screen.

| Benefit | How Blink Eye helps |
| --- | --- |
| **Reduces eye strain** | Scheduled full-screen breaks prevent the eye fatigue caused by nonstop screen time. |
| **Prevents dry eyes** | Looking away lets you blink more often, which keeps your eyes hydrated. |
| **Improves focus** | Short, regular breaks keep mental fatigue and burnout low during long sessions. |
| **Boosts productivity** | Break streaks and the weekly report turn healthy habits into a visible routine. |
| **Supports time management** | Workday setup keeps reminders inside your working hours, so rest lands where it belongs. |
| **Fits your workflow** | Every interval, duration, theme, and sound is customizable, from Pomodoro-style sprints to relaxed schedules. |

## ❓ Frequently Asked Questions

<details>
<summary><b>What is Blink Eye?</b></summary>

Blink Eye is a free, open-source eye care and break reminder app for Windows, macOS, and Linux. It shows a full-screen break countdown at an interval you choose (the 20-20-20 rule by default), tracks your screen time, and reminds you to look away, blink, and stretch.
</details>

<details>
<summary><b>Is Blink Eye a break reminder app or an eye care app?</b></summary>

Both. Blink Eye is a break reminder app: it schedules full-screen breaks at an interval you choose, the way other work break reminders do. Its specialty within that genre is eye care, so every break follows the 20-20-20 rule and prompts you to blink and refocus. If you searched for a break reminder or an eye care reminder, it is the same app.
</details>

<details>
<summary><b>Is Blink Eye free?</b></summary>

Yes. Blink Eye is open source under GPLv3 with additional commercial restrictions, and the core break reminder features are free forever. An optional one-time Premium license unlocks extras such as the full theme collection, screen savers, screen-time tracking, workday setup, and multi-monitor backgrounds, and it supports the developer.
</details>

<details>
<summary><b>What is the 20-20-20 rule?</b></summary>

Every 20 minutes, look at something at least 20 feet (about 6 meters) away for 20 seconds. It is a widely cited guideline for reducing digital eye strain. Blink Eye automates it with scheduled, full-screen break reminders.
</details>

<details>
<summary><b>Which platforms does Blink Eye support?</b></summary>

Windows 10 and 11 (EXE installer or MSI package), macOS 11 or later (DMG for Apple Silicon and Intel), and Linux (AppImage, DEB, and RPM packages). Windows users can also install it with <code>winget install NomanDhoni.BlinkEye</code>.
</details>

<details>
<summary><b>How do I change how often reminders appear?</b></summary>

Open <b>Reminder Settings</b> in the dashboard and set the reminder interval and break duration. You can also enable Strict Mode there, which removes the skip button during breaks.
</details>

<details>
<summary><b>Can I skip a break?</b></summary>

Yes, unless Strict Mode is enabled. When skipping is allowed, press <kbd>Esc</kbd> twice during the break screen to return to work. See [Escape-to-skip](docs/escape-to-skip.md).
</details>

<details>
<summary><b>Does Blink Eye support my language?</b></summary>

The app interface ships in 38 languages, including right-to-left scripts such as Arabic, Persian, Urdu, and Hebrew. Pick yours during onboarding or later in Settings. This README is translated into 16 languages, listed in the section below.
</details>

## 🌍 Read Me in Your Language

| Language | File |
| --- | --- |
| English | [README.md](README.md) |
| العربية (Arabic) | [README.ar.md](docs/readme/README.ar.md) |
| বাংলা (Bengali) | [README.bn.md](docs/readme/README.bn.md) |
| Deutsch (German) | [README.de.md](docs/readme/README.de.md) |
| Español (Spanish) | [README.es.md](docs/readme/README.es.md) |
| Français (French) | [README.fr.md](docs/readme/README.fr.md) |
| हिन्दी (Hindi) | [README.hi.md](docs/readme/README.hi.md) |
| Bahasa Indonesia (Indonesian) | [README.id.md](docs/readme/README.id.md) |
| 日本語 (Japanese) | [README.ja.md](docs/readme/README.ja.md) |
| 한국어 (Korean) | [README.ko.md](docs/readme/README.ko.md) |
| Português (Portuguese) | [README.pt.md](docs/readme/README.pt.md) |
| Русский (Russian) | [README.ru.md](docs/readme/README.ru.md) |
| Türkçe (Turkish) | [README.tr.md](docs/readme/README.tr.md) |
| اردو (Urdu) | [README.ur.md](docs/readme/README.ur.md) |
| Tiếng Việt (Vietnamese) | [README.vi.md](docs/readme/README.vi.md) |
| 简体中文 (Simplified Chinese) | [README.zh.md](docs/readme/README.zh.md) |

The app itself speaks 38 languages. Every translation keeps a small **glossary of technical terms** (app and platform names, `winget`, `AppImage`, `20-20-20 rule`, keyboard shortcuts, and similar) in its original form, so commands stay copy-pasteable and terms stay searchable. The shared glossary lives in [docs/readme/GLOSSARY.md](docs/readme/GLOSSARY.md).

Found a translation that could be better, or missing your language? [Open an issue](https://github.com/nomandhoni-cs/blink-eye/issues) or a pull request. Translation contributions are especially welcome.

## 🛠️ Building from Source

Blink Eye is a [Tauri](https://tauri.app) app: a web frontend with a Rust backend.

### Prerequisites

| Tool | Used for | Install |
| --- | --- | --- |
| **Bun** | JavaScript package manager and scripts | [bun.sh](https://bun.sh) |
| **Rust** (stable, with `cargo`) | Building the desktop backend | [rustup.rs](https://rustup.rs) |

Linux builds additionally need the usual Tauri system packages (`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, and friends).

### Run the desktop app in development

```console
git clone https://github.com/nomandhoni-cs/blink-eye.git
cd blink-eye
bun install
bun run tauri dev
```

### Build a production installer

```console
bun run tauri build
```

The installers land in `src-tauri/target/release/bundle/`.

### Work on the website

The [blinkeye.app](https://blinkeye.app) website lives in [`website/`](website) and is built with Next.js, Tailwind CSS, and next-intl.

```console
cd website
bun install
bun run dev
```

## 🤝 Contributing

Contributions are welcome! Feel free to [open issues](https://github.com/nomandhoni-cs/blink-eye/issues) or submit pull requests. Contributions that improve the dashboard, add customizability, and **add or improve translations** are particularly appreciated.

Follow [CONTRIBUTING.md](CONTRIBUTING.md) for the step-by-step instructions.

## 📄 License

- **GNU General Public License v3 + Additional Commercial Restrictions** for open-source use. See [LICENSE](./LICENSE).
- **Commercial License** for business use. Contact [Dhoni Labs](https://github.com/DhoniLabs) at [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20Commercial%20License) or see [COMMERCIAL_LICENSE.txt](./COMMERCIAL_LICENSE.txt).

## 💬 Contact & Support

For inquiries and support, reach [Dhoni Labs](https://github.com/DhoniLabs):

- Email: [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20)
- Twitter: [@nomandhoni](https://twitter.com/nomandhoni/)

If Blink Eye helps your eyes feel better, consider [buying the developer a coffee](https://www.buymeacoffee.com/nomandhoni) ☕ or grabbing a [Premium license](https://blinkeye.app/en/pricing). It keeps the project alive and free.

<div align="center">
  <sub>Made with ❤️ by <a href="https://github.com/DhoniLabs">Dhoni Labs</a> and contributors around the world.</sub>
</div>
