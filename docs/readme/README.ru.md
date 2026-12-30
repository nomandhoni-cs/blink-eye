<div align="center">

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/logo.png" alt="Логотип Blink Eye" width="96" />

# Blink Eye

**Приложение open source для заботы о зрении и напоминаний о перерывах для Windows, macOS и Linux**

Blink Eye — минималистичное приложение для заботы о зрении, которое снижает цифровую нагрузку на глаза (digital eye strain) во время долгой работы за экраном и одновременно служит напоминанием о перерывах. Оно следует **правилу 20-20-20 (20-20-20 rule)**: каждые 20 минут экран закрывает полноэкранный обратный отсчёт, чтобы вы посмотрели вдаль, моргнули и потянулись.

<kbd>Ctrl+Space</kbd> закрывает заставку · <kbd>Esc</kbd> ×2 пропускает перерыв · 38 языков встроено

<p>
  <strong>🌍 Прочтите на своём языке:</strong>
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
  <strong>Русский</strong> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ur.md">اردو</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.zh.md">简体中文</a>
</p>

[![Последняя версия](https://img.shields.io/github/v/release/nomandhoni-cs/blink-eye?label=release&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases/latest)
[![Загрузки](https://img.shields.io/github/downloads/nomandhoni-cs/blink-eye/total?label=downloads&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases)
![Платформы](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)
[![Лицензия](https://img.shields.io/badge/license-GPL--3.0%20%2B%20commercial%20restrictions-blue)](../../LICENSE)
[![Звёзды](https://img.shields.io/github/stars/nomandhoni-cs/blink-eye?color=fe4c55&logo=github)](https://github.com/nomandhoni-cs/blink-eye/stargazers)
[![Участники](https://img.shields.io/github/contributors/nomandhoni-cs/blink-eye?color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/graphs/contributors)

<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-windows.ru.svg" alt="Скачать Blink Eye для Windows" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-macos.ru.svg" alt="Скачать Blink Eye для macOS" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-linux.ru.svg" alt="Скачать Blink Eye для Linux" height="88"></a>

**[Сайт](https://blinkeye.app)** · **[Загрузить](https://blinkeye.app/en/download)** · **[Список изменений](https://blinkeye.app/en/changelog)** · **[Участие](../../CONTRIBUTING.md)** · **[Поддержать](https://www.buymeacoffee.com/nomandhoni)**

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/banner-reminder-popup.gif" width="100%" alt="Панель Blink Eye в macOS, а затем полноэкранное напоминание о перерыве с 20-секундным обратным отсчётом, которое появляется поверх работы." />

</div>

> [!NOTE]
> Blink Eye бесплатен и open source. Разовая лицензия **Premium** открывает дополнительные возможности (полную коллекцию тем, заставки, статистику времени использования, настройку рабочего дня, фоны на нескольких мониторах) и напрямую поддерживает независимого разработчика. Подробнее — в разделе [Лицензия](#-лицензия).

## ✨ Почему Blink Eye?

Blink Eye — open source приложение напоминаний о перерывах для Windows, macOS и Linux. По выбранному вами расписанию оно показывает полноэкранную паузу (full-screen break) с обратным отсчётом в 20 секунд, чтобы глаза получили настоящий отдых, а не игнорируемое уведомление. Приложение построено на Tauri, поэтому достаточно лёгкое, чтобы работать весь день. Оно для разработчиков, офисных работников, студентов и всех, кто проводит долгие часы перед экраном.

- **🫁 Здоровые перерывы по умолчанию.** Полноэкранная пауза с видимым отсчётом приходит по вашему расписанию. Не отрываться от задачи? Пропустите её двойным нажатием <kbd>Esc</kbd> (в **Строгом режиме** отключено) и заблокируйте компьютер прямо с экрана перерыва.
- **🎨 Перерывы под ваше настроение.** Выберите тему перерывов, напишите собственный текст напоминания и добавьте анимированные заставки для более долгих пауз.
- **📊 Поймите свои привычки за экраном.** Обзор показывает следующий перерыв, недельный отчёт, серии перерывов и статистику экранного времени (screen time).
- **🧩 Встроено, а не прикручено.** Автозапуск, фоны на нескольких мониторах, напоминания о задачах, встроенные обновления и интерфейс на 38 языках.

## 📥 Загрузка и установка

Последняя версия: **[v2.9.4](https://github.com/nomandhoni-cs/blink-eye/releases/tag/v2.9.4)** (декабрь 2026). Ссылки ниже привязаны к этой версии; для более новых смотрите страницу [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) или устанавливайте через `winget`, который всегда актуален.

| Платформа | Установщик | Загрузка |
| --- | --- | --- |
| **Windows** 10 / 11 (x64) | Установщик (рекомендуется) | [Blink.Eye_2.9.4_x64-setup.exe](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe) |
| | Пакет MSI | [Blink.Eye_2.9.4_x64_en-US.msi](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64_en-US.msi) |
| **macOS** 11+ | Apple Silicon | [Blink.Eye_2.9.4_aarch64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg) |
| | Intel | [Blink.Eye_2.9.4_x64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64.dmg) |
| **Linux** x64 | AppImage (портативный) | [Blink.Eye_2.9.4_amd64.AppImage](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage) |
| | Debian / Ubuntu | [Blink.Eye_2.9.4_amd64.deb](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.deb) |
| | Fedora / RHEL / openSUSE | [Blink.Eye-2.9.4-1.x86_64.rpm](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye-2.9.4-1.x86_64.rpm) |

В macOS откройте `.dmg` и перетащите **Blink Eye** в папку «Программы».

**Менеджер пакетов Windows:**

```console
winget install NomanDhoni.BlinkEye
```

Все предыдущие установщики остаются доступны на странице [Releases](https://github.com/nomandhoni-cs/blink-eye/releases).

## 🚀 Возможности

| | |
| --- | --- |
| 🔔 **Настраиваемые таймеры напоминаний** | Выберите интервал напоминаний и длительность перерыва под свой ритм. |
| 🖼️ **Темы перерывов (Reminder Themes)** | Полноэкранные паузы с тематическими фонами: от простого тёмного экрана до анимированных градиентов. Полная коллекция входит в Premium. |
| ⌨️ **Escape-to-skip** | Пропустите перерыв двойным нажатием <kbd>Esc</kbd>, если вы посреди задачи. См. [Escape-to-skip](../escape-to-skip.md). |
| 🔒 **Блокировка с экрана перерыва** | Заблокируйте компьютер, не выходя с экрана перерыва (macOS, Windows, Linux). См. [Lock screen](../lock-screen.md). |
| 🖥️ **Несколько мониторов (Multi-Monitor)** | Показывайте фон перерыва на всех подключённых дисплеях (Premium). |
| 💼 **Рабочий день (Workday Setup)** | Задайте рабочие часы, чтобы напоминания приходили только во время реальной работы (Premium). |
| 📊 **Время использования (Usage Time)** | Статистика экранного времени за день, неделю и за всё время (Premium). |
| ✅ **Напоминания о задачах** | Ведите список задач и получайте напоминания во время перерывов (Premium). |
| 🔇 **Свои звуки** | Выберите собственные звуки напоминания и конца перерыва (Premium). |
| 🚀 **Автозапуск** | Blink Eye запускается автоматически при входе в систему. |
| 🌐 **38 языков** | Интерфейс доступен на 38 языках, от арабского до вьетнамского, включая письмо справа налево. |
| 🔄 **Встроенные обновления** | Получайте уведомления о новых версиях и обновляйтесь прямо из приложения. |

### Экраны перерывов под настроение

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-themes.webp" width="100%" alt="Выбор тем перерывов Blink Eye со стилями фона: Default, Aurora, Free Sprit, Bouncy Balls." />

| | | |
| --- | --- | --- |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-default.webp" width="100%" alt="Экран перерыва с темой Default." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-aurora.webp" width="100%" alt="Экран перерыва с темой Aurora." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-meteor.webp" width="100%" alt="Экран перерыва с темой Shooting Meteor." /> |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-freesprit.webp" width="100%" alt="Экран перерыва с темой Free Sprit." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-galaxy.webp" width="100%" alt="Экран перерыва с темой Galaxy." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-silk.webp" width="100%" alt="Экран перерыва с темой Silk." /> |

### Заставки для долгих пауз

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/screen-savers.webp" width="100%" alt="Галерея заставок Blink Eye с анимированными фонами: Aurora, Beam of Life, Shooting Meteor." />

### Перерыв, похожий на маленький отпуск

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/break-screen.webp" width="100%" alt="Ноутбук с полноэкранной паузой Blink Eye: закат и круг обратного отсчёта в виде глаза." />

## ⏱️ Правило 20-20-20 (20-20-20 rule)

**Правило 20-20-20** — рекомендация против нагрузки на глаза при долгой работе за экраном: каждые **20 минут** у экрана стоит делать **перерыв на 20 секунд** и смотреть на объект на расстоянии не менее **20 футов (6 метров)**. Blink Eye автоматизирует это правило: напоминает в выбранном интервале и отсчитывает перерыв на весь экран.

| Польза | Как помогает Blink Eye |
| --- | --- |
| **Снижает нагрузку на глаза** | Запланированные полноэкранные паузы предотвращают усталость глаз от непрерывного экрана. |
| **Предотвращает сухость глаз** | Взгляд вдаль заставляет моргать чаще, что сохраняет глаза увлажнёнными. |
| **Улучшает концентрацию** | Короткие регулярные перерывы снижают умственную усталость и выгорание в длинных сессиях. |
| **Повышает продуктивность** | Серии перерывов и недельный отчёт превращают полезные привычки в видимую рутину. |
| **Поддерживает тайм-менеджмент** | Рабочий день удерживает напоминания в рабочих часах, чтобы отдых случался вовремя. |
| **Подстраивается под ваш поток** | Каждый интервал, длительность, тема и звук настраиваются: от спринтов в стиле Pomodoro до спокойных графиков. |

## ❓ Частые вопросы

<details>
<summary><b>Что такое Blink Eye?</b></summary>

Blink Eye — бесплатное open source приложение для заботы о зрении и напоминаний о перерывах для Windows, macOS и Linux. Оно показывает полноэкранный обратный отсчёт в выбранном интервале (по умолчанию — 20-20-20 rule), отслеживает экранное время и напоминает посмотреть вдаль, моргнуть и потянуться.
</details>

<details>
<summary><b>Blink Eye — это напоминание о перерывах или приложение для глаз?</b></summary>

И то и другое. Blink Eye — приложение напоминания о перерывах: оно планирует полноэкранные паузы в выбранном вами интервале, как и другие напоминания о рабочих перерывах. Его особенность внутри этого жанра — забота о зрении: каждая пауза следует правилу 20-20-20 и напоминает моргнуть и сфокусировать взгляд. Что бы вы ни искали, напоминание о перерывах или приложение для здоровья глаз, это одно и то же приложение.
</details>

<details>
<summary><b>Blink Eye бесплатен?</b></summary>

Да. Blink Eye — open source под GPLv3 с дополнительными коммерческими ограничениями, а базовые функции напоминаний о перерывах бесплатны навсегда. Необязательная разовая лицензия Premium открывает дополнительные возможности вроде полной коллекции тем, заставок, статистики времени использования, рабочего дня и фонов на нескольких мониторах — и поддерживает разработчика.
</details>

<details>
<summary><b>Что такое правило 20-20-20?</b></summary>

Каждые 20 минут смотрите на объект на расстоянии не менее 20 футов (около 6 метров) в течение 20 секунд. Это широко цитируемая рекомендация против цифровой нагрузки на глаза. Blink Eye автоматизирует её полноэкранными перерывами по расписанию.
</details>

<details>
<summary><b>Какие платформы поддерживаются?</b></summary>

Windows 10 и 11 (установщик EXE или пакет MSI), macOS 11 или новее (DMG для Apple Silicon и Intel) и Linux (AppImage, пакеты DEB и RPM). В Windows также можно установить через <code>winget install NomanDhoni.BlinkEye</code>.
</details>

<details>
<summary><b>Как изменить частоту напоминаний?</b></summary>

Откройте <b>Настройки напоминаний</b> в обзоре и задайте интервал и длительность перерыва. Там же включается Строгий режим, убирающий кнопку пропуска во время перерывов.
</details>

<details>
<summary><b>Можно ли пропустить перерыв?</b></summary>

Да, если Строгий режим не включён. Когда пропуск разрешён, нажмите <kbd>Esc</kbd> дважды на экране перерыва, чтобы вернуться к работе. См. [Escape-to-skip](../escape-to-skip.md).
</details>

<details>
<summary><b>Есть ли Blink Eye на моём языке?</b></summary>

Интерфейс приложения доступен на 38 языках, включая письмо справа налево: арабский, персидский, урду и иврит. Выберите язык при первичной настройке или позже в настройках. Этот README переведён на 16 языков, список — в разделе ниже.
</details>

## 🌍 Прочтите на своём языке

| Язык | Файл |
| --- | --- |
| English (английский) | [README.md](../../README.md) |
| العربية (арабский) | [README.ar.md](README.ar.md) |
| বাংলা (бенгальский) | [README.bn.md](README.bn.md) |
| Deutsch (немецкий) | [README.de.md](README.de.md) |
| Español (испанский) | [README.es.md](README.es.md) |
| Français (французский) | [README.fr.md](README.fr.md) |
| हिन्दी (хинди) | [README.hi.md](README.hi.md) |
| Bahasa Indonesia (индонезийский) | [README.id.md](README.id.md) |
| 日本語 (японский) | [README.ja.md](README.ja.md) |
| 한국어 (корейский) | [README.ko.md](README.ko.md) |
| Português (португальский) | [README.pt.md](README.pt.md) |
| Русский | [README.ru.md](README.ru.md) |
| Türkçe (турецкий) | [README.tr.md](README.tr.md) |
| اردو (урду) | [README.ur.md](README.ur.md) |
| Tiếng Việt (вьетнамский) | [README.vi.md](README.vi.md) |
| 简体中文 (китайский упрощённый) | [README.zh.md](README.zh.md) |

Само приложение говорит на 38 языках. Каждый перевод сохраняет небольшой **глоссарий технических терминов** (названия приложения и платформ, `winget`, `AppImage`, `20-20-20 rule`, сочетания клавиш и подобное) в оригинальном виде, чтобы команды оставались копируемыми, а термины — находимыми в поиске. Общий глоссарий — в [docs/readme/GLOSSARY.md](GLOSSARY.md).

Видите перевод, который можно улучшить, или вашего языка не хватает? [Откройте issue](https://github.com/nomandhoni-cs/blink-eye/issues) или pull request — переводы особенно приветствуются.

## 🛠️ Сборка из исходников

Blink Eye — приложение [Tauri](https://tauri.app): веб-фронтенд с бэкендом на Rust.

### Предварительные требования

| Инструмент | Для чего | Установка |
| --- | --- | --- |
| **Bun** | Пакетный менеджер JavaScript и скрипты | [bun.sh](https://bun.sh) |
| **Rust** (stable, с `cargo`) | Сборка десктопного бэкенда | [rustup.rs](https://rustup.rs) |

Для сборки в Linux дополнительно нужны обычные системные пакеты Tauri (`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev` и другие).

### Запустить десктоп-приложение в режиме разработки

```console
git clone https://github.com/nomandhoni-cs/blink-eye.git
cd blink-eye
bun install
bun run tauri dev
```

### Собрать установщик для продакшена

```console
bun run tauri build
```

Установщики окажутся в `src-tauri/target/release/bundle/`.

### Работа над сайтом

Сайт [blinkeye.app](https://blinkeye.app) живёт в [`website/`](../../website) и собран на Next.js, Tailwind CSS и next-intl.

```console
cd website
bun install
bun run dev
```

## 🤝 Участие в проекте

Вклад приветствуется! Открывайте [issues](https://github.com/nomandhoni-cs/blink-eye/issues) и присылайте pull request'ы. Особенно ценные вклады — улучшение обзора, расширение настроек и **добавление или улучшение переводов**.

Пошаговые инструкции — в [CONTRIBUTING.md](../../CONTRIBUTING.md).

## 📄 Лицензия

- **GNU General Public License v3 + дополнительные коммерческие ограничения** для open source. См. [LICENSE](../../LICENSE).
- **Коммерческая лицензия** для бизнеса. Свяжитесь с [Dhoni Labs](https://github.com/DhoniLabs) по адресу [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20Commercial%20License) или см. [COMMERCIAL_LICENSE.txt](../../COMMERCIAL_LICENSE.txt).

## 💬 Контакты и поддержка

По вопросам и поддержке пишите [Dhoni Labs](https://github.com/DhoniLabs):

- E-mail: [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20)
- Twitter: [@nomandhoni](https://twitter.com/nomandhoni/)

Если Blink Eye помогает вашим глазам, поддержите разработчика [чашкой кофе](https://www.buymeacoffee.com/nomandhoni) ☕ или приобретите [лицензию Premium](https://blinkeye.app/en/pricing). Так проект остаётся живым и бесплатным.

<div align="center">
  <sub>Сделано с ❤️ командой <a href="https://github.com/DhoniLabs">Dhoni Labs</a> и участниками со всего мира.</sub>
</div>
