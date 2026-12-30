<div align="center">

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/logo.png" alt="Logo de Blink Eye" width="96" />

# Blink Eye

**L'app open source de santé oculaire et de rappels de pause pour Windows, macOS et Linux**

Blink Eye est une app minimaliste de santé oculaire qui réduit la fatigue visuelle numérique (digital eye strain) pendant les longues sessions d'écran et sert aussi de rappel de pause. Elle applique la **règle du 20-20-20 (20-20-20 rule)** : toutes les 20 minutes, un compte à rebours en plein écran recouvre votre écran pour vous faire regarder au loin, cligner des yeux et vous étirer.

<kbd>Ctrl+Space</kbd> ferme un économiseur d'écran · <kbd>Échap</kbd> ×2 passe une pause · 38 langues intégrées

<p>
  <strong>🌍 Lisez-moi dans votre langue :</strong>
  <a href="../../README.md">English</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.bn.md">বাংলা</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <strong>Français</strong> ·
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

[![Dernière version](https://img.shields.io/github/v/release/nomandhoni-cs/blink-eye?label=release&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases/latest)
[![Téléchargements](https://img.shields.io/github/downloads/nomandhoni-cs/blink-eye/total?label=downloads&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases)
![Plateformes](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)
[![Licence](https://img.shields.io/badge/license-GPL--3.0%20%2B%20commercial%20restrictions-blue)](../../LICENSE)
[![Étoiles](https://img.shields.io/github/stars/nomandhoni-cs/blink-eye?color=fe4c55&logo=github)](https://github.com/nomandhoni-cs/blink-eye/stargazers)
[![Contributeurs](https://img.shields.io/github/contributors/nomandhoni-cs/blink-eye?color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/graphs/contributors)

<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-windows.fr.svg" alt="Télécharger Blink Eye pour Windows" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-macos.fr.svg" alt="Télécharger Blink Eye pour macOS" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-linux.fr.svg" alt="Télécharger Blink Eye pour Linux" height="88"></a>

**[Site web](https://blinkeye.app)** · **[Télécharger](https://blinkeye.app/en/download)** · **[Journal des versions](https://blinkeye.app/en/changelog)** · **[Contribuer](../../CONTRIBUTING.md)** · **[Faire un don](https://www.buymeacoffee.com/nomandhoni)**

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/banner-reminder-popup.gif" width="100%" alt="Le tableau de bord de Blink Eye sous macOS, puis un rappel de pause plein écran avec un compte à rebours de 20 secondes qui s'affiche par-dessus le travail en cours." />

</div>

> [!NOTE]
> Blink Eye est gratuit et open source. Une licence **Premium** à paiement unique débloque les extras (la collection complète de thèmes, les économiseurs d'écran, les statistiques de temps d'utilisation, la journée de travail, les fonds multi-écrans) et soutient directement un développeur indépendant. Voir [Licence](#-licence).

## ✨ Pourquoi Blink Eye ?

Blink Eye est une app open source de rappels de pause pour Windows, macOS et Linux. Selon la programmation que vous choisissez, elle affiche une pause en plein écran (full-screen break) avec un compte à rebours de 20 secondes, pour que vos yeux obtiennent une vraie pause au lieu d'une notification ignorée. Construite avec Tauri, elle est assez légère pour tourner toute la journée. Elle s'adresse aux développeurs, aux travailleurs de bureau, aux étudiants et à toute personne qui passe de longues heures devant un écran.

- **🫁 Des pauses saines par défaut.** Une pause en plein écran avec un compte à rebours visible arrive selon votre programmation. En plein travail ? Passez-la avec un double appui sur <kbd>Échap</kbd> (désactivé en **Mode strict**) et verrouillez votre ordinateur directement depuis l'écran de pause.
- **🎨 Des pauses à votre humeur.** Choisissez un thème de pause, rédigez votre propre texte de rappel et ajoutez des économiseurs d'écran animés pour les pauses plus longues.
- **📊 Comprenez vos habitudes d'écran.** Le tableau de bord affiche votre prochaine pause, un rapport hebdomadaire des pauses, vos séries de pauses et vos statistiques de temps d'écran (screen time).
- **🧩 Intégré, pas plaqué.** Lancement au démarrage, fonds multi-écrans, rappels de tâches, mises à jour intégrées et une interface en 38 langues.

## 📥 Téléchargement et installation

Dernière version : **[v2.9.4](https://github.com/nomandhoni-cs/blink-eye/releases/tag/v2.9.4)** (décembre 2026). Les liens ci-dessous pointent vers cette version ; pour des versions plus récentes, consultez la page [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) ou installez via `winget`, qui reste à jour.

| Plateforme | Installateur | Téléchargement |
| --- | --- | --- |
| **Windows** 10 / 11 (x64) | Installateur (recommandé) | [Blink.Eye_2.9.4_x64-setup.exe](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe) |
| | Paquet MSI | [Blink.Eye_2.9.4_x64_en-US.msi](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64_en-US.msi) |
| **macOS** 11+ | Apple Silicon | [Blink.Eye_2.9.4_aarch64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg) |
| | Intel | [Blink.Eye_2.9.4_x64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64.dmg) |
| **Linux** x64 | AppImage (portable) | [Blink.Eye_2.9.4_amd64.AppImage](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage) |
| | Debian / Ubuntu | [Blink.Eye_2.9.4_amd64.deb](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.deb) |
| | Fedora / RHEL / openSUSE | [Blink.Eye-2.9.4-1.x86_64.rpm](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye-2.9.4-1.x86_64.rpm) |

Sur macOS, ouvrez la `.dmg` et glissez **Blink Eye** dans le dossier Applications.

**Gestionnaire de paquets Windows :**

```console
winget install NomanDhoni.BlinkEye
```

Tous les installateurs précédents restent disponibles sur la page [Releases](https://github.com/nomandhoni-cs/blink-eye/releases).

## 🚀 Fonctionnalités

| | |
| --- | --- |
| 🔔 **Minuteurs de rappel personnalisables** | Choisissez l'intervalle de rappel et la durée de pause qui correspondent à votre rythme. |
| 🖼️ **Thèmes de pause (Reminder Themes)** | Des pauses en plein écran avec des fonds thématiques, de l'écran sombre uni aux dégradés animés. La collection complète fait partie de Premium. |
| ⌨️ **Escape-to-skip** | Passez une pause d'un double appui sur <kbd>Échap</kbd> quand vous êtes en plein travail. Voir [Escape-to-skip](../escape-to-skip.md). |
| 🔒 **Verrouillage depuis la pause** | Verrouillez votre ordinateur sans quitter l'écran de pause (macOS, Windows, Linux). Voir [Lock screen](../lock-screen.md). |
| 🖥️ **Multi-écran (Multi-Monitor)** | Affichez le fond de pause sur tous les écrans connectés (Premium). |
| 💼 **Journée de travail (Workday Setup)** | Définissez vos heures de travail pour que les rappels ne sonnent que quand vous travaillez réellement (Premium). |
| 📊 **Temps d'utilisation (Usage Time)** | Statistiques de temps d'écran quotidiennes, hebdomadaires et cumulées (Premium). |
| ✅ **Rappels de tâches** | Gardez une liste de tâches et recevez des rappels pendant les pauses (Premium). |
| 🔇 **Sons personnalisés** | Choisissez vos propres sons de rappel et de fin de pause (Premium). |
| 🚀 **Lancement au démarrage** | Blink Eye démarre automatiquement à la connexion. |
| 🌐 **38 langues** | L'interface existe en 38 langues, de l'arabe au vietnamien, écritures de droite à gauche comprises. |
| 🔄 **Mises à jour intégrées** | Soyez averti des nouvelles versions et mettez à jour depuis l'app. |

### Des écrans de pause à votre humeur

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-themes.webp" width="100%" alt="Sélecteur de thèmes de pause de Blink Eye avec des styles de fond tels que Default, Aurora, Free Sprit et Bouncy Balls." />

| | | |
| --- | --- | --- |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-default.webp" width="100%" alt="Écran de pause avec le thème Default." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-aurora.webp" width="100%" alt="Écran de pause avec le thème Aurora." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-meteor.webp" width="100%" alt="Écran de pause avec le thème Shooting Meteor." /> |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-freesprit.webp" width="100%" alt="Écran de pause avec le thème Free Sprit." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-galaxy.webp" width="100%" alt="Écran de pause avec le thème Galaxy." /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-silk.webp" width="100%" alt="Écran de pause avec le thème Silk." /> |

### Des économiseurs d'écran pour les pauses plus longues

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/screen-savers.webp" width="100%" alt="Galerie d'économiseurs d'écran de Blink Eye avec des fonds animés comme Aurora, Beam of Life et Shooting Meteor." />

### Une pause qui ressemble à une petite évasion

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/break-screen.webp" width="100%" alt="Un ordinateur portable affichant une pause plein écran de Blink Eye avec une scène de coucher de soleil et un anneau de compte à rebours en forme d'œil." />

## ⏱️ La règle du 20-20-20 (20-20-20 rule)

La **règle du 20-20-20** est une recommandation contre la fatigue visuelle due à un regard prolongé sur les écrans : toutes les **20 minutes** passées devant un écran, vous devriez prendre une **pause de 20 secondes** en fixant un point situé à au moins **20 pieds (6 mètres)**. Blink Eye automatise la règle : il vous rappelle à l'intervalle choisi et compte la pause en plein écran.

| Bénéfice | Comment Blink Eye aide |
| --- | --- |
| **Réduit la fatigue visuelle** | Des pauses en plein écran planifiées évitent les yeux fatigués d'un écran jamais interrompu. |
| **Prévient les yeux secs** | Regarder au loin fait cligner des yeux plus souvent, ce qui garde les yeux hydratés. |
| **Améliore la concentration** | Des pauses courtes et régulières limitent la fatigue mentale et le burnout lors des longues sessions. |
| **Stimule la productivité** | Les séries de pauses et le rapport hebdomadaire transforment les bonnes habitudes en routine visible. |
| **Aide à gérer son temps** | La journée de travail garde les rappels dans vos heures de travail, pour que le repos tombe où il faut. |
| **S'adapte à votre flux** | Chaque intervalle, durée, thème et son est personnalisable, des sprints façon Pomodoro aux plannings détendus. |

## ❓ Questions fréquentes

<details>
<summary><b>Qu'est-ce que Blink Eye ?</b></summary>

Blink Eye est une app gratuite et open source de santé oculaire et de rappels de pause pour Windows, macOS et Linux. Elle affiche un compte à rebours en plein écran à l'intervalle choisi (la 20-20-20 rule par défaut), mesure votre temps d'écran et vous rappelle de regarder au loin, cligner des yeux et vous étirer.
</details>

<details>
<summary><b>Blink Eye est-il une application de rappel de pause ou de santé oculaire ?</b></summary>

Les deux. Blink Eye est une application de rappel de pause : elle planifie des pauses plein écran à l'intervalle de votre choix, comme le font les autres rappels de pause au travail. Sa spécialité dans ce genre est la santé oculaire : chaque pause suit la 20-20-20 rule et vous invite à cligner des yeux et à regarder au loin. Que vous cherchiez un rappel de pause ou un rappel de santé oculaire, c'est la même app.
</details>

<details>
<summary><b>Blink Eye est-il gratuit ?</b></summary>

Oui. Blink Eye est open source sous GPLv3 avec des restrictions commerciales supplémentaires, et les fonctions essentielles de rappel de pause sont gratuites pour toujours. Une licence Premium optionnelle à paiement unique débloque des extras comme la collection complète de thèmes, les économiseurs d'écran, les statistiques de temps d'utilisation, la journée de travail et les fonds multi-écrans, tout en soutenant le développeur.
</details>

<details>
<summary><b>Qu'est-ce que la règle du 20-20-20 ?</b></summary>

Toutes les 20 minutes, regardez quelque chose situé à au moins 20 pieds (environ 6 mètres) pendant 20 secondes. C'est une recommandation largement citée contre la fatigue visuelle numérique. Blink Eye l'automatise avec des pauses en plein écran planifiées.
</details>

<details>
<summary><b>Quelles plateformes sont prises en charge ?</b></summary>

Windows 10 et 11 (installateur EXE ou paquet MSI), macOS 11 ou ultérieur (DMG pour Apple Silicon et Intel) et Linux (AppImage et paquets DEB et RPM). Sous Windows, vous pouvez aussi l'installer avec <code>winget install NomanDhoni.BlinkEye</code>.
</details>

<details>
<summary><b>Comment changer la fréquence des rappels ?</b></summary>

Ouvrez les <b>Réglages des rappels</b> dans le tableau de bord et définissez l'intervalle et la durée de pause. Vous pouvez aussi activer le Mode strict, qui retire le bouton de passage pendant les pauses.
</details>

<details>
<summary><b>Peut-on passer une pause ?</b></summary>

Oui, sauf si le Mode strict est activé. Quand le passage est autorisé, appuyez deux fois sur <kbd>Échap</kbd> pendant l'écran de pause pour reprendre le travail. Voir [Escape-to-skip](../escape-to-skip.md).
</details>

<details>
<summary><b>Blink Eye existe-t-il dans ma langue ?</b></summary>

L'interface de l'app existe en 38 langues, avec les écritures de droite à gauche comme l'arabe, le persan, l'urdu et l'hébreu. Choisissez la vôtre à l'onboarding ou plus tard dans les réglages. Ce README est traduit en 16 langues, listées dans la section ci-dessous.
</details>

## 🌍 Lisez-moi dans votre langue

| Langue | Fichier |
| --- | --- |
| English (anglais) | [README.md](../../README.md) |
| العربية (arabe) | [README.ar.md](README.ar.md) |
| বাংলা (bengali) | [README.bn.md](README.bn.md) |
| Deutsch (allemand) | [README.de.md](README.de.md) |
| Español (espagnol) | [README.es.md](README.es.md) |
| Français | [README.fr.md](README.fr.md) |
| हिन्दी (hindi) | [README.hi.md](README.hi.md) |
| Bahasa Indonesia (indonésien) | [README.id.md](README.id.md) |
| 日本語 (japonais) | [README.ja.md](README.ja.md) |
| 한국어 (coréen) | [README.ko.md](README.ko.md) |
| Português (portugais) | [README.pt.md](README.pt.md) |
| Русский (russe) | [README.ru.md](README.ru.md) |
| Türkçe (turc) | [README.tr.md](README.tr.md) |
| اردو (urdu) | [README.ur.md](README.ur.md) |
| Tiếng Việt (vietnamien) | [README.vi.md](README.vi.md) |
| 简体中文 (chinois simplifié) | [README.zh.md](README.zh.md) |

L'app parle elle-même 38 langues. Chaque traduction conserve un petit **glossaire de termes techniques** (noms de l'app et des plateformes, `winget`, `AppImage`, `20-20-20 rule`, raccourcis clavier et autres) sous sa forme d'origine, pour que les commandes restent copiables et les termes recherchables. Le glossaire commun se trouve dans [docs/readme/GLOSSARY.md](GLOSSARY.md).

Une traduction à améliorer ou votre langue manquante ? [Ouvrez un issue](https://github.com/nomandhoni-cs/blink-eye/issues) ou une pull request. Les contributions de traduction sont particulièrement bienvenues.

## 🛠️ Compiler depuis les sources

Blink Eye est une app [Tauri](https://tauri.app) : un frontend web avec un backend en Rust.

### Prérequis

| Outil | Utilisé pour | Installation |
| --- | --- | --- |
| **Bun** | Gestionnaire de paquets JavaScript et scripts | [bun.sh](https://bun.sh) |
| **Rust** (stable, avec `cargo`) | Compiler le backend bureau | [rustup.rs](https://rustup.rs) |

Les compilations Linux nécessitent en plus les paquets système habituels de Tauri (`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, etc.).

### Lancer l'app bureau en développement

```console
git clone https://github.com/nomandhoni-cs/blink-eye.git
cd blink-eye
bun install
bun run tauri dev
```

### Compiler un installateur de production

```console
bun run tauri build
```

Les installateurs arrivent dans `src-tauri/target/release/bundle/`.

### Travailler sur le site web

Le site [blinkeye.app](https://blinkeye.app) vit dans [`website/`](../../website) et est construit avec Next.js, Tailwind CSS et next-intl.

```console
cd website
bun install
bun run dev
```

## 🤝 Contribuer

Les contributions sont les bienvenues ! N'hésitez pas à [ouvrir des issues](https://github.com/nomandhoni-cs/blink-eye/issues) ou à soumettre des pull requests. Les contributions qui améliorent le tableau de bord, ajoutent de la personnalisation et **ajoutent ou améliorent des traductions** sont particulièrement appréciées.

Suivez [CONTRIBUTING.md](../../CONTRIBUTING.md) pour les instructions pas à pas.

## 📄 Licence

- **GNU General Public License v3 + restrictions commerciales supplémentaires** pour l'usage open source. Voir [LICENSE](../../LICENSE).
- **Licence commerciale** pour un usage professionnel. Contactez [Dhoni Labs](https://github.com/DhoniLabs) à [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20Commercial%20License) ou consultez [COMMERCIAL_LICENSE.txt](../../COMMERCIAL_LICENSE.txt).

## 💬 Contact et assistance

Pour toute demande et assistance, contactez [Dhoni Labs](https://github.com/DhoniLabs) :

- E-mail : [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20)
- Twitter : [@nomandhoni](https://twitter.com/nomandhoni/)

Si Blink Eye fait du bien à vos yeux, pensez à [offrir un café au développeur](https://www.buymeacoffee.com/nomandhoni) ☕ ou à prendre une [licence Premium](https://blinkeye.app/en/pricing). C'est ce qui garde le projet vivant et gratuit.

<div align="center">
  <sub>Fait avec ❤️ par <a href="https://github.com/DhoniLabs">Dhoni Labs</a> et des contributeurs du monde entier.</sub>
</div>
