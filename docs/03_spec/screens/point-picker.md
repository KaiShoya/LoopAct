---
title: 座標指定オーバーレイ
status: draft
priority: high
screen_id: picker
screen_code: PICK
presentation: overlay
route:
owner:
created: 2026-12-09
updated: 2026-12-09
version: 1
related: ../platform.md
tags: [screen]
design_tool: openpencil
design_file: design/features/picker.fig
design_node_id: 377048591:17
---

# 座標指定オーバーレイ

## 画面の対応

- 親画面・遷移元：メイン画面の「画面で指定」
- 表示形式（画面・モーダル・メニュー・状態画面など）：ディスプレイごとの全面オーバーレイ
- 関連する機能設計書：[OS実装](../platform.md#座標系)

## 目的

画面上のクリックした位置を、固定座標として設定する。
そのクリックを下のアプリへ届けない。

## 表示要素

- ディスプレイごとに1枚、画面を覆う半透明（青20%）のウィンドウ。
通常のウィンドウより前面（フローティング）に表示する。
- macOSではメニューバーとDockを覆わない。
この位置は座標指定できない。
メニューバーやDockより前面に出す特別な表示順にはしない。
- 中央上部に「クリックした位置を登録します。Escで取り消し」。
- カーソルは十字。
カーソルを通る縦横の補助線と、カーソルの右下に現在の座標を表示する。

## 共通部品

共通部品は使わない。
オーバーレイ専用の表示で、他の画面と共有する要素がないためである。

## 操作

| 操作 | 結果・遷移先 |
| --- | --- |
| 左クリック | 位置を `ScreenSpace` で画面座標に変換して保存し、`pick-result` を送ってすべてのオーバーレイを閉じる |
| Esc・右クリック | 取り消し。`pick-result`（cancelled）を送って閉じる |
| ホットキー | 取り消しとして扱う。連打は開始しない |

## 状態

| 画面コード | 状態 | ノードID | 画像 |
| --- | --- | --- | --- |
| PICK-01 | 座標の指定中（1280×800のディスプレイの例） | `377048591:17` | ![PICK-01](../../../design/previews/picker/PICK-01.png) |

- 表示中はメイン画面を隠し、閉じたら元に戻す。
- 30秒操作がなければ取り消す。

空・読み込み中・エラー・権限別の状態はない。
表示する内容は固定で、読み込むデータがない。
画面外の座標は、閉じた後のメイン画面の③で示す。

## 実装メモ

- macOSで透過ウィンドウを使うため `macOSPrivateApi` を有効にする。
- クリック位置はウィンドウ内の位置とモニターの位置・倍率から求める。
変換は `platform` の `ScreenSpace` で行う。

## 確認状況

デザイン作成済み。
アプリは未実装。
オーバーレイの動作は [検証記録](../../06_execution/verification.md) のS5で確認済み。

## デザイン参照

- デザイン原本：[`design/features/picker.fig`](../../../design/features/picker.fig)
- アートボード名・ノードID：上の「状態」の表
- 状態別PNG：`design/previews/picker/PICK-01.png`

## 関連資料

- [画面一覧](README.md)
- [OS実装](../platform.md#座標系)
