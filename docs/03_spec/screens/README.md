# 画面一覧

画面設計書と、デザイン原本・アートボードの対応を示す。
ノードIDは各画面設計書と [design/manifest.json](../../../design/manifest.json) を正とする。

| 画面ID | 画面コード | 画面 | 表示形式 | 原本 | 状態のアートボード | 確認状況 |
| --- | --- | --- | --- | --- | --- | --- |
| main | MAIN | [メイン画面](main.md) | ウィンドウ | `design/features/main.fig` | MAIN-01〜06 | 実装済み・実機確認は検証記録を参照 |
| picker | PICK | [座標指定オーバーレイ](point-picker.md) | オーバーレイ | `design/features/picker.fig` | PICK-01 | 実装済み・実機確認は検証記録を参照 |
| tray | TRAY | [メニューバー／通知領域](tray.md) | メニュー | `design/features/tray.fig` | TRAY-01 | 実装済み・実機確認は検証記録を参照 |

共通部品は [design/foundations/catalog.json](../../../design/foundations/catalog.json) を正とする。

表示言語は[多言語化の設計](../localization.md)に従う。
MAIN-05はアプリメニュー、MAIN-06はアプリ設定を表示する。
どちらも親画面はMAIN-01。
PICK・TRAYは同じ構成で文言を切り替える。
