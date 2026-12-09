---
title: リリース手順
status: draft
priority: medium
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../04_decisions/2026-12-09-public-updater.md
tags: [release]
---

# リリース手順

## 一度だけ行う設定

- 公開リポジトリ `KaiShoya/LoopAct` を作成する。
- 更新署名の鍵を作る（`npx tauri signer generate`）。
秘密鍵はリポジトリ外に保管し、GitHub Secretsの `TAURI_SIGNING_PRIVATE_KEY` に登録する。
公開鍵を `tauri.conf.json` に設定する。
- Mac用の自己署名証明書を作る。
PKCS#12とパスワードはリポジトリ外とGitHub Secretsに保管し、公開証明書だけをリポジトリに置く。
手順はJDLバックアップ分析の継続署名に合わせる。

鍵や証明書をなくすと既存の利用者へ更新を届けられないため、リポジトリ外にバックアップする。

## リリースする

1. npm・Tauri・Cargoのバージョンをそろえ、変更をmainへ入れる。
2. `v0.1.0` 形式のタグをpushする。
3. GitHub ActionsがmacOS（Apple Silicon）とWindowsでテスト・ビルド・署名し、Draft Releaseへ登録して `latest.json` を作る。
4. 実機で初回インストール・更新・権限の維持を確認してからDraftを公開する。

公開済みのタグは作り直さない。
修正は新しいバージョンで出す。

## 未整備

GitHub Actionsのワークフローと配布スクリプトは、実装の段階で作る。
