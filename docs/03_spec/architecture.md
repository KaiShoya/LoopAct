---
title: アーキテクチャ
status: draft
priority: high
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../04_decisions/2026-12-09-platform-abstraction.md
tags: [architecture]
---

# 概要

LoopActの層構成とデータの流れ。

## 構成

```
src/                          UI（React）。Tauriコマンドとイベントだけを使う
src-tauri/src/
├── lib.rs
├── automation/               OS非依存
│   ├── config.rs             連打設定の型と検証
│   ├── runner.rs             連打の実行（スケジュール・停止条件）
│   └── presets.rs            プリセット操作
├── settings.rs               設定ファイルの読み書き
├── platform/
│   ├── mod.rs                traitの定義と、ビルド対象OSに応じた実装の選択
│   ├── macos/                MacPlatform
│   ├── windows/              WindowsPlatform
│   └── fake.rs               テスト用
└── desktop/                  Tauriとの接続（desktop featureのみ）
    ├── commands.rs           Tauriコマンド
    ├── tray.rs               メニューバー／通知領域
    ├── hotkey.rs             グローバルホットキー
    ├── picker.rs             座標指定のオーバーレイ
    └── updater.rs            アプリ内更新
```

- `automation` と `settings` はTauriに依存しない。
`cargo test`（desktop featureなし）で検証する。
- `platform` のtraitは [OS実装](platform.md) で定義する。
`cfg(target_os)` は `platform/mod.rs` だけで使う。
- `desktop` はTauriの状態として `Runner` と `SettingsStore` を保持し、UI・トレイ・ホットキーからの操作を同じ `Runner` へ渡す。

## スレッド

- 連打は専用スレッドで実行する。
開始のたびに1本作り、停止で終了する。
同時に2本以上動かさない。
- 停止要求は `Runner` が持つ停止フラグと条件変数で伝え、待機中のスレッドをすぐに起こす。
- 実行状態の変化は `run-state` イベントでUIとトレイへ通知する。

## データの流れ

1. UIで編集した設定は `save_settings` で保存し、`Runner` の次回開始時の設定になる。
2. 開始はUIのボタン・トレイメニュー・ホットキーのどれからでも `Runner::toggle` を呼ぶ。
3. `Runner` は設定を検証し、権限を確認してから連打スレッドを開始する。
4. 連打スレッドは `InputSender` で入力を送り、停止条件を満たすか停止要求を受けると終了する。

## 関連資料

- [連打の動作](automation.md)
- [OS実装](platform.md)
- [コマンドとイベント](commands.md)
