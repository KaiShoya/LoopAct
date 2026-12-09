---
title: OS差分をtraitと実装に切り出す
status: approved
priority: high
owner:
created: 2026-12-09
updated: 2026-12-09
related: 2026-12-09-tech-stack.md
tags: [architecture, platform]
---

# 結論

入力の送信、グローバルホットキー、OS権限、常駐、座標の取得のようなOS依存の処理は、Rustのtraitで抽象化し、OSごとの実装structに切り出す。
連打のスケジュールや設定の検証はtraitだけに依存させる。
OSの追加は実装の追加で行う。

## 背景

対象OSはmacOSとWindowsで、Linux（X11・Wayland）は追加の可能性がある。
入力送信とホットキーはOSごとに仕組み・制約・権限が大きく異なる。
利用者から、OSごとの差分をクラスに切り出し、増やせるようにする方針が示された。

## 決定事項

```
src-tauri/src/
├── automation/       # OS非依存（設定の検証・スケジュール・停止条件）
├── platform/
│   ├── mod.rs        # traitの定義と、ビルド対象OSに応じた実装の選択
│   ├── macos.rs
│   ├── windows.rs
│   └── fake.rs       # テスト用。送信内容を記録する
└── desktop.rs        # Tauriとの接続
```

- traitは責務ごとに分ける。
候補は入力の送信（`InputSender`）、ホットキー（`HotkeyRegistrar`）、権限（`PermissionChecker`）、座標の取得（`PointPicker`）。
具体的な分割は仕様で確定する。
- 実装の選択は `platform/mod.rs` の1か所で `cfg(target_os)` によって行う。
他のモジュールは `cfg(target_os)` を使わない。
- `enigo` などの外部crateは、各OS実装の内側でだけ使う。
traitのシグネチャに外部crateの型を出さない。
- `automation` の単体テストは `fake` 実装で行い、実際の入力を送信しない。
- 常駐（メニューバー・トレイ）など、Tauriのプラグインが両OSを吸収する機能はtraitにしない。
OSで挙動を変える必要が出たときに切り出す。

## 理由

- OS追加の影響を実装ファイルの追加と選択部分に限定できる。
- 連打ロジックを実入力なしでテストできる。
- 外部crateで不足が出たとき、OSのAPIを直接使う実装へ差し替えやすい。

## 採用しなかった案

- **外部crate（enigo）を直接呼ぶ**: 手軽だが、crateの対応範囲（Waylandなど）に縛られ、テストで実入力が発生する。
- **各所で `cfg(target_os)` を分岐する**: OS追加のたびに変更箇所が散らばる。

## 影響範囲

`src-tauri/` のモジュール構成、Rustの単体テスト。

## 将来見直す条件

traitの抽象化がOS固有機能の実装を妨げると分かった場合。

## 関連資料

- [技術構成](2026-12-09-tech-stack.md)
- [対象OSと入力送信の制約](../05_discussions/platform-support.md)
