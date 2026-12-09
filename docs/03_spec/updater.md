---
title: アプリ内更新
status: draft
priority: medium
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../02_requirements/updates.md, ../04_decisions/2026-12-09-public-updater.md
tags: [updater, release]
---

# 概要

`tauri-plugin-updater` で、公開Releaseの `latest.json` から更新する。

## 設定

- 確認先: `https://github.com/KaiShoya/LoopAct/releases/latest/download/latest.json`
- 公開鍵: `tauri.conf.json` の `plugins.updater.pubkey` に固定する。
秘密鍵は管理者の端末とGitHub Secrets（`TAURI_SIGNING_PRIVATE_KEY`）だけに置く。
- 配布用ビルドだけ更新ファイルを生成する（`createUpdaterArtifacts`）。
- 対象: `darwin-aarch64`（app.tar.gz）、`windows-x86_64`（NSIS exe）。

## 動作

- 起動から10秒後に1回確認する。
更新があれば `update-available` を送り、トレイメニューとメイン画面に表示する。
- 手動確認はトレイメニューとメイン画面から行う。
- 適用は利用者が「更新して再起動」を選んだときだけ行う。
連打中・座標指定中は選べない。
- 取得の進捗を表示する。
署名の不一致・取得失敗・対象OSのファイルなしでは適用せず、`UPDATE_FAILED` を返す。
再試行できる。
- 通信失敗は画面に示すだけで、連打機能には影響させない。
- 更新の通信に、設定・プリセット・入力内容を含めない。

## 関連資料

- [リリース手順](../06_execution/releases.md)
