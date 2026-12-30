<div align="center">

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/logo.png" alt="Blink Eye のロゴ" width="96" />

# Blink Eye

**Windows・macOS・Linux 向けのオープンソース・アイケア＆休憩リマインダー**

Blink Eye は、長時間の画面作業で目が疲れるのを防ぐミニマルなアイケアアプリで、休憩リマインダーとしても使えます。**20-20-20 ルール（20-20-20 rule）**に従い、20 分ごとに全画面のカウントダウンが画面を覆い、遠くを見る・まばたきする・ストレッチするきっかけを作ります。

<kbd>Ctrl+Space</kbd> でスクリーンセーバーを閉じる · <kbd>Esc</kbd> ×2 で休憩をスキップ · 38 言語を内蔵

<p>
  <strong>🌍 他の言語で読む:</strong>
  <a href="../../README.md">English</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.bn.md">বাংলা</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <strong>日本語</strong> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.pt.md">Português</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ur.md">اردو</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.zh.md">简体中文</a>
</p>

[![最新リリース](https://img.shields.io/github/v/release/nomandhoni-cs/blink-eye?label=release&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases/latest)
[![ダウンロード数](https://img.shields.io/github/downloads/nomandhoni-cs/blink-eye/total?label=downloads&color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/releases)
![対応プラットフォーム](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)
[![ライセンス](https://img.shields.io/badge/license-GPL--3.0%20%2B%20commercial%20restrictions-blue)](../../LICENSE)
[![スター](https://img.shields.io/github/stars/nomandhoni-cs/blink-eye?color=fe4c55&logo=github)](https://github.com/nomandhoni-cs/blink-eye/stargazers)
[![コントリビューター](https://img.shields.io/github/contributors/nomandhoni-cs/blink-eye?color=fe4c55)](https://github.com/nomandhoni-cs/blink-eye/graphs/contributors)

<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-windows.ja.svg" alt="Windows 版 Blink Eye をダウンロード" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-macos.ja.svg" alt="macOS 版 Blink Eye をダウンロード" height="88"></a>
&nbsp;
<a href="https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage"><img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/badge-download-linux.ja.svg" alt="Linux 版 Blink Eye をダウンロード" height="88"></a>

**[ウェブサイト](https://blinkeye.app)** · **[ダウンロード](https://blinkeye.app/en/download)** · **[変更履歴](https://blinkeye.app/en/changelog)** · **[コントリビュート](../../CONTRIBUTING.md)** · **[寄付](https://www.buymeacoffee.com/nomandhoni)**

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/banner-reminder-popup.gif" width="100%" alt="macOS の Blink Eye ダッシュボード。作業中の画面に、20 秒のカウントダウン付きフルスクリーンの休憩リマインダーがポップアップで表示されます。" />

</div>

> [!NOTE]
> Blink Eye は無料・オープンソースです。買い切りの **Premium** ライセンスを購入すると、テーマコレクション全種・スクリーンセーバー・利用時間の統計・稼働日設定・マルチモニター背景がアンロックされ、個人開発者の支援にもなります。詳しくは [ライセンス](#-ライセンス) をご覧ください。

## ✨ Blink Eye の特徴

Blink Eye は Windows・macOS・Linux 向けのオープンソース休憩リマインダーです。自分で設定したスケジュールに従って、20 秒のカウントダウン付きの全画面休憩（full-screen break）を表示します。無視されがちな通知ではなく、目を本当に休ませるためのアプリです。Tauri 製なので軽量で、一日中つけっぱなしでも負担になりません。 開発者、オフィスワーカー、学生、そして画面の前で長い時間を過ごすすべての人のために作られています。

- **🫁 健康的な休憩をデフォルトで。** カウントダウン付きの全画面休憩がスケジュールどおりに現れます。作業中なら <kbd>Esc</kbd> の 2 回押しでスキップ（**厳格モード**では無効）でき、休憩画面からそのまま PC をロックすることもできます。
- **🎨 気分に合わせた休憩画面。** リマインダーテーマを選び、リマインダーの文章を自由に書き、長めの休憩にはアニメーションするスクリーンセーバーを追加できます。
- **📊 画面利用の習慣を可視化。** ダッシュボードには次の休憩・週間休憩レポート・連続達成記録・利用時間（screen time）の統計が表示されます。
- **🧩 あとから足すのではなく、最初から内蔵。** 自動起動、マルチモニター対応の背景、タスクリマインダー、アプリ内アップデート、38 言語のインターフェース。

## 📥 ダウンロードとインストール

最新リリース： **[v2.9.4](https://github.com/nomandhoni-cs/blink-eye/releases/tag/v2.9.4)**（2026 年 12 月）。以下のリンクはこのバージョンに固定されています。新しいバージョンは [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) ページを確認するか、常に最新の `winget` でインストールしてください。

| プラットフォーム | インストーラー | ダウンロード |
| --- | --- | --- |
| **Windows** 10 / 11 (x64) | インストーラー（推奨） | [Blink.Eye_2.9.4_x64-setup.exe](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64-setup.exe) |
| | MSI パッケージ | [Blink.Eye_2.9.4_x64_en-US.msi](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64_en-US.msi) |
| **macOS** 11+ | Apple Silicon | [Blink.Eye_2.9.4_aarch64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_aarch64.dmg) |
| | Intel | [Blink.Eye_2.9.4_x64.dmg](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_x64.dmg) |
| **Linux** x64 | AppImage（ポータブル） | [Blink.Eye_2.9.4_amd64.AppImage](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.AppImage) |
| | Debian / Ubuntu | [Blink.Eye_2.9.4_amd64.deb](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye_2.9.4_amd64.deb) |
| | Fedora / RHEL / openSUSE | [Blink.Eye-2.9.4-1.x86_64.rpm](https://github.com/nomandhoni-cs/blink-eye/releases/download/v2.9.4/Blink.Eye-2.9.4-1.x86_64.rpm) |

macOS では `.dmg` を開き、**Blink Eye** をアプリケーションフォルダにドラッグします。

**Windows のパッケージマネージャー:**

```console
winget install NomanDhoni.BlinkEye
```

過去のインストーラーはすべて [Releases](https://github.com/nomandhoni-cs/blink-eye/releases) ページに残っています。

## 🚀 機能

| | |
| --- | --- |
| 🔔 **カスタマイズ可能なリマインダータイマー** | 自分のリズムに合わせてリマインダーの間隔と休憩の長さを設定できます。 |
| 🖼️ **リマインダーテーマ** | 無地の暗い画面からアニメーションするグラデーションまで、テーマ付き背景の全画面休憩。コレクションの全種は Premium の対象です。 |
| ⌨️ **Escape-to-skip** | 作業の途中なら <kbd>Esc</kbd> の 2 回押しで休憩をスキップ。詳しくは [Escape-to-skip](../escape-to-skip.md)。 |
| 🔒 **休憩画面からロック** | 休憩画面から離れずにそのまま PC をロック（macOS・Windows・Linux）。詳しくは [Lock screen](../lock-screen.md)。 |
| 🖥️ **マルチモニター** | 接続中のすべてのディスプレイに休憩の背景を表示（Premium）。 |
| 💼 **稼働日設定** | 就業時間を設定すると、本当に働いている時間だけリマインダーが表示されます（Premium）。 |
| 📊 **利用時間** | 日次・週次・累計の利用時間（screen time）統計（Premium）。 |
| ✅ **タスクリマインダー** | ToDo リストを持ち、休憩中に未完了タスクを思い出させます（Premium）。 |
| 🔇 **サウンドのカスタマイズ** | リマインダー音と休憩終了音を好きに選べます（Premium）。 |
| 🚀 **自動起動** | ログイン時に Blink Eye が自動で開始します。 |
| 🌐 **38 言語** | アラビア語からベトナム語まで 38 言語を内蔵。右から左に読む文字にも対応。 |
| 🔄 **アプリ内アップデート** | 新バージョンを通知し、アプリから直接更新できます。 |

### 気分に合わせられる休憩画面

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-themes.webp" width="100%" alt="Blink Eye のリマインダーテーマ選択画面。Default・Aurora・Free Sprit・Bouncy Balls などの背景スタイル。" />

| | | |
| --- | --- | --- |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-default.webp" width="100%" alt="Default テーマの休憩画面。" /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-aurora.webp" width="100%" alt="Aurora テーマの休憩画面。" /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-meteor.webp" width="100%" alt="Shooting Meteor テーマの休憩画面。" /> |
| <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-freesprit.webp" width="100%" alt="Free Sprit テーマの休憩画面。" /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-galaxy.webp" width="100%" alt="Galaxy テーマの休憩画面。" /> | <img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/reminder-silk.webp" width="100%" alt="Silk テーマの休憩画面。" /> |

### 長めの休憩のためのスクリーンセーバー

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/screen-savers.webp" width="100%" alt="Blink Eye のスクリーンセーバーギャラリー。Aurora・Beam of Life・Shooting Meteor などのアニメーション背景。" />

### 小さな旅のような休憩

<img src="https://raw.githubusercontent.com/nomandhoni-cs/blink-eye/master/docs/readme/img/break-screen.webp" width="100%" alt="夕日のシーンと目の形をしたカウントダウンリングが表示された、Blink Eye の全画面休憩を映すノートパソコン。" />

## ⏱️ 20-20-20 ルール（20-20-20 rule）

**20-20-20 ルール**とは、長時間の画面作業による目の疲れ（デジタルアイストレス）を軽減するためのガイドラインです。**20 分ごと**に **20 秒間の休憩**を取り、**20 フィート（6 メートル）以上**離れたものを眺めましょう。Blink Eye はこのルールを自動化します。設定した間隔でリマインドし、休憩を全画面でカウントダウンします。

| メリット | Blink Eye のサポート方法 |
| --- | --- |
| **目の疲れを軽減** | スケジュールされた全画面休憩が、休みなしの画面作業による目の疲労を防ぎます。 |
| **ドライアイを予防** | 遠くを見るとまばたきが増え、目の潤いが保たれます。 |
| **集中力を維持** | 短くて規則正しい休憩が、長時間作業での精神的な疲れとバーンアウトを抑えます。 |
| **生産性を向上** | 連続達成記録と週間レポートが、健康な習慣を見える化して習慣づけます。 |
| **時間管理をサポート** | 稼働日設定により、リマインダーは就業時間内だけに。休憩がちゃんと休むべき時に届きます。 |
| **自分のワークフローに合わせる** | 間隔・長さ・テーマ・サウンドはすべてカスタマイズ可能。ポモドーロ式のスプリントからゆるめのスケジュールまで。 |

## ❓ よくある質問

<details>
<summary><b>Blink Eye とは何ですか？</b></summary>

Blink Eye は Windows・macOS・Linux 向けの無料オープンソースのアイケア・休憩リマインダーアプリです。設定した間隔（デフォルトは 20-20-20 rule）で全画面カウントダウンを表示し、利用時間を記録し、遠くを見る・まばたき・ストレッチを促します。
</details>

<details>
<summary><b>Blink Eye は休憩リマインダー？それともアイケアアプリ？</b></summary>

両方です。Blink Eye は、自分で決めた間隔で全画面休憩をスケジュールする休憩リマインダーで、仕事中の休憩を促す他のツールと同じ仕組みです。その中でもアイケアに特化しており、休憩は 20-20-20 ルールに従い、まばたきと視点のリセットを促します。休憩リマインダーで探してもアイケアアプリで探しても、たどり着くのは同じアプリです。
</details>

<details>
<summary><b>Blink Eye は無料ですか？</b></summary>

はい。Blink Eye は GPLv3（追加の商用制限付き）のオープンソースで、休憩リマインダーのコア機能は永久に無料です。任意の買い切り Premium ライセンスでテーマコレクション全種・スクリーンセーバー・利用時間の統計・稼働日設定・マルチモニター背景などの機能がアンロックされ、開発者の支援にもなります。
</details>

<details>
<summary><b>20-20-20 ルールとは？</b></summary>

20 分ごとに、20 フィート（約 6 メートル）以上離れたものを 20 秒間眺めること。デジタルアイストレス軽減のための広く知られるガイドラインです。Blink Eye はスケジュールされた全画面休憩でこれを自動化します。
</details>

<details>
<summary><b>対応プラットフォームは？</b></summary>

Windows 10 / 11（EXE インストーラーまたは MSI パッケージ）、macOS 11 以降（Apple Silicon と Intel の両方の DMG）、Linux（AppImage、DEB、RPM パッケージ）。Windows では <code>winget install NomanDhoni.BlinkEye</code> でもインストールできます。
</details>

<details>
<summary><b>リマインダーの頻度を変えたい</b></summary>

ダッシュボードの <b>リマインダー設定</b> を開き、リマインダーの間隔と休憩の長さを設定します。ここで厳格モードを有効にすると、休憩中のスキップボタンがなくなります。
</details>

<details>
<summary><b>休憩をスキップできますか？</b></summary>

厳格モードが有効でなければ可能です。スキップが許可されているときは、休憩画面で <kbd>Esc</kbd> を 2 回押すと作業に戻れます。詳しくは [Escape-to-skip](../escape-to-skip.md)。
</details>

<details>
<summary><b>自分の言語で使えますか？</b></summary>

アプリのインターフェースは 38 言語を内蔵し、アラビア語・ペルシャ語・ウルドゥー語・ヘブライ語のような右から左に読む文字にも対応しています。オンボーディングで選ぶか、後から設定で変更できます。この README は 16 言語に翻訳されており、下のセクションに一覧があります。
</details>

## 🌍 他の言語で読む

| 言語 | ファイル |
| --- | --- |
| English（英語） | [README.md](../../README.md) |
| العربية（アラビア語） | [README.ar.md](README.ar.md) |
| বাংলা（ベンガル語） | [README.bn.md](README.bn.md) |
| Deutsch（ドイツ語） | [README.de.md](README.de.md) |
| Español（スペイン語） | [README.es.md](README.es.md) |
| Français（フランス語） | [README.fr.md](README.fr.md) |
| हिन्दी（ヒンディー語） | [README.hi.md](README.hi.md) |
| Bahasa Indonesia（インドネシア語） | [README.id.md](README.id.md) |
| 日本語 | [README.ja.md](README.ja.md) |
| 한국어（韓国語） | [README.ko.md](README.ko.md) |
| Português（ポルトガル語） | [README.pt.md](README.pt.md) |
| Русский（ロシア語） | [README.ru.md](README.ru.md) |
| Türkçe（トルコ語） | [README.tr.md](README.tr.md) |
| اردو（ウルドゥー語） | [README.ur.md](README.ur.md) |
| Tiếng Việt（ベトナム語） | [README.vi.md](README.vi.md) |
| 简体中文（簡体字中国語） | [README.zh.md](README.zh.md) |

アプリ自体は 38 言語に対応しています。どの翻訳でも、技術用語の小さな **用語集**（アプリ名・プラットフォーム名、`winget`、`AppImage`、`20-20-20 rule`、キーボードショートカットなど）は原文のまま保持し、コマンドをコピーできる状態と用語の検索性を保ちます。共通の用語集は [docs/readme/GLOSSARY.md](GLOSSARY.md) にあります。

翻訳の改善案や、まだない言語の追加アイデアがあれば、[issue](https://github.com/nomandhoni-cs/blink-eye/issues) や pull request をお願いします。翻訳のコントリビュートは特に歓迎します。

## 🛠️ ソースからビルドする

Blink Eye は [Tauri](https://tauri.app) アプリです。Web フロントエンドと Rust バックエンドで構成されています。

### 前提条件

| ツール | 用途 | インストール |
| --- | --- | --- |
| **Bun** | JavaScript パッケージマネージャーとスクリプト | [bun.sh](https://bun.sh) |
| **Rust**（stable、`cargo` を含む） | デスクトップバックエンドのビルド | [rustup.rs](https://rustup.rs) |

Linux でのビルドには、通常の Tauri システムパッケージ（`libwebkit2gtk-4.1-dev`、`libappindicator3-dev`、`librsvg2-dev` など）も必要です。

### デスクトップアプリを開発モードで実行

```console
git clone https://github.com/nomandhoni-cs/blink-eye.git
cd blink-eye
bun install
bun run tauri dev
```

### 本番用インストーラーをビルド

```console
bun run tauri build
```

インストーラーは `src-tauri/target/release/bundle/` に出力されます。

### ウェブサイトの開発

[blinkeye.app](https://blinkeye.app) のウェブサイトは [`website/`](../../website) にあり、Next.js・Tailwind CSS・next-intl で構築されています。

```console
cd website
bun install
bun run dev
```

## 🤝 コントリビュート

コントリビュートを歓迎します！[issue](https://github.com/nomandhoni-cs/blink-eye/issues) を開くのも pull request を送るのも自由です。ダッシュボードの改善、カスタマイズ性の向上、そして**翻訳の追加・改善**は特に歓迎です。

手順の詳細は [CONTRIBUTING.md](../../CONTRIBUTING.md) をご覧ください。

## 📄 ライセンス

- オープンソース利用には **GNU General Public License v3 + 追加の商用制限**。 [LICENSE](../../LICENSE) を参照。
- 商用利用には **商用ライセンス**。 [Dhoni Labs](https://github.com/DhoniLabs) まで [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20Commercial%20License) でご連絡いただくか、[COMMERCIAL_LICENSE.txt](../../COMMERCIAL_LICENSE.txt) をご覧ください。

## 💬 お問い合わせ・サポート

ご質問・サポートは [Dhoni Labs](https://github.com/DhoniLabs) まで：

- メール: [alnoman.dhoni@gmail.com](mailto:alnoman.dhoni@gmail.com?subject=Blink%20Eye:%20)
- Twitter: [@nomandhoni](https://twitter.com/nomandhoni/)

Blink Eye が目調子に役立っていると感じたら、開発者に [コーヒーを贈る](https://www.buymeacoffee.com/nomandhoni) ☕ か [Premium ライセンス](https://blinkeye.app/en/pricing) の購入を検討してください。それがプロジェクトを生き続けさせ、無料でいられる力になります。

<div align="center">
  <sub><a href="https://github.com/DhoniLabs">Dhoni Labs</a> と世界中のコントリビューターが ❤️ を込めて作っています。</sub>
</div>
