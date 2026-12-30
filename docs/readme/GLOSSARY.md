# README Translation Glossary

This glossary keeps the localized READMEs (`docs/readme/README.*.md`) consistent
with each other **and with the app itself**. It is the authoritative reference for
how technical terms are handled in every language.

## The three golden rules

1. **Match the app.** If the Blink Eye UI already translates a feature name, the
   README uses exactly the same wording. The table below is taken from
   `src/i18n/locales/<locale>.json`, so it reflects what users actually see on
   screen. When a feature name changes in the app, update the table here and in
   the affected READMEs in the same pull request.

2. **Never translate commands, code, and file names.** Everything a reader might
   copy-paste stays verbatim: `winget install NomanDhoni.BlinkEye`, `bun run
   tauri dev`, `Blink.Eye_2.9.4_x64-setup.exe`, URLs, keyboard shortcuts
   (<kbd>Esc</kbd>, <kbd>Ctrl+Space</kbd>), and license identifiers (`GPLv3`).

3. **Introduce, then abbreviate.** An English term with no established
   translation is written as *Localized explanation (English term)* on first
   use, then the English term alone afterwards. Example (German):
   "Die **20-20-20-Regel (20-20-20 rule)** …" → "… hält dich an der
   20-20-20 rule fest."

## Term handling by category

| Category | Handling | Examples |
| --- | --- | --- |
| Product and brand names | Never translated | Blink Eye, Dhoni Labs, blinkeye.app, Buy Me a Coffee |
| Platform and technology names | Never translated | Windows, macOS, Linux, Apple Silicon, Intel, GitHub, Tauri, Rust, Bun, Next.js, Tailwind CSS, next-intl |
| Package formats and tools | Never translated | winget, EXE, MSI, DMG, AppImage, DEB, RPM, GPLv3, Premium |
| Generic computing words | Translate normally | screen, display, keyboard, settings, download, installer |
| Domain words without a native equivalent | Translate + English in parentheses on first use | 20-20-20 rule, digital eye strain, screen time, break reminder, full-screen break |
| App feature names | Copy from the app UI (table below) | Reminder Settings, Screen Savers, Strict Mode, … |
| Numbers and units | Keep Western digits; localize units only when the phrase demands it | 20 seconds, 20 feet (6 meters), v2.9.4 |

## Structure rules for every translation

- The section order, headings and emojis mirror the English master `README.md`
  exactly (only the heading text is translated).
- Images are referenced with the **absolute master-branch URL**
  (`https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/…`),
  never relative paths, so they render correctly from any folder.
- Download badges use the localized variants
  `badge-download-<platform>.<locale>.svg`; the platform name under the CTA
  stays in Latin script.
- Image `alt` text is translated too, since alt text is SEO surface rather than boilerplate.
- The language switcher row stays at the top; the current language is unlinked.
- Download links, stats numbers, and the version-pinned release URLs are
  byte-identical to the English master. When the master updates its pinned
  version, every translation updates that link in the same pull request.

## Feature-name table (from the app locales)

| README | Dashboard | Reminder Settings | Reminder Themes | Screen Savers | Usage Time | Workday Setup | Multi-Monitor | To-do List | Strict Mode |
|---|---|---|---|---|---|---|---|---|---|
| `en` | Dashboard | Reminder Settings | Reminder Themes | Screen Savers | Usage Time | Workday Setup | Multi-Monitor | Todo List | Strict mode |
| `ar` | لوحة التحكم | إعدادات التذكير | سمات التذكير | شاشات التوقف | وقت الاستخدام | إعداد يوم العمل | شاشات متعددة | قائمة المهام | الوضع الصارم |
| `bn` | ড্যাশবোর্ড | অনুস্মারক সেটিংস | রিমাইন্ডার থিম | স্ক্রিনসেভার | ব্যবহারের সময় | কর্মদিবস সেটআপ | মাল্টি মনিটর | টুডু তালিকা | কঠোর মোড |
| `de` | Übersicht | Erinnerungseinstellungen | Pausen-Designs | Bildschirmschoner | Nutzungszeit | Arbeitstag einrichten | Mehrere Monitore | Aufgabenliste | Strikter Modus |
| `es` | Panel | Ajustes de recordatorio | Temas de descanso | Salvapantallas | Tiempo de uso | Configuración de jornada | Multimonitor | Lista de tareas | Modo estricto |
| `fr` | Tableau de bord | Réglages des rappels | Thèmes de pause | Économiseurs d'écran | Temps d'utilisation | Journée de travail | Multi-écran | Liste de tâches | Mode strict |
| `hi` | डैशबोर्ड | रिमाइंडर सेटिंग्स | रिमाइंडर थीम | स्क्रीनसेवर | उपयोग समय | वर्कडे सेटअप | मल्टी मॉनिटर | टोडो सूची | सख्त मोड |
| `id` | Dasbor | Pengaturan pengingat | Tema Pengingat | Screen Saver | Waktu pakai | Penyiapan Hari Kerja | Multi-monitor | Daftar Tugas | Mode ketat |
| `ja` | ダッシュボード | リマインダー設定 | リマインダーテーマ | スクリーンセーバー | 利用時間 | 稼働日設定 | マルチモニター | ToDo リスト | 厳格モード |
| `ko` | 대시보드 | 알림 설정 | 알림 테마 | 화면 보호기 | 사용 시간 | 근무일 설정 | 다중 모니터 | 할 일 목록 | 엄격 모드 |
| `pt` | Painel | Configurações de lembrete | Temas de pausa | Protectores de ecrã | Tempo de uso | Dia de trabalho | Multimonitor | Lista de tarefas | Modo estrito |
| `ru` | Обзор | Настройки напоминаний | Темы перерывов | Заставки | Время использования | Рабочий день | Несколько мониторов | Список задач | Строгий режим |
| `tr` | Panosu | Hatırlatma ayarları | Mola Temaları | Ekran Koruyucular | Kullanım süresi | Çalışma Günü Kurulumu | Çoklu ekran | Görev Listesi | Katı mod |
| `ur` | ڈیش بورڈ | یاددہانی ترتیبات | یاددہانی تھیمز | اسکرین سیورز | استعمال کا وقت | کام کے دن کی تنصیب | ملٹی مانیٹر | ٹوڈو لسٹ | سخت موڈ |
| `vi` | Bảng điều khiển | Cài đặt nhắc nhở | Chủ đề nhắc nhở | Trình bảo vệ màn hình | Thời gian dùng | Thiết lập ngày làm việc | Đa màn hình | Danh sách việc cần làm | Chế độ nghiêm ngặt |
| `zh` | 仪表盘 | 提醒设置 | 休息主题 | 屏保 | 使用时长 | 工作日设置 | 多显示器 | 待办清单 | 严格模式 |

