# LoopAct

マウスクリックや特定のキー入力を、指定した間隔で繰り返し送信するデスクトップアプリ。
対象OSはmacOS 26以上（Apple Silicon）とWindows 11。
macOSではメニューバー、Windowsでは通知領域に常駐し、グローバルホットキーで開始・停止する。
Intel MacとLinuxは現時点では対象外（`docs/05_discussions/platform-support.md`）。

技術構成はTauri 2（Rust）とReact + TypeScript + Vite（`docs/04_decisions/2026-12-09-tech-stack.md`）。

## 構成

- `src/` — UI（React + TypeScript）
- `src-tauri/` — デスクトップ本体（Rust）。
入力送信・ホットキーなどOS依存の処理を置く
- `scripts/` — 開発・ビルド補助
- `assets/` — リポジトリで管理する静的アセット（任意）
- `docs/` — 仕様の正本（`docs/README.md` を参照）
- `design/` — デザインソース
- `tmp/` — 非追跡の作業用成果物。
`tmp/<作業名>/`

## ドキュメントの入口

仕様の索引は[文書の入口](docs/README.md)、文書を更新するときのルールは[ドキュメントガイド](docs/AGENTS.md)を参照する。
新規文書は[テンプレート一覧](docs/00_templates/README.md)から作成する。

## 起動とビルド

Node.js 22.12以上、Rust stable、各OSのTauri開発環境が必要。
macOSではXcode、WindowsではMicrosoft C++ Build ToolsとWebView2を用意する。
詳細は[Tauriの前提条件](https://v2.tauri.app/start/prerequisites/)を参照。

```sh
npm ci
npm run desktop:dev
```

macOSアプリを生成する。

```sh
npm run desktop:build
```

Windows上では次のコマンドでNSISインストーラーを生成する。

```sh
npm run desktop:build:windows
```

`npm run dev` はブラウザでUIを開発するためのコマンド。
入力の送信はデスクトップアプリでのみ動作する。
Rustを標準の場所に入れた場合、desktopコマンドは `~/.cargo/bin` を自動でPATHへ追加する。

## 状態

雛形のみ。
MVP要件（`docs/02_requirements/mvp.md`）は確定済み。
仕様（`docs/03_spec/`）は下書きで、実装は未着手。

## ライセンス

[MIT License](LICENSE)
