---
title: 公開GitHub Releasesからのアプリ内更新
status: approved
priority: high
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../02_requirements/updates.md
tags: [release, updater]
---

# 結論

JDLバックアップ分析の更新の仕組みのうち、Tauri Updaterによる署名検証、タグからのDraft Release作成、Macの継続署名を流用する。
リポジトリは公開するため、GitHub AppによるDevice Flow認証とOS資格情報ストアへのトークン保存は使わない。

## 背景

利用者はJDLバックアップ分析の更新方法を参考にすることと、LoopActを公開リポジトリにすることを決めた。
JDLの認証は非公開リポジトリから取得するための仕組みで、公開リポジトリでは不要になる。

## 決定事項

- 更新確認先は公開Releaseの `latest.json` とする。
Tauri Updaterの公開鍵をアプリに固定し、署名を検証してから適用する。
- 更新署名の秘密鍵はGitの外とGitHub Secretsに保管する。
- タグのpushまたは既存タグの手動指定で、GitHub ActionsがmacOS（Apple Silicon）とWindowsをテスト・ビルド・署名し、Draft Releaseに登録する。
管理者が実機で確認してから公開する。
- Macは専用の自己署名証明書で継続して署名する。
アクセシビリティ権限はアプリの署名に基づいて記録されるため、ad-hoc署名で配布しない。
- 初回の配布はMacがDMG、WindowsがNSISインストーラー。

## 理由

- 署名検証付きの更新とリリース手順を、実績のあるJDLの構成から流用できる。
- 公開リポジトリでは認証が不要で、利用者のログインやトークン管理をなくせる。
- ad-hoc署名では更新のたびにアクセシビリティ権限の再設定が必要になる。

## 採用しなかった案

- **JDLと同じGitHub App認証**: 公開リポジトリでは不要で、利用者の手間と保守対象が増える。
- **手動ダウンロードのみ**: 更新の手間が大きく、古い版が使われ続ける。
- **Developer ID署名と公証**: 有料プログラムへの加入が必要。
今回は見送る。

## 影響範囲

`src-tauri` の更新処理と設定、配布スクリプト、GitHub Actions、リリース手順（`../06_execution/`）。

## 将来見直す条件

- Developer ID署名・公証やAuthenticode署名を導入するとき。
- 署名鍵の紛失・漏えい・証明書の更新。
- Linuxを配布対象に加えるとき。

## 配布先

- 公開リポジトリは個人アカウントの `KaiShoya` に置く。
リポジトリ名は `LoopAct` とする。
- Macの配布対象はApple Silicon（darwin-aarch64）だけ。
Intel Macは対象外。

## 関連資料

- [Tauri Updater](https://v2.tauri.app/plugin/updater/)
- [Tauri macOS Code Signing](https://v2.tauri.app/distribute/sign/macos/)
