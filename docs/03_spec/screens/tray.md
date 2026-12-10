---
title: メニューバー／通知領域
status: draft
priority: high
screen_id: tray
screen_code: TRAY
presentation: menu
route:
owner:
created: 2026-12-09
updated: 2026-12-09
version: 1
related: ../architecture.md
tags: [screen, tray]
design_tool: openpencil
design_file: design/features/tray.fig
design_node_id: 1935464260:396
---

# メニューバー／通知領域

## 画面の対応

- 親画面・遷移元：常駐（macOSはメニューバー、Windowsは通知領域）
- 表示形式（画面・モーダル・メニュー・状態画面など）：OS標準のメニュー
- 関連する機能設計書：[アーキテクチャ](../architecture.md)

## 目的

設定画面を閉じた状態でも、開始・停止と終了をできるようにし、連打中であることを示す。

## 表示要素

- アイコン：停止中は輪、連打中は塗りつぶしの円。
macOSはテンプレート画像（モノクロ）にする。
- ツールチップ：「LoopAct（停止中）」「LoopAct（連打中）」。
- メニュー:
  1. 開始／停止（右にホットキー）
  2. 設定を開く
  3. アップデートを確認（更新があるときは「v0.2.0 に更新…」）
  4. 区切り
  5. LoopAct を終了（macOSでは ⌘Q を表示）

メニューはOS標準の描画を使う。
アートボードはmacOSでの見た目の目安である。

## 共通部品

| 部品キー・状態 | 再利用・拡張・新規 | 参照元ファイル・ノードID・カタログ版 | 機能内ファイル・ノードID |
| --- | --- | --- | --- |
| FND-09 MenuItem（通常・強調・区切り） | 新規 | `design/foundations/components.fig` `492977670:407` 版1 | `design/features/tray.fig` `1935464260:553` |
| FND-10 TrayIcon（停止中・連打中） | 新規 | `design/foundations/components.fig` `492977670:408` 版1 | `design/features/tray.fig` `1935464260:554` |

## 操作

| 操作 | 結果・遷移先 |
| --- | --- |
| 開始・停止 | `toggle_run` と同じ。開始できないときはメイン画面を開いて理由を示す |
| 設定を開く | メイン画面を表示して前面に出す |
| アップデートを確認 | メイン画面を開き、確認結果を表示 |
| 終了 | 連打中なら停止してから終了 |

## 状態

### TRAY-01 メニュー

ノードID：`1935464260:396`

![TRAY-01](../../../design/previews/tray/TRAY-01.png)

停止中・連打中・アップデートありの3つを並べる。
違いは1行目の「開始」「停止」、3行目の更新の表示、アイコンの塗りだけである。

- macOSではDockにアイコンを出さない（アクセサリアプリ）。
- 起動時はメイン画面を表示する。
- Store版の「アップデートを確認」はメイン画面からMicrosoft Storeの更新ページを開く。

空・読み込み中・権限別の状態はない。
項目は固定で、読み込むデータがない。
エラーはメイン画面で示す。

## 確認状況

デザイン作成済み。
アプリは未実装。

## デザイン参照

- デザイン原本：[`design/features/tray.fig`](../../../design/features/tray.fig)
- アートボード名・ノードID：上の「状態」の表
- 状態別PNG：`design/previews/tray/TRAY-01.png`

## 関連資料

- [画面一覧](README.md)
- [アーキテクチャ](../architecture.md)
