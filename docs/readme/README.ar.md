<div align="center">

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/logo.png" alt="شعار Blink Eye" width="96" />

# Blink Eye

**تطبيق مفتوح المصدر للعناية بالعيون وتذكيرك بالاستراحات على Windows وmacOS وLinux**

Blink Eye هو تطبيق بسيط للعناية بالعيون يقلل إجهاد العين الرقمي (digital eye strain) أثناء الجلسات الطويلة أمام الشاشة، ويعمل في الوقت ذاته كتذكير بالاستراحات. يتبع **قاعدة 20-20-20 (20-20-20 rule)**: كل 20 دقيقة يغطي شاشتك بعدّ تنازلي بملء الشاشة كي تنظر إلى البعيد، وتطرف، وتمدد جسمك.

<kbd>Ctrl+Space</kbd> يغلق شاشة التوقف · الضغطان على <kbd>Esc</kbd> يتجاوزان الاستراحة · 38 لغة مدمجة

<p>
  <strong>🌍 اقرأني بلغتك:</strong>
  <a href="../../README.md">English</a> ·
  <strong>العربية</strong> ·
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
  <a href="README.zh.md">简体中文</a>
</p>

[![أحدث إصدار](https://img.shields.io/github/v/release/nomandhoni-cs/blink-eye?label=release&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases/latest)
[![التنزيلات](https://img.shields.io/github/downloads/nomandhoni-cs/blink-eye/total?label=downloads&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases)
![المنصات](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)
[![الترخيص](https://img.shields.io/badge/license-GPL--3.0%20%2B%20commercial%20restrictions-blue)](../../LICENSE)
[![النجوم](https://img.shields.io/github/stars/nomandhoni-cs/blink-eye?color=fe4c55&logo=github)](https://github.com/nomandhoni-cs/blink-eye/stargazers)
[![المساهمون](https://img.shields.io/github/contributors/nomandhoni-cs/blink-eye?color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/graphs/contributors)

<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-windows.ar.svg" alt="تنزيل Blink Eye لنظام Windows" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-macos.ar.svg" alt="تنزيل Blink Eye لنظام macOS" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-linux.ar.svg" alt="تنزيل Blink Eye لنظام Linux" height="88"></a>

**[الموقع](https://blinkeye.app)** · **[التنزيل](https://blinkeye.app/en/download)** · **[سجل التغييرات](https://blinkeye.app/en/changelog)** · **[المساهمة](../../CONTRIBUTING.md)** · **[التبرع](https://www.buymeacoffee.com/nomandhoni)**

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/banner-reminder-popup.gif" width="100%" alt="لوحة تحكم Blink Eye على macOS، ثم ينبثق فوق العمل الجاري تذكير كامل الشاشة بالاستراحة مع عدّ تنازلي مدته 20 ثانية." />

</div>

> [!NOTE]
> Blink Eye مجاني ومفتوح المصدر. ترخيص **Premium** بدفعة واحدة يفتح المزايا الإضافية (مجموعة السمات الكاملة، شاشات التوقف، إحصاءات وقت الاستخدام، إعداد يوم العمل، الخلفيات عبر شاشات متعددة) ويدعم مباشرةً مطوّرًا مستقلًا. انظر [الترخيص](#-الترخيص).

## ✨ لماذا Blink Eye؟

Blink Eye هو تطبيق مفتوح المصدر لتذكيرك بالاستراحات على Windows وmacOS وLinux. وفقًا للجدول الذي تختاره، يعرض استراحة بملء الشاشة (full-screen break) مع عدّ تنازلي مدته 20 ثانية، لتصلك استراحة حقيقية للعين بدلًا من إشعار يتم تجاهله. مبني بتقنية Tauri، لذا فهو خفيف بما يكفي للعمل طوال اليوم. صُمم للمطورين وموظفي المكاتب والطلاب وكل من يقضي ساعات طويلة أمام الشاشة.

- **🫁 استراحات صحية افتراضيًا.** استراحة بملء الشاشة بعدّ واضح تصل وفق جدولك. في منتصف مهمة؟ تجاوزها بضغطتين متتاليتين على <kbd>Esc</kbd> (معطّل في **الوضع الصارم**)، واقفل جهازك مباشرة من شاشة الاستراحة.
- **🎨 استراحات تناسب مزاجك.** اختر سمة تذكير، واكتب نص التذكير الخاص بك، وأضف شاشات توقف متحركة للاستراحات الأطول.
- **📊 افهم عاداتك أمام الشاشة.** تعرض لوحة التحكم الاستراحة القادمة وتقريرًا أسبوعيًا للاستراحات وسلاسل الاستراحات المتتالية وإحصاءات وقت الشاشة (screen time).
- **🧩 مدمج لا مُضاف من الخارج.** تشغيل تلقائي عند بدء النظام، وخلفيات عبر شاشات متعددة، وتذكيرات بالمهام، وتحديثات من داخل التطبيق، وواجهة بـ 38 لغة.

## 📥 التنزيل والتثبيت

أحدث إصدار: **[v2.9.4](https://github.com/nomandhoni-cs/blink-eye/releases/tag/v2.9.4)** (ديسمبر 2026). الروابط أدناه مثبّتة على هذا الإصدار؛ للإصدارات الأحدث راجع دائمًا صفحة [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) أو ثبّت عبر `winget` الذي يبقى محدّثًا.

| المنصة | المثبّت | التنزيل |
| --- | --- | --- |
| **Windows** 10 / 11 (x64) | المثبّت (الموصى به) | [Blink.Eye_2.9.4_x64-setup.exe](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe) |
| | حزمة MSI | [Blink.Eye_2.9.4_x64_en-US.msi](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64_en-US.msi) |
| **macOS** 11+ | Apple Silicon | [Blink.Eye_2.9.4_aarch64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg) |
| | Intel | [Blink.Eye_2.9.4_x64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64.dmg) |
| **Linux** x64 | AppImage (محمول) | [Blink.Eye_2.9.4_amd64.AppImage](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage) |
| | Debian / Ubuntu | [Blink.Eye_2.9.4_amd64.deb](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.deb) |
| | Fedora / RHEL / openSUSE | [Blink.Eye-2.9.4-1.x86_64.rpm](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye-2.9.4-1.x86_64.rpm) |

على macOS، افتح ملف `.dmg` واسحب **Blink Eye** إلى مجلد التطبيقات.

**مدير الحزم في Windows:**

```console
winget install NomanDhoni.BlinkEye
```

تبقى جميع المثبّتات السابقة متاحة على صفحة [Releases](https://github.com/nomandhoni-cs/blink-eye/releases).

## 🚀 المزايا

| | |
| --- | --- |
| 🔔 **مؤقّتات تذكير قابلة للتخصيص** | اختر فترة التذكير ومدة الاستراحة بما يناسب إيقاعك. |
| 🖼️ **سمات التذكير (Reminder Themes)** | استراحات بملء الشاشة مع خلفيات متنوعة، من شاشة داكنة بسيطة إلى تدرجات متحركة. المجموعة الكاملة جزء من Premium. |
| ⌨️ **الإلغاء بالمفتاح (Escape-to-skip)** | تجاوز الاستراحة بضغطتين على <kbd>Esc</kbd> عندما تكون في منتصف مهمة. راجع [Escape-to-skip](../escape-to-skip.md). |
| 🔒 **قفل الجهاز من شاشة الاستراحة** | اقفل حاسوبك دون مغادرة شاشة الاستراحة (macOS، Windows، Linux). راجع [Lock screen](../lock-screen.md). |
| 🖥️ **شاشات متعددة (Multi-Monitor)** | اعرض خلفية الاستراحة على كل الشاشات المتصلة (Premium). |
| 💼 **إعداد يوم العمل (Workday Setup)** | حدّد ساعات عملك بحيث تظهر التذكيرات فقط أثناء العمل الفعلي (Premium). |
| 📊 **وقت الاستخدام (Usage Time)** | إحصاءات يومية وأسبوعية وإجمالية لوقت الشاشة (Premium). |
| ✅ **تذكيرات المهام** | احتفظ بقائمة مهام واحصل على تذكيرات بالمهام المعلّقة أثناء الاستراحات (Premium). |
| 🔇 **أصوات مخصصة** | اختر أصواتك الخاصة للتذكير ونهاية الاستراحة (Premium). |
| 🚀 **تشغيل تلقائي** | يبدأ Blink Eye تلقائيًا عند تسجيل الدخول. |
| 🌐 **38 لغة** | الواجهة متوفرة بـ 38 لغة، من العربية إلى الفيتنامية، بما في ذلك الكتابات من اليمين إلى اليسار. |
| 🔄 **تحديثات مدمجة** | تلقَ إشعارات بالإصدارات الجديدة وحدّث من داخل التطبيق. |

### شاشات استراحة تناسب مزاجك

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-themes.webp" width="100%" alt="منتقي سمات التذكير في Blink Eye مع أنماط خلفيات مثل Default وAurora وFree Sprit وBouncy Balls." />

| | | |
| --- | --- | --- |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-default.webp" width="100%" alt="شاشة استراحة بنمط Default." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-aurora.webp" width="100%" alt="شاشة استراحة بنمط Aurora." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-meteor.webp" width="100%" alt="شاشة استراحة بنمط Shooting Meteor." /> |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-freesprit.webp" width="100%" alt="شاشة استراحة بنمط Free Sprit." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-galaxy.webp" width="100%" alt="شاشة استراحة بنمط Galaxy." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-silk.webp" width="100%" alt="شاشة استراحة بنمط Silk." /> |

### شاشات توقف للاستراحات الأطول

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/screen-savers.webp" width="100%" alt="معرض شاشات التوقف في Blink Eye مع خلفيات متحركة مثل Aurora وBeam of Life وShooting Meteor." />

### استراحة تشبه رحلة قصيرة

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/break-screen.webp" width="100%" alt="حاسوب محمول يعرض استراحة Blink Eye بملء الشاشة مع مشهد غروب وحلقة عدّ تنازلي على شكل عين." />

## ⏱️ قاعدة 20-20-20 (20-20-20 rule)

**قاعدة 20-20-20** هي إرشاد لتقليل إجهاد العين الناتج عن التحديق في الشاشات فترات طويلة: بعد كل **20 دقيقة** أمام الشاشة، خذ **استراحة 20 ثانية** ووجّه عينيك إلى شيء يبعد **20 قدمًا (6 أمتار)** على الأقل. Blink Eye يؤتمت القاعدة: يذكّرك بالفترة التي تختارها ويعدّ استراحتك تنازليًا بملء الشاشة.

| الفائدة | كيف يساعد Blink Eye |
| --- | --- |
| **يقلل إجهاد العين** | الاستراحات المجدولة بملء الشاشة تمنع تعب العين الناتجة عن شاشة لا تتوقف. |
| **يقي من جفاف العين** | النظر إلى البعيد يزيد معدل الطرف، فتبقى العينان رطبتين. |
| **يحسّن التركيز** | الاستراحات القصيرة المنتظمة تُبقي الإجهاد الذهني والاحتراق منخفضين في الجلسات الطويلة. |
| **يرفع الإنتاجية** | سلاسل الاستراحات والتقرير الأسبوعي يحوّلان العادات الصحية إلى روتين مرئي. |
| **يدعم إدارة الوقت** | إعداد يوم العمل يبقي التذكيرات داخل ساعات عملك، فتصل الراحة حيث ينبغي. |
| **يتلاءم مع أسلوب عملك** | كل فترة ومدة وسمة وصوت قابلة للتخصيص، من سباقات بأسلوب Pomodoro إلى جداول مسترخية. |

## ❓ الأسئلة الشائعة

<details>
<summary><b>ما هو Blink Eye؟</b></summary>

Blink Eye هو تطبيق مجاني ومفتوح المصدر للعناية بالعيون وتذكيرك بالاستراحات على Windows وmacOS وLinux. يعرض عدًّا تنازليًا بملء الشاشة في الفترة التي تختارها (قاعدة 20-20-20 افتراضيًا)، ويتتبع وقت الشاشة، ويذكّرك بالنظر إلى البعيد والطرف والمدّ.
</details>

<details>
<summary><b>هل Blink Eye تطبيق تذكير بالاستراحات أم تطبيق للعناية بالعيون؟</b></summary>

كلاهما. Blink Eye تطبيق تذكير بالاستراحات: يجدول استراحات بملء الشاشة في الفترة التي تختارها، مثل أدوات تذكير بالاستراحات أثناء العمل الأخرى. وتخصصه داخل هذا النوع هو العناية بالعيون، فكل استراحة تتبع قاعدة 20-20-20 وتذكّرك بالطرف وإعادة التركيز. إن كنت تبحث عن تذكير بالاستراحات أو عن العناية بالعيون، فالتطبيق واحد.
</details>

<details>
<summary><b>هل Blink Eye مجاني؟</b></summary>

نعم. Blink Eye مفتوح المصدر تحت GPLv3 مع قيود تجارية إضافية، ووظائف التذكير بالاستراحات الأساسية مجانية للأبد. ترخيص Premium اختياري بدفعة واحدة يفتح مزايا مثل مجموعة السمات الكاملة وشاشات التوقف وإحصاءات وقت الاستخدام وإعداد يوم العمل والخلفيات عبر شاشات متعددة، ويدعم المطوّر.
</details>

<details>
<summary><b>ما هي قاعدة 20-20-20؟</b></summary>

كل 20 دقيقة، انظر إلى شيء يبعد 20 قدمًا (نحو 6 أمتار) على الأقل لمدة 20 ثانية. إرشاد واسع الانتشار لتقليل إجهاد العين الرقمي. Blink Eye يؤتمته باستراحات بملء الشاشة وفق جدول.
</details>

<details>
<summary><b>ما المنصات المدعومة؟</b></summary>

Windows 10 و11 (مثبّت EXE أو حزمة MSI)، وmacOS 11 فأحدث (DMG لمعالجات Apple Silicon وIntel)، وLinux (AppImage وحزم DEB وRPM). على Windows يمكنك أيضًا التثبيت بأمر <code>winget install NomanDhoni.BlinkEye</code>.
</details>

<details>
<summary><b>كيف أغيّر وتيرة التذكيرات؟</b></summary>

افتح <b>إعدادات التذكير</b> في لوحة التحكم وحدّد فترة التذكير ومدة الاستراحة. يمكنك أيضًا تمكين الوضع الصارم هناك، الذي يزيل زر التجاوز أثناء الاستراحات.
</details>

<details>
<summary><b>هل يمكنني تجاوز استراحة؟</b></summary>

نعم، ما لم يكن الوضع الصارم مفعّلًا. عند السماح بالتجاوز، اضغط <kbd>Esc</kbd> مرتين في شاشة الاستراحة لتعود إلى العمل. راجع [Escape-to-skip](../escape-to-skip.md).
</details>

<details>
<summary><b>هل يتوفر Blink Eye بلغتي؟</b></summary>

واجهة التطبيق متوفرة بـ 38 لغة، بما فيها الكتابات من اليمين إلى اليسار مثل العربية والفارسية والأردية والعبرية. اختر لغتك أثناء التهيئة الأولى أو لاحقًا من الإعدادات. هذا الـ README مترجم إلى 16 لغة، مسرودة في القسم أدناه.
</details>

## 🌍 اقرأني بلغتك

| اللغة | الملف |
| --- | --- |
| English (الإنجليزية) | [README.md](../../README.md) |
| العربية | [README.ar.md](README.ar.md) |
| বাংলা (البنغالية) | [README.bn.md](README.bn.md) |
| Deutsch (الألمانية) | [README.de.md](README.de.md) |
| Español (الإسبانية) | [README.es.md](README.es.md) |
| Français (الفرنسية) | [README.fr.md](README.fr.md) |
| हिन्दी (الهندية) | [README.hi.md](README.hi.md) |
| Bahasa Indonesia (الإندونيسية) | [README.id.md](README.id.md) |
| 日本語 (اليابانية) | [README.ja.md](README.ja.md) |
| 한국어 (الكورية) | [README.ko.md](README.ko.md) |
| Português (البرتغالية) | [README.pt.md](README.pt.md) |
| Русский (الروسية) | [README.ru.md](README.ru.md) |
| Türkçe (التركية) | [README.tr.md](README.tr.md) |
| اردو (الأردية) | [README.ur.md](README.ur.md) |
| Tiếng Việt (الفيتنامية) | [README.vi.md](README.vi.md) |
| 简体中文 (الصينية المبسطة) | [README.zh.md](README.zh.md) |

التطبيق نفسه يتحدث 38 لغة. تحفظ كل ترجمة **مسرد مصطلحات تقنية** صغيرًا (أسماء التطبيق والمنصات، `winget`، `AppImage`، `20-20-20 rule`، اختصارات لوحة المفاتيح ونحوها) بصيغته الأصلية، لتبقى الأوامر قابلة للنسخ والمصطلحات قابلة للبحث. المسرد المشترك في [docs/readme/GLOSSARY.md](GLOSSARY.md).

هل لاحظت ترجمة تحتاج تحسينًا، أو لغتك غير متوفرة؟ [افتح issue](https://github.com/nomandhoni-cs/blink-eye/issues) أو pull request. مساهمات الترجمة موضع ترحيب خاص.

## 🛠️ البناء من المصدر

Blink Eye هو تطبيق [Tauri](https://tauri.app): واجهة ويب مع خلفية بلغة Rust.

### المتطلبات المسبقة

| الأداة | تُستخدم لـ | التثبيت |
| --- | --- | --- |
| **Bun** | مدير حزم JavaScript والسكربتات | [bun.sh](https://bun.sh) |
| **Rust** (stable، مع `cargo`) | بناء خلفية تطبيق سطح المكتب | [rustup.rs](https://rustup.rs) |

تحتاج بناءات Linux إضافةً إلى حزم Tauri النظامية المعتادة (`libwebkit2gtk-4.1-dev` و`libappindicator3-dev` و`librsvg2-dev` وغيرها).

### تشغيل تطبيق سطح المكتب في وضع التطوير

```console
git clone https://github.com/nomandhoni-cs/blink-eye.git
cd blink-eye
bun install
bun run tauri dev
```

### بناء مثبّت للإصدار النهائي

```console
bun run tauri build
```

توضع المثبّتات في `src-tauri/target/release/bundle/`.

### العمل على الموقع

موقع [blinkeye.app](https://blinkeye.app) موجود في [`website/`](../../website) ومبني بـ Next.js وTailwind CSS وnext-intl.

```console
cd website
bun install
bun run dev
```

## 🤝 المساهمة

المساهمات موضع ترحيب! افتح [issues](https://github.com/nomandhoni-cs/blink-eye/issues) أو أرسل pull requests. تُقدَّر مساهمات تحسين لوحة التحكم وإضافة التخصيص و**إضافة الترجمات أو تحسينها** تقديرًا خاصًا.

اتبع [CONTRIBUTING.md](../../CONTRIBUTING.md) للتعليمات خطوة بخطوة.

## 📄 الترخيص

- **GNU General Public License v3 + قيود تجارية إضافية** للاستخدام مفتوح المصدر. انظر [LICENSE](../../LICENSE).
- **ترخيص تجاري** للاستخدام التجاري. تواصل مع [Dhoni Labs](https://github.com/DhoniLabs) على [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20Commercial%20License) أو راجع [COMMERCIAL_LICENSE.txt](../../COMMERCIAL_LICENSE.txt).

## 💬 التواصل والدعم

للاستفسارات والدعم، راسل [Dhoni Labs](https://github.com/DhoniLabs):

- البريد الإلكتروني: [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20)
- تويتر: [@nomandhoni](https://twitter.com/nomandhoni/)

إن كان Blink Eye يريح عينيك، ففكر في [إهداء المطوّر فنجان قهوة](https://www.buymeacoffee.com/nomandhoni) ☕ أو شراء [ترخيص Premium](https://blinkeye.app/en/pricing). بهما يبقى المشروع حيًا ومجانيًا.

<div align="center">
  <sub>صُنع بـ ❤️ من <a href="https://github.com/DhoniLabs">Dhoni Labs</a> ومساهمين من أنحاء العالم.</sub>
</div>
