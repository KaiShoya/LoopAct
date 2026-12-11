---
title: リリース手順
status: draft
priority: medium
owner:
created: 2026-12-09
updated: 2026-12-11
related: ../04_decisions/2026-12-09-public-updater.md, ../03_spec/updater.md
tags: [release]
---

# リリース手順

## 一度だけ行う設定

### GitHubのリポジトリ設定

- ルールセット「main: 強制pushと削除を禁止」：既定ブランチの強制pushと削除を禁止する。直接pushは許可する。
- ルールセット「リリースタグ: 削除と付け替えを禁止」：`v*` タグの削除・付け替えを禁止する。公開済みのタグは作り直さない。
- Environment `release`：署名用のSecretを置く。実行できるのは `main` ブランチと `v*` タグだけで、`build` ジョブだけが使う。
- Dependabotの脆弱性アラートとセキュリティ更新を有効にする。

署名用のSecretはリポジトリ単位ではなく、Environment `release` に登録する。

### 更新署名の鍵

`npm run tauri signer generate -- -w ~/.tauri/loopact.key` で作る。
秘密鍵はリポジトリ外に保管し、Environment `release` のSecret `TAURI_SIGNING_PRIVATE_KEY` に登録する。
パスワードを付けた場合は `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` も登録する。

```sh
gh secret set TAURI_SIGNING_PRIVATE_KEY --env release --repo KaiShoya/LoopAct < ~/.tauri/loopact.key
```
公開鍵は `tauri.conf.json` の `plugins.updater.pubkey` に設定済み。

### Macの署名証明書

アクセシビリティの許可はアプリの署名に結び付くため、Macは専用の自己署名証明書で継続して署名する。
`node scripts/create-macos-certificate.mjs` で一度だけ作る。

- PKCS#12とパスワードは `~/.config/loopact/macos-signing/`（フォルダ700、ファイル600）に保存される。
- 公開証明書は `src-tauri/macos-signing.pem` に書き出されるので、コミットする。
- 既に証明書があるときは作り直さない。

Environment `release` のSecretへ次の2件を登録する。
PKCS#12とパスワードをGit・ログ・チャットへ出さない。

```sh
base64 -i ~/.config/loopact/macos-signing/certificate.p12 | tr -d '\n' | gh secret set LOOPACT_MACOS_CERTIFICATE --env release --repo KaiShoya/LoopAct
gh secret set LOOPACT_MACOS_CERTIFICATE_PASSWORD --env release --repo KaiShoya/LoopAct < ~/.config/loopact/macos-signing/certificate.password
```

鍵や証明書をなくすと既存の利用者へ更新を届けられない（Macは権限の再設定が必要になる）ため、リポジトリ外にバックアップする。
証明書をリリースごとに作り直さない。

## リリースする

1. `npm version <x.y.z> --no-git-tag-version` のあと、`src-tauri/tauri.conf.json` と `src-tauri/Cargo.toml` のバージョンをそろえ、mainへ入れる。
2. `v<x.y.z>` のタグをpushする。
既存のタグで作り直すときは、Draft releaseワークフローを手動実行してタグを指定する。
3. GitHub Actionsが次を行う。
   1. タグ・npm・Tauri・Cargoのバージョンと更新設定を確認し、Draft Releaseを作る（公開済みなら止める）。
   2. macOS（`macos-26`）とWindows（`windows-latest`）で、テスト・Clippy・配布用ビルド・署名を行い、Draftへ登録する。
   3. 両方の配布ファイルと署名から `latest.json` を作ってDraftへ登録する。
   4. [リリースノートのテンプレート](../00_templates/release-notes.md)に沿ってDraftの本文を編集する。
      本文は英語で書き、該当する変更がない節は省く。
      アプリの更新通知は本文の1行目を表示するため、見出しを付けずに今回の主な変更を1行で書く。
      関連するPRやIssueがある項目にはリンクを添える。
      Full Changelogには直前の公開タグから今回のタグまでの比較URLを載せる。
      初回公開など、比較元の公開タグがない場合は省く。
      `latest.json` の生成後に本文を更新した場合は、公開前に `node scripts/release-manifest.mjs <タグ>` で更新情報も作り直す。
4. 実機でインストールと基本操作を確認し、[検証記録](verification.md)へ結果を残す。
5. 更新元となる公開版がある場合は、旧版からの更新と権限の維持も確認する。
初回公開版からの更新は、次の配布版で確認する。
6. 実機確認が済んだDraftを公開する。

公開済みのタグは作り直さない。
修正は新しいバージョンで出す。
自動でダウングレードしない。

Macの自己署名は、Gatekeeperの初回起動の警告を解消しない。
Windowsのインストーラーとアプリ本体にはWindows用のコード署名を付けていない。
SmartScreenの警告が出る場合があり、スマート アプリ コントロールが起動をブロックしたことをWindows実機で確認した。
Tauriの更新用署名（`.sig`）は、アプリが更新ファイルを検証するために使う。
スマート アプリ コントロールへの対応には、Windowsが信頼する証明書でインストーラー・アプリ本体・アンインストーラーなどにコード署名する。
[Microsoftのコード署名ガイド](https://learn.microsoft.com/windows/apps/develop/smart-app-control/code-signing-for-smart-app-control)

## ローカルで配布用ビルドを作る

更新署名の秘密鍵（Macは証明書も）を環境変数で渡して `npm run desktop:release` を実行する。
結果は `tmp/release/` に出る。
開発用の `npm run desktop:build` はad-hoc署名で、権限を引き継ぐ配布には使わない。

## CI

| きっかけ | 動くジョブ |
| --- | --- |
| mainへのpush・PR | ubuntuの軽いジョブ（型検査・画面のテスト・配布スクリプトのテスト・ビルド・OSに依存しないRustのテスト） |
| 手動実行 | 上に加えて、WindowsでRustのテストとdesktopを含むClippy |
| タグのpush | リリース用ワークフロー（macOSとWindowsでテスト・Clippy・配布用ビルド） |

- `docs/**` とMarkdownだけの変更では実行しない。
- macOSのテストとClippyは開発中に手元で毎回行う。
macOSの実行環境は空き待ちが長いため、CIでは動かさない。
- Windows向けのdesktopビルドは手元のMacでは確かめられないため、Windows専用のコードを触ったときとリリース前に手動実行する。
- Rust依存の取得だけを最大4回再試行し、テストやClippyの失敗は再試行しない。
