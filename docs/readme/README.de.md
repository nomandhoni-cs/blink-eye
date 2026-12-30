<div align="center">

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/logo.png" alt="Blink Eye Logo" width="96" />

# Blink Eye

**Die Open-Source-Augenpflege- und Pausen-Reminder-App für Windows, macOS und Linux**

Blink Eye ist eine minimalistische Augenpflege-App, die digitale Augenbelastung (digital eye strain) bei langen Bildschirmsessions reduziert und gleichzeitig als Pausen-Reminder dient. Sie folgt der **20-20-20-Regel (20-20-20 rule)**: Alle 20 Minuten legt sich ein Vollbild-Countdown über deinen Bildschirm, damit du in die Ferne schaust, blinzelst und dich streckst.

<kbd>Ctrl+Space</kbd> schließt einen Bildschirmschoner · <kbd>Esc</kbd> ×2 überspringt eine Pause · 38 Sprachen eingebaut

<p>
  <strong>🌍 Lies mich in deiner Sprache:</strong>
  <a href="../../README.md">English</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.bn.md">বাংলা</a> ·
  <strong>Deutsch</strong> ·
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
  <a href="README.zh.md">简体中文</a>
</p>

[![Neueste Version](https://img.shields.io/github/v/release/nomandhoni-cs/blink-eye?label=release&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/nomandhoni-cs/blink-eye/total?label=downloads&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases)
![Plattformen](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)
[![Lizenz](https://img.shields.io/badge/license-GPL--3.0%20%2B%20commercial%20restrictions-blue)](../../LICENSE)
[![Stars](https://img.shields.io/github/stars/nomandhoni-cs/blink-eye?color=fe4c55&logo=github)](https://github.com/nomandhoni-cs/blink-eye/stargazers)
[![Mitwirkende](https://img.shields.io/github/contributors/nomandhoni-cs/blink-eye?color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/graphs/contributors)

<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-windows.de.svg" alt="Blink Eye für Windows herunterladen" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-macos.de.svg" alt="Blink Eye für macOS herunterladen" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-linux.de.svg" alt="Blink Eye für Linux herunterladen" height="88"></a>

**[Website](https://blinkeye.app)** · **[Download](https://blinkeye.app/en/download)** · **[Changelog](https://blinkeye.app/en/changelog)** · **[Mitwirken](../../CONTRIBUTING.md)** · **[Spenden](https://www.buymeacoffee.com/nomandhoni)**

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/banner-reminder-popup.gif" width="100%" alt="Blink Eye Dashboard unter macOS, danach erscheint über der laufenden Arbeit eine Vollbild-Pausenerinnerung mit 20-Sekunden-Countdown." />

</div>

> [!NOTE]
> Blink Eye ist kostenlos und Open Source. Eine einmalige **Premium**-Lizenz schaltet die Extras frei (die komplette Designsammlung, Bildschirmschoner, Bildschirmzeit-Statistiken, Arbeitstag einrichten, Hintergrundbilder auf mehreren Monitoren) und unterstützt direkt einen Indie-Entwickler. Mehr dazu unter [Lizenz](#-lizenz).

## ✨ Warum Blink Eye?

Blink Eye ist eine Open-Source-Pausen-Reminder-App für Windows, macOS und Linux. Sie zeigt nach deinem Zeitplan eine Vollbild-Pause (full-screen break) mit einem 20-Sekunden-Countdown an, damit deine Augen eine echte Pause bekommen statt einer ignorierten Benachrichtigung. Gebaut mit Tauri ist sie leicht genug, um den ganzen Tag im Hintergrund laufen zu können. Gebaut für Entwickler, Bürokräfte, Studierende und alle, die lange vor einem Bildschirm sitzen.

- **🫁 Gesunde Pausen von Anfang an.** Nach deinem Zeitplan erscheint eine Vollbild-Pause mit sichtbarem Countdown. Mitten in einer Aufgabe? Überspringe sie mit doppeltem <kbd>Esc</kbd>-Druck (im **Strikter Modus** deaktiviert) und sperre deinen Computer direkt vom Pausenbildschirm aus.
- **🎨 Pausen, die zu deiner Stimmung passen.** Wähle ein Pausen-Design, schreibe deinen eigenen Erinnerungstext und ergänze animierte Bildschirmschoner für längere Pausen.
- **📊 Verstehe deine Bildschirmgewohnheiten.** Die Übersicht (Dashboard) zeigt deine nächste Pause, einen wöchentlichen Pausenbericht, Pausenserien und Statistiken zur Bildschirmzeit (screen time).
- **🧩 Eingebaut, nicht angeflanscht.** Autostart, Hintergründe auf mehreren Monitoren (Mehrere Monitore), Aufgaben-Erinnerungen, integrierte Updates und eine Oberfläche in 38 Sprachen.

## 📥 Download & Installation

Neueste Version: **[v2.9.4](https://github.com/nomandhoni-cs/blink-eye/releases/tag/v2.9.4)** (Dezember 2026). Die Links unten sind auf diese Version festgelegt; für neuere Versionen wirf einen Blick auf die [Releases](https://github.com/nomandhoni-cs/blink-eye/releases)-Seite oder installiere über `winget`, das immer aktuell bleibt.

| Plattform | Installer | Download |
| --- | --- | --- |
| **Windows** 10 / 11 (x64) | Installer (empfohlen) | [Blink.Eye_2.9.4_x64-setup.exe](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe) |
| | MSI-Paket | [Blink.Eye_2.9.4_x64_en-US.msi](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64_en-US.msi) |
| **macOS** 11+ | Apple Silicon | [Blink.Eye_2.9.4_aarch64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg) |
| | Intel | [Blink.Eye_2.9.4_x64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64.dmg) |
| **Linux** x64 | AppImage (portabel) | [Blink.Eye_2.9.4_amd64.AppImage](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage) |
| | Debian / Ubuntu | [Blink.Eye_2.9.4_amd64.deb](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.deb) |
| | Fedora / RHEL / openSUSE | [Blink.Eye-2.9.4-1.x86_64.rpm](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye-2.9.4-1.x86_64.rpm) |

Unter macOS öffnest du die `.dmg`-Datei und ziehst **Blink Eye** in den Programme-Ordner.

**Paketmanager unter Windows:**

```console
winget install NomanDhoni.BlinkEye
```

Alle älteren Installer bleiben auf der [Releases](https://github.com/nomandhoni-cs/blink-eye/releases)-Seite verfügbar.

## 🚀 Funktionen

| | |
| --- | --- |
| 🔔 **Anpassbare Erinnerungstimer** | Stelle Erinnerungsintervall und Pausendauer so ein, wie es zu deinem Rhythmus passt. |
| 🖼️ **Pausen-Designs (Reminder Themes)** | Vollbild-Pausen mit thematischen Hintergründen, vom schlichten dunklen Bildschirm bis zu animierten Farbverläufen. Die komplette Sammlung ist Teil von Premium. |
| ⌨️ **Escape-to-skip** | Überspringe eine Pause mit doppeltem <kbd>Esc</kbd>-Druck, wenn du mitten in einer Aufgabe steckst. Siehe [Escape-to-skip](../escape-to-skip.md). |
| 🔒 **Bildschirmsperre aus der Pause** | Sperre deinen Computer, ohne den Pausenbildschirm zu verlassen (macOS, Windows, Linux). Siehe [Lock screen](../lock-screen.md). |
| 🖥️ **Mehrere Monitore (Multi-Monitor)** | Spiegle den Pausenhintergrund auf allen verbundenen Displays (Premium). |
| 💼 **Arbeitstag einrichten (Workday Setup)** | Lege deine Arbeitszeiten fest, damit Erinnerungen nur feuern, wenn du wirklich arbeitest (Premium). |
| 📊 **Nutzungszeit (Usage Time)** | Tägliche, wöchentliche und lebenslange Statistiken zur Bildschirmzeit (Premium). |
| ✅ **Aufgaben-Erinnerungen** | Führe eine Aufgabenliste und erinnere dich während der Pausen an offene Aufgaben (Premium). |
| 🔇 **Eigene Klänge** | Wähle eigene Klänge für Erinnerung und Pausenende (Premium). |
| 🚀 **Autostart** | Blink Eye startet automatisch bei der Anmeldung. |
| 🌐 **38 Sprachen** | Die Oberfläche gibt es in 38 Sprachen, von Arabisch bis Vietnamesisch, einschließlich Rechts-nach-links-Schriften. |
| 🔄 **Integrierte Updates** | Werde über neue Versionen informiert und update direkt in der App. |

### Pausenbilder, die zu deiner Stimmung passen

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-themes.webp" width="100%" alt="Blink Eye Auswahl der Pausen-Designs mit Hintergründen wie Standard, Aurora, Free Sprit und Bouncy Balls." />

| | | |
| --- | --- | --- |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-default.webp" width="100%" alt="Pausenbildschirm mit dem Design Default." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-aurora.webp" width="100%" alt="Pausenbildschirm mit dem Design Aurora." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-meteor.webp" width="100%" alt="Pausenbildschirm mit dem Design Shooting Meteor." /> |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-freesprit.webp" width="100%" alt="Pausenbildschirm mit dem Design Free Sprit." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-galaxy.webp" width="100%" alt="Pausenbildschirm mit dem Design Galaxy." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-silk.webp" width="100%" alt="Pausenbildschirm mit dem Design Silk." /> |

### Bildschirmschoner für längere Pausen

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/screen-savers.webp" width="100%" alt="Blink Eye Bildschirmschoner-Galerie mit animierten Hintergründen wie Aurora, Beam of Life und Shooting Meteor." />

### Eine Pause wie ein kleiner Kurzurlaub

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/break-screen.webp" width="100%" alt="Ein Laptop zeigt eine Vollbild-Pause von Blink Eye mit einer Sonnenuntergangsszene und einem Augen-Countdown-Ring." />

## ⏱️ Die 20-20-20-Regel (20-20-20 rule)

Die **20-20-20-Regel** ist eine Empfehlung gegen digitale Augenbelastung (digital eye strain) durch langes Starren auf Bildschirme: Alle **20 Minuten** am Bildschirm solltest du eine **20-sekündige Pause** einlegen und deine Augen auf etwas richten, das mindestens **20 Fuß (6 Meter)** entfernt ist. Blink Eye automatisiert die Regel: Es erinnert dich im von dir gewählten Intervall und zählt deine Pause im Vollbild herunter.

| Nutzen | Wie Blink Eye hilft |
| --- | --- |
| **Reduziert Augenbelastung** | Geplante Vollbild-Pausen verhindern die müden Augen, die nicht stoppende Bildschirmzeit verursacht. |
| **Beugt trockenen Augen vor** | Wegschauen lässt dich öfter blinzeln, was die Augen feucht hält. |
| **Verbessert den Fokus** | Kurze, regelmäßige Pausen halten mentale Erschöpfung und Burnout in langen Sessions niedrig. |
| **Steigert Produktivität** | Pausenserien und der Wochenbericht machen aus gesunden Gewohnheiten eine sichtbare Routine. |
| **Unterstützt Zeitmanagement** | Arbeitstag einrichten hält Erinnerungen innerhalb deiner Arbeitszeiten, damit die Ruhe dorthin fällt, wo sie hingehört. |
| **Passt sich deinem Workflow an** | Jedes Intervall, jede Dauer, jedes Design und jeder Klang ist anpassbar, von Pomodoro-Sprints bis zu entspannten Plänen. |

## ❓ Häufige Fragen

<details>
<summary><b>Was ist Blink Eye?</b></summary>

Blink Eye ist eine kostenlose Open-Source-Augenpflege- und Pausen-Reminder-App für Windows, macOS und Linux. Sie zeigt nach einem von dir gewählten Intervall (standardmäßig die 20-20-20 rule) einen Vollbild-Countdown an, erfasst deine Bildschirmzeit und erinnert dich, in die Ferne zu schauen, zu blinzeln und dich zu strecken.
</details>

<details>
<summary><b>Ist Blink Eye eine Pausen-App oder eine Augenpflege-App?</b></summary>

Beides. Blink Eye ist eine Pausen-Reminder-App (break reminder app): Sie plant Vollbild-Pausen in Abständen, die du wählst, so wie andere Arbeitspausen-Erinnerungen. Ihr Schwerpunkt innerhalb dieser Kategorie ist die Augenpflege: Jede Pause folgt der 20-20-20 rule und erinnert ans Blinzeln und in die Ferne schauen. Ob du eine Pausen-Erinnerung oder eine Augenpflege-Erinnerung gesucht hast, es ist dieselbe App.
</details>

<details>
<summary><b>Ist Blink Eye kostenlos?</b></summary>

Ja. Blink Eye ist Open Source unter GPLv3 mit zusätzlichen kommerziellen Einschränkungen, und die Pausen-Reminder-Kernfunktionen bleiben für immer kostenlos. Eine optionale Premium-Einzellizenz schaltet Extras wie die komplette Designsammlung, Bildschirmschoner, Bildschirmzeit-Statistiken, Arbeitstag einrichten und Hintergründe auf mehreren Monitoren frei und unterstützt den Entwickler.
</details>

<details>
<summary><b>Was ist die 20-20-20 rule?</b></summary>

Alle 20 Minuten etwas mindestens 20 Fuß (etwa 6 Meter) entfernt für 20 Sekunden ansehen. Das ist eine viel zitierte Empfehlung gegen digitale Augenbelastung. Blink Eye automatisiert sie mit geplanten Vollbild-Pausen.
</details>

<details>
<summary><b>Welche Plattformen unterstützt Blink Eye?</b></summary>

Windows 10 und 11 (EXE-Installer oder MSI-Paket), macOS 11 oder neuer (DMG für Apple Silicon und Intel) sowie Linux (AppImage, DEB- und RPM-Pakete). Unter Windows geht es auch mit <code>winget install NomanDhoni.BlinkEye</code>.
</details>

<details>
<summary><b>Wie oft erscheinen die Erinnerungen?</b></summary>

Öffne die <b>Erinnerungseinstellungen</b> in der Übersicht und lege Erinnerungsintervall und Pausendauer fest. Dort kannst du auch den Strikter Modus aktivieren, der die Überspringen-Schaltfläche während der Pausen entfernt.
</details>

<details>
<summary><b>Kann ich eine Pause überspringen?</b></summary>

Ja, sofern der Strikter Modus nicht aktiv ist. Wenn Überspringen erlaubt ist, drücke während des Pausenbildschirms zweimal <kbd>Esc</kbd>, um zurück zur Arbeit zu kommen. Siehe [Escape-to-skip](../escape-to-skip.md).
</details>

<details>
<summary><b>Gibt es Blink Eye in meiner Sprache?</b></summary>

Die App-Oberfläche gibt es in 38 Sprachen, einschließlich Rechts-nach-links-Schriften wie Arabisch, Persisch, Urdu und Hebräisch. Wähle deine Sprache beim Onboarding oder später in den Einstellungen. Dieses README liegt in 16 Sprachen vor, gelistet im Abschnitt unten.
</details>

## 🌍 Lies mich in deiner Sprache

| Sprache | Datei |
| --- | --- |
| English (Englisch) | [README.md](../../README.md) |
| العربية (Arabisch) | [README.ar.md](README.ar.md) |
| বাংলা (Bengalisch) | [README.bn.md](README.bn.md) |
| Deutsch | [README.de.md](README.de.md) |
| Español (Spanisch) | [README.es.md](README.es.md) |
| Français (Französisch) | [README.fr.md](README.fr.md) |
| हिन्दी (Hindi) | [README.hi.md](README.hi.md) |
| Bahasa Indonesia (Indonesisch) | [README.id.md](README.id.md) |
| 日本語 (Japanisch) | [README.ja.md](README.ja.md) |
| 한국어 (Koreanisch) | [README.ko.md](README.ko.md) |
| Português (Portugiesisch) | [README.pt.md](README.pt.md) |
| Русский (Russisch) | [README.ru.md](README.ru.md) |
| Türkçe (Türkisch) | [README.tr.md](README.tr.md) |
| اردو (Urdu) | [README.ur.md](README.ur.md) |
| Tiếng Việt (Vietnamesisch) | [README.vi.md](README.vi.md) |
| 简体中文 (Vereinfachtes Chinesisch) | [README.zh.md](README.zh.md) |

Die App selbst spricht 38 Sprachen. Jede Übersetzung behält ein kleines **Fachbegriffs-Glossar** (App- und Plattformnamen, `winget`, `AppImage`, `20-20-20 rule`, Tastenkürzel und Ähnliches) in seiner Originalform, damit Befehle kopierbar bleiben und Begriffe suchbar bleiben. Das gemeinsame Glossar steht in [docs/readme/GLOSSARY.md](GLOSSARY.md).

Du hast eine bessere Übersetzung gefunden oder deine Sprache fehlt? [Öffne ein Issue](https://github.com/nomandhoni-cs/blink-eye/issues) oder einen Pull-Request. Übersetzungsbeiträge sind besonders willkommen.

## 🛠️ Selbst bauen

Blink Eye ist eine [Tauri](https://tauri.app)-App: ein Web-Frontend mit einem Rust-Backend.

### Voraussetzungen

| Werkzeug | Wofür | Installation |
| --- | --- | --- |
| **Bun** | JavaScript-Paketmanager und Skripte | [bun.sh](https://bun.sh) |
| **Rust** (stable, mit `cargo`) | Bau des Desktop-Backends | [rustup.rs](https://rustup.rs) |

Linux-Builds brauchen zusätzlich die üblichen Tauri-Systempakete (`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev` und weitere).

### Desktop-App in der Entwicklung starten

```console
git clone https://github.com/nomandhoni-cs/blink-eye.git
cd blink-eye
bun install
bun run tauri dev
```

### Produktions-Installer bauen

```console
bun run tauri build
```

Die Installer landen in `src-tauri/target/release/bundle/`.

### An der Website arbeiten

Die Website [blinkeye.app](https://blinkeye.app) liegt in [`website/`](../../website) und ist mit Next.js, Tailwind CSS und next-intl gebaut.

```console
cd website
bun install
bun run dev
```

## 🤝 Mitwirken

Beiträge sind willkommen! [Öffne Issues](https://github.com/nomandhoni-cs/blink-eye/issues) oder reiche Pull-Requests ein. Besonders willkommen sind Beiträge, die die Übersicht (Dashboard) verbessern, mehr Anpassbarkeit bringen und **Übersetzungen hinzufügen oder verbessern**.

Schritt-für-Schritt-Anleitungen stehen in [CONTRIBUTING.md](../../CONTRIBUTING.md).

## 📄 Lizenz

- **GNU General Public License v3 + zusätzliche kommerzielle Einschränkungen** für die Open-Source-Nutzung. Siehe [LICENSE](../../LICENSE).
- **Commercial License** für geschäftliche Nutzung. Kontaktiere [Dhoni Labs](https://github.com/DhoniLabs) unter [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20Commercial%20License) oder lies [COMMERCIAL_LICENSE.txt](../../COMMERCIAL_LICENSE.txt).

## 💬 Kontakt & Support

Für Anfragen und Support wende dich an [Dhoni Labs](https://github.com/DhoniLabs):

- E-Mail: [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20)
- Twitter: [@nomandhoni](https://twitter.com/nomandhoni/)

Wenn Blink Eye deinen Augen guttut, solltest du in Erwägung ziehen, dem Entwickler [einen Kaffee auszugeben](https://www.buymeacoffee.com/nomandhoni) ☕ oder dir eine [Premium-Lizenz](https://blinkeye.app/en/pricing) zu holen. So bleibt das Projekt lebendig und kostenlos.

<div align="center">
  <sub>Mit ❤️ gebaut von <a href="https://github.com/DhoniLabs">Dhoni Labs</a> und Mitwirkenden rund um die Welt.</sub>
</div>
