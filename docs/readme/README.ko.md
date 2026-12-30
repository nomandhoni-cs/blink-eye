<div align="center">

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/logo.png" alt="Blink Eye 로고" width="96" />

# Blink Eye

**Windows, macOS, Linux용 오픈 소스 안구 건강·휴식 알림 앱**

Blink Eye는 긴 화면 사용 시간 동안 디지털 눈 피로(digital eye strain)를 줄여 주는 미니멀한 안구 건강 앱이자 휴식 알림 앱입니다. **20-20-20 규칙(20-20-20 rule)**에 따라 20분마다 전체 화면 카운트다운이 화면을 덮어 멀리 보기, 눈 깜빡임, 스트레칭을 유도합니다.

<kbd>Ctrl+Space</kbd> 화면 보호기 닫기 · <kbd>Esc</kbd> ×2 휴식 건너뛰기 · 38개 언어 내장

<p>
  <strong>🌍 다른 언어로 읽기:</strong>
  <a href="../../README.md">English</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.bn.md">বাংলা</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.ja.md">日本語</a> ·
  <strong>한국어</strong> ·
  <a href="README.pt.md">Português</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ur.md">اردو</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.zh.md">简体中文</a>
</p>

[![최신 릴리스](https://img.shields.io/github/v/release/nomandhoni-cs/blink-eye?label=release&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases/latest)
[![다운로드 수](https://img.shields.io/github/downloads/nomandhoni-cs/blink-eye/total?label=downloads&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases)
![지원 플랫폼](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)
[![라이선스](https://img.shields.io/badge/license-GPL--3.0%20%2B%20commercial%20restrictions-blue)](../../LICENSE)
[![스타](https://img.shields.io/github/stars/nomandhoni-cs/blink-eye?color=fe4c55&logo=github)](https://github.com/nomandhoni-cs/blink-eye/stargazers)
[![기여자](https://img.shields.io/github/contributors/nomandhoni-cs/blink-eye?color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/graphs/contributors)

<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-windows.ko.svg" alt="Windows용 Blink Eye 다운로드" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-macos.ko.svg" alt="macOS용 Blink Eye 다운로드" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-linux.ko.svg" alt="Linux용 Blink Eye 다운로드" height="88"></a>

**[웹사이트](https://blinkeye.app)** · **[다운로드](https://blinkeye.app/en/download)** · **[변경 로그](https://blinkeye.app/en/changelog)** · **[기여하기](../../CONTRIBUTING.md)** · **[후원](https://www.buymeacoffee.com/nomandhoni)**

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/banner-reminder-popup.gif" width="100%" alt="macOS의 Blink Eye 대시보드, 이어서 작업 중 화면 위로 20초 카운트다운이 있는 전체 화면 휴식 알림이 나타납니다." />

</div>

> [!NOTE]
> Blink Eye는 무료 오픈 소스입니다. 일회성 **Premium** 라이선스는 추가 기능(전체 테마 컬렉션, 화면 보호기, 사용 시간 통계, 근무일 설정, 다중 모니터 배경)을 잠금 해제하며 1인 개발자를 직접 지원합니다. 자세한 내용은 [라이선스](#-라이선스)를 참고하세요.

## ✨ 왜 Blink Eye인가?

Blink Eye는 Windows, macOS, Linux용 오픈 소스 휴식 알림 앱입니다. 직접 설정한 일정에 따라 20초 카운트다운이 붙은 전체 화면 휴식(full-screen break)을 표시해, 무시되기 쉬운 알림 대신 눈에 진짜 휴식을 줍니다. Tauri로 만들어져 가벼워서 하루 종일 켜 두어도 부담이 없습니다. 개발자, 사무직 종사자, 학생, 화면 앞에서 오랜 시간을 보내는 모든 사람을 위해 만들어졌습니다.

- **🫁 기본이 되는 건강한 휴식.** 카운트다운이 보이는 전체 화면 휴식이 설정한 일정대로 찾아옵니다. 작업 중이라면 <kbd>Esc</kbd> 두 번 눌러 건너뛸 수 있고(**엄격 모드**에서는 비활성), 휴식 화면에서 바로 PC를 잠글 수도 있습니다.
- **🎨 기분에 맞는 휴식 화면.** 알림 테마를 고르고, 알림 문구를 직접 쓰고, 긴 휴식에는 애니메이션 화면 보호기를 더할 수 있습니다.
- **📊 화면 사용 습관 이해하기.** 대시보드는 다음 휴식, 주간 휴식 리포트, 연속 기록, 화면 사용 시간(screen time) 통계를 보여 줍니다.
- **🧩 붙이는 게 아니라 내장.** 시작 프로그램 등록, 다중 모니터 배경, 할 일 알림, 앱 내 업데이트, 38개 언어 인터페이스.

## 📥 다운로드 및 설치

최신 릴리스: **[v2.9.4](https://github.com/nomandhoni-cs/blink-eye/releases/tag/v2.9.4)** (2026년 12월). 아래 링크는 이 버전에 고정되어 있습니다. 더 새로운 버전은 [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) 페이지에서 확인하거나 항상 최신 상태를 유지하는 `winget`으로 설치하세요.

| 플랫폼 | 설치 파일 | 다운로드 |
| --- | --- | --- |
| **Windows** 10 / 11 (x64) | 설치 프로그램 (권장) | [Blink.Eye_2.9.4_x64-setup.exe](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe) |
| | MSI 패키지 | [Blink.Eye_2.9.4_x64_en-US.msi](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64_en-US.msi) |
| **macOS** 11+ | Apple Silicon | [Blink.Eye_2.9.4_aarch64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg) |
| | Intel | [Blink.Eye_2.9.4_x64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64.dmg) |
| **Linux** x64 | AppImage (포터블) | [Blink.Eye_2.9.4_amd64.AppImage](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage) |
| | Debian / Ubuntu | [Blink.Eye_2.9.4_amd64.deb](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.deb) |
| | Fedora / RHEL / openSUSE | [Blink.Eye-2.9.4-1.x86_64.rpm](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye-2.9.4-1.x86_64.rpm) |

macOS에서는 `.dmg` 파일을 열고 **Blink Eye**를 응용 프로그램 폴더로 드래그하세요.

**Windows 패키지 관리자:**

```console
winget install NomanDhoni.BlinkEye
```

이전 버전의 설치 파일은 모두 [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) 페이지에 남아 있습니다.

## 🚀 기능

| | |
| --- | --- |
| 🔔 **커스텀 알림 타이머** | 자기 리듬에 맞게 알림 간격과 휴식 길이를 정할 수 있습니다. |
| 🖼️ **알림 테마** | 단순한 어두운 화면부터 애니메이션 그라데이션까지, 테마 배경의 전체 화면 휴식. 전체 컬렉션은 Premium에 포함됩니다. |
| ⌨️ **Escape-to-skip** | 작업 중일 때는 <kbd>Esc</kbd> 두 번 눌러 휴식을 건너뛸 수 있습니다. 자세히: [Escape-to-skip](../escape-to-skip.md). |
| 🔒 **휴식 화면에서 잠금** | 휴식 화면을 벗어나지 않고 PC를 바로 잠글 수 있습니다 (macOS, Windows, Linux). 자세히: [Lock screen](../lock-screen.md). |
| 🖥️ **다중 모니터** | 연결된 모든 디스플레이에 휴식 배경을 표시합니다 (Premium). |
| 💼 **근무일 설정** | 근무 시간을 지정하면 실제로 일하는 시간에만 알림이 표시됩니다 (Premium). |
| 📊 **사용 시간** | 일별·주별·누적 화면 사용 시간 통계 (Premium). |
| ✅ **할 일 알림** | 할 일 목록을 관리하고 휴식 중에 대기 중인 할 일을 알려 줍니다 (Premium). |
| 🔇 **커스텀 사운드** | 알림음과 휴식 종료음을 직접 고를 수 있습니다 (Premium). |
| 🚀 **시작 프로그램** | 로그인하면 Blink Eye가 자동으로 시작됩니다. |
| 🌐 **38개 언어** | 아랍어부터 베트남어까지 38개 언어를 제공하며, 오른쪽에서 왼쪽으로 쓰는 문자도 지원합니다. |
| 🔄 **앱 내 업데이트** | 새 버전을 알려 주고 앱 안에서 바로 업데이트할 수 있습니다. |

### 기분에 맞는 휴식 화면

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-themes.webp" width="100%" alt="Blink Eye 알림 테마 선택 화면. Default, Aurora, Free Sprit, Bouncy Balls 등의 배경 스타일." />

| | | |
| --- | --- | --- |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-default.webp" width="100%" alt="Default 테마의 휴식 화면." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-aurora.webp" width="100%" alt="Aurora 테마의 휴식 화면." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-meteor.webp" width="100%" alt="Shooting Meteor 테마의 휴식 화면." /> |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-freesprit.webp" width="100%" alt="Free Sprit 테마의 휴식 화면." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-galaxy.webp" width="100%" alt="Galaxy 테마의 휴식 화면." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-silk.webp" width="100%" alt="Silk 테마의 휴식 화면." /> |

### 긴 휴식을 위한 화면 보호기

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/screen-savers.webp" width="100%" alt="Blink Eye 화면 보호기 갤러리. Aurora, Beam of Life, Shooting Meteor 등의 애니메이션 배경." />

### 작은 여행 같은 휴식

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/break-screen.webp" width="100%" alt="노을 장면과 눈 모양 카운트다운 링이 있는 Blink Eye 전체 화면 휴식을 보여 주는 노트북." />

## ⏱️ 20-20-20 규칙 (20-20-20 rule)

**20-20-20 규칙**은 화면을 오래 볼 때 생기는 눈의 피로를 줄이기 위한 지침입니다. 화면을 **20분** 볼 때마다 **20초** 휴식을 취하고 **20피트(6미터)** 이상 떨어진 곳을 바라보세요. Blink Eye는 이 규칙을 자동화합니다. 설정한 간격으로 알려 주고 휴식을 전체 화면에서 카운트다운합니다.

| 효과 | Blink Eye가 도와주는 방식 |
| --- | --- |
| **눈 피로 감소** | 일정에 맞춘 전체 화면 휴식이 쉬지 않는 화면 사용으로 인한 눈의 피로를 막아 줍니다. |
| **안구 건조 예방** | 멀리 보기는 눈 깜빡임을 늘려 눈을 촉촉하게 유지합니다. |
| **집중력 향상** | 짧고 규칙적인 휴식이 긴 작업 시간의 정신 피로와 번아웃을 낮춥니다. |
| **생산성 향상** | 연속 기록과 주간 리포트가 건강한 습관을 눈에 보이는 루틴으로 만듭니다. |
| **시간 관리 지원** | 근무일 설정이 알림을 근무 시간 안에 유지해 휴식이 필요한 순간에 도착하게 합니다. |
| **워크플로우에 맞춤** | 간격, 길이, 테마, 사운드 모두 커스텀 가능. 뽀모도로 스프린트부터 여유로운 일정까지. |

## ❓ 자주 묻는 질문

<details>
<summary><b>Blink Eye란 무엇인가요?</b></summary>

Blink Eye는 Windows, macOS, Linux용 무료 오픈 소스 안구 건강·휴식 알림 앱입니다. 설정한 간격(기본값은 20-20-20 rule)으로 전체 화면 카운트다운을 표시하고, 사용 시간을 기록하며, 멀리 보기·깜빡임·스트레칭을 유도합니다.
</details>

<details>
<summary><b>Blink Eye는 휴식 알림 앱인가요, 안구 건강 앱인가요?</b></summary>

둘 다입니다. Blink Eye는 직접 설정한 간격으로 전체 화면 휴식을 예약하는 휴식 알림 앱으로, 업무 중 휴식을 알려 주는 다른 도구들과 같은 방식입니다. 그중에서도 안구 건강에 초점을 맞추어 모든 휴식이 20-20-20 규칙을 따르고 눈 깜빡임과 시선 리셋을 유도합니다. 휴식 알림을 찾으셨든 안구 건강 앱을 찾으셨든 같은 앱입니다.
</details>

<details>
<summary><b>Blink Eye는 무료인가요?</b></summary>

네. Blink Eye는 추가 상용 제한이 붙은 GPLv3 오픈 소스이며 휴식 알림 핵심 기능은 영구 무료입니다. 선택 사항인 일회성 Premium 라이선스는 전체 테마 컬렉션, 화면 보호기, 사용 시간 통계, 근무일 설정, 다중 모니터 배경 같은 추가 기능을 잠금 해제하며 개발자를 지원합니다.
</details>

<details>
<summary><b>20-20-20 규칙이란?</b></summary>

20분마다 20피트(약 6미터) 이상 떨어진 곳을 20초간 바라보는 것. 디지털 눈 피로를 줄이기 위해 널리 인용되는 지침입니다. Blink Eye는 일정에 맞춘 전체 화면 휴식으로 이를 자동화합니다.
</details>

<details>
<summary><b>어떤 플랫폼을 지원하나요?</b></summary>

Windows 10 및 11(EXE 설치 프로그램 또는 MSI 패키지), macOS 11 이상(Apple Silicon 및 Intel용 DMG), Linux(AppImage, DEB, RPM 패키지). Windows에서는 <code>winget install NomanDhoni.BlinkEye</code>로도 설치할 수 있습니다.
</details>

<details>
<summary><b>알림 주기를 바꾸려면?</b></summary>

대시보드에서 <b>알림 설정</b>을 열고 알림 간격과 휴식 길이를 지정하세요. 여기서 엄격 모드를 켜면 휴식 중 건너뛰기 버튼이 사라집니다.
</details>

<details>
<summary><b>휴식을 건너뛸 수 있나요?</b></summary>

엄격 모드가 꺼져 있다면 가능합니다. 건너뛰기가 허용된 상태에서 휴식 화면에서 <kbd>Esc</kbd>를 두 번 누르면 작업으로 돌아갑니다. 자세히: [Escape-to-skip](../escape-to-skip.md).
</details>

<details>
<summary><b>제 언어를 지원하나요?</b></summary>

앱 인터페이스는 아랍어, 페르시아어, 우르두어, 히브리어 같은 오른쪽에서 왼쪽 문자를 포함해 38개 언어를 제공합니다. 온보딩에서 선택하거나 나중에 설정에서 바꿀 수 있습니다. 이 README는 16개 언어로 번역되어 있으며 아래 섹션에 목록이 있습니다.
</details>

## 🌍 다른 언어로 읽기

| 언어 | 파일 |
| --- | --- |
| English (영어) | [README.md](../../README.md) |
| العربية (아랍어) | [README.ar.md](README.ar.md) |
| বাংলা (벵골어) | [README.bn.md](README.bn.md) |
| Deutsch (독일어) | [README.de.md](README.de.md) |
| Español (스페인어) | [README.es.md](README.es.md) |
| Français (프랑스어) | [README.fr.md](README.fr.md) |
| हिन्दी (힌디어) | [README.hi.md](README.hi.md) |
| Bahasa Indonesia (인도네시아어) | [README.id.md](README.id.md) |
| 日本語 (일본어) | [README.ja.md](README.ja.md) |
| 한국어 | [README.ko.md](README.ko.md) |
| Português (포르투갈어) | [README.pt.md](README.pt.md) |
| Русский (러시아어) | [README.ru.md](README.ru.md) |
| Türkçe (터키어) | [README.tr.md](README.tr.md) |
| اردو (우르두어) | [README.ur.md](README.ur.md) |
| Tiếng Việt (베트남어) | [README.vi.md](README.vi.md) |
| 简体中文 (중국어 간체) | [README.zh.md](README.zh.md) |

앱 자체가 38개 언어를 지원합니다. 모든 번역은 작은 **기술 용어 용어집**(앱·플랫폼 이름, `winget`, `AppImage`, `20-20-20 rule`, 키보드 단축키 등)을 원형 그대로 유지해 명령어를 복사할 수 있고 용어를 검색할 수 있게 합니다. 공통 용어집은 [docs/readme/GLOSSARY.md](GLOSSARY.md)에 있습니다.

고칠 번역을 찾았거나 지원되지 않는 언어가 필요하신가요? [이슈](https://github.com/nomandhoni-cs/blink-eye/issues)나 pull request를 열어 주세요. 번역 기여는 특히 환영합니다.

## 🛠️ 소스에서 빌드하기

Blink Eye는 [Tauri](https://tauri.app) 앱입니다. 웹 프런트엔드와 Rust 백엔드로 이루어져 있습니다.

### 사전 요구 사항

| 도구 | 용도 | 설치 |
| --- | --- | --- |
| **Bun** | JavaScript 패키지 매니저 및 스크립트 | [bun.sh](https://bun.sh) |
| **Rust** (stable, `cargo` 포함) | 데스크톱 백엔드 빌드 | [rustup.rs](https://rustup.rs) |

Linux 빌드에는 평소 Tauri 시스템 패키지(`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev` 등)도 필요합니다.

### 데스크톱 앱을 개발 모드로 실행

```console
git clone https://github.com/nomandhoni-cs/blink-eye.git
cd blink-eye
bun install
bun run tauri dev
```

### 프로덕션 설치 파일 빌드

```console
bun run tauri build
```

설치 파일은 `src-tauri/target/release/bundle/`에 생성됩니다.

### 웹사이트 작업하기

[blinkeye.app](https://blinkeye.app) 웹사이트는 [`website/`](../../website)에 있으며 Next.js, Tailwind CSS, next-intl로 만들어졌습니다.

```console
cd website
bun install
bun run dev
```

## 🤝 기여하기

기여를 환영합니다! [이슈](https://github.com/nomandhoni-cs/blink-eye/issues)를 열거나 pull request를 보내 주세요. 대시보드 개선, 커스터마이징 강화, 그리고 **번역 추가·개선** 기여는 특히 환영합니다.

단계별 안내는 [CONTRIBUTING.md](../../CONTRIBUTING.md)를 따라 주세요.

## 📄 라이선스

- 오픈 소스 사용에는 **GNU General Public License v3 + 추가 상용 제한**이 적용됩니다. [LICENSE](../../LICENSE) 참고.
- 비즈니스 용도에는 **상용 라이선스**. [Dhoni Labs](https://github.com/DhoniLabs)에 [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20Commercial%20License)으로 연락하거나 [COMMERCIAL_LICENSE.txt](../../COMMERCIAL_LICENSE.txt)를 참고하세요.

## 💬 문의 및 지원

문의와 지원은 [Dhoni Labs](https://github.com/DhoniLabs)로:

- 이메일: [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20)
- 트위터: [@nomandhoni](https://twitter.com/nomandhoni/)

Blink Eye가 눈 건강에 도움이 된다면 개발자에게 [커피 한 잔](https://www.buymeacoffee.com/nomandhoni) ☕을 보내거나 [Premium 라이선스](https://blinkeye.app/en/pricing)를 구입하는 것을 고려해 보세요. 이것이 프로젝트를 살아 있고 무료로 유지하는 힘입니다.

<div align="center">
  <sub><a href="https://github.com/DhoniLabs">Dhoni Labs</a>와 전 세계 기여자들이 ❤️로 만들었습니다.</sub>
</div>
