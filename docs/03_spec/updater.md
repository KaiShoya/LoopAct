---
title: アプリ内更新
status: draft
priority: medium
owner:
created: 2026-12-09
updated: 2026-12-10
related: ../02_requirements/updates.md, ../04_decisions/2026-12-09-public-updater.md
tags: [updater, release]
---

# 概要

`tauri-plugin-updater` で、公開Releaseの `latest.json` から更新する。

## Microsoft Store版

Store向けMSIXを作るときは、Rustの `store-msix` featureを有効にする。
Store版ではTauri Updaterを登録せず、起動時の更新確認とアプリ内インストールを無効にする。
メイン画面と通知領域の「アップデートを確認」は、Microsoft Storeの更新とダウンロードのページを開く。
開いたあとに更新結果のバナーは表示しない。
ページを開けないときは、既存の更新失敗バナーから再試行できる。
更新の取得・適用はMicrosoft Storeが行う。

以下はGitHub Releases版の仕様。

## 設定

- 確認先: `https://github.com/KaiShoya/LoopAct/releases/latest/download/latest.json`
- 公開鍵: `tauri.conf.json` の `plugins.updater.pubkey` に固定する。
秘密鍵は管理者の端末とGitHub Secrets（`TAURI_SIGNING_PRIVATE_KEY`）だけに置く。
- 配布用ビルドだけ更新ファイルを生成する（`src-tauri/tauri.release.conf.json` の `createUpdaterArtifacts`）。
- 対象: `darwin-aarch64`（app.tar.gz）、`windows-x86_64`（NSIS exe）。

## 配布ファイル

Releaseには次の名前で登録する。`<v>` はタグから `v` を除いたバージョン。

| 対象 | 初回導入 | 更新用 | 更新署名 |
| --- | --- | --- | --- |
| darwin-aarch64 | `LoopAct_<v>_darwin-aarch64.dmg` | `LoopAct_<v>_darwin-aarch64.app.tar.gz` | 更新用 + `.sig` |
| windows-x86_64 | `LoopAct_<v>_windows-x86_64-setup.exe` | 初回導入と同じ | 更新用 + `.sig` |

`latest.json` の `url` は `https://github.com/KaiShoya/LoopAct/releases/download/v<v>/<更新用の名前>`、`notes` はReleaseの本文とする。
2つの対象のどちらかが欠けていたら `latest.json` を作らない。

## 動作

- 起動から10秒後に1回確認する。
更新があれば `update-available` を送り、トレイメニューの3行目を「v0.2.0 に更新…」にする。
起動時の確認の失敗は画面に出さない。
- 手動確認はメイン画面の右上のアプリメニューとトレイメニューから行う。
トレイから選んだときはメイン画面を開き、`update-check-requested` を送って画面側で確認する。
- 適用は利用者が「更新して再起動」を選んだときだけ行う。
連打中・座標指定中はボタンを操作不可にし、コマンドも `UPDATE_FAILED` で断る。
- 取得の進捗を表示する。
署名の不一致・取得失敗・対象OSのファイルなしでは適用せず、`UPDATE_FAILED` を返す。
再試行できる。
- 適用が終わったら連打の処理を止めてから再起動する。
- 通信失敗は画面に示すだけで、連打機能には影響させない。
- 更新の通信に、設定・プリセット・入力内容を含めない。

## 関連資料

- [リリース手順](../06_execution/releases.md)
- [メイン画面](screens/main.md)
