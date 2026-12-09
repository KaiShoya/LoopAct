---
title: OS実装
status: draft
priority: high
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../04_decisions/2026-12-09-platform-abstraction.md, ../04_decisions/2026-12-09-input-backends.md
tags: [platform]
---

# 概要

`platform` のtraitと、macOS・Windowsの実装方法。

## trait

| trait | 役割 | macOS | Windows |
| --- | --- | --- | --- |
| `InputSender` | クリック・キー入力の送信 | マウス: CGEvent、キー: enigo | マウス: SendInput、キー: enigo |
| `PermissionChecker` | 入力送信の権限確認と設定画面を開く | アクセシビリティ | 常に許可済み |
| `ShortcutConflicts` | ホットキーの重複を調べる | OSのショートカット設定を読む | 登録結果で判定する |
| `ScreenSpace` | 座標指定オーバーレイの位置を画面座標へ変換する | ポイント | 物理ピクセル |
| `Clock` | 現在時刻と、指定時刻までの待機（停止で中断できる） | 標準のスレッド待機 | 高分解能タイマー |

- traitのシグネチャには `automation` の型と標準ライブラリの型だけを使う。
- `fake.rs` は全traitを実装する。`InputSender` は送信内容を記録し、`Clock` は仮想時刻を進める。
- グローバルホットキーの登録自体は `tauri-plugin-global-shortcut` が両OSを扱うため、traitにしない（`desktop/hotkey.rs`）。

## 座標系

- macOS: グローバル表示座標（ポイント）。メインディスプレイの左上が原点で、下方向が正。CGEventがそのまま受け取る値。
- Windows: 仮想デスクトップの物理ピクセル。メインディスプレイの左上が原点。アプリはモニターごとのDPI対応（Per-Monitor V2）で動かす。
- 保存した座標はOSをまたいで共有しない。ディスプレイ構成が変わり座標が画面外になった場合は、開始時に `POSITION_OFFSCREEN` を返して開始しない。

## マウス

- `cursor` モード: 現在のカーソル位置でボタンを押して離す。
- `fixed` モード: カーソルを座標へ移動してから押して離す。カーソルは移動先に残す。
- ダブルクリック: 押す・離す・押す・離すを間隔を空けずに送る。
  - macOS: 1組目のイベントにクリック回数1、2組目に2を明示的に設定する。次の送信では1から数え直す。
  - Windows: 4つのイベントを1回の `SendInput` で送る。座標は `MOUSEEVENTF_VIRTUALDESK` 付きの絶対座標で指定する。
- シングルクリックを短い間隔で連打すると、受け取るアプリがダブルクリックとして扱う場合がある。物理マウスと同じ挙動として許容し、画面で注意を示す。

## キー入力

- 修飾キーを押す → キーを押す → キーを離す → 修飾キーを逆順に離す、を1回の送信とする。
- 送信を途中で失敗しても、押した修飾キーは離す。

### キーコード

対応する `KeyboardEvent.code`:

- `KeyA`〜`KeyZ`、`Digit0`〜`Digit9`
- `F1`〜`F20`
- `Enter`、`Tab`、`Space`、`Backspace`、`Escape`、`Delete`、`Insert`、`Home`、`End`、`PageUp`、`PageDown`
- `ArrowUp`、`ArrowDown`、`ArrowLeft`、`ArrowRight`
- `Minus`、`Equal`、`BracketLeft`、`BracketRight`、`Backslash`、`Semicolon`、`Quote`、`Backquote`、`Comma`、`Period`、`Slash`
- `Numpad0`〜`Numpad9`、`NumpadAdd`、`NumpadSubtract`、`NumpadMultiply`、`NumpadDivide`、`NumpadDecimal`、`NumpadEnter`

修飾キー単体（`ShiftLeft` など）と、IME切替キーは対象外。

## 権限

- macOS: `AXIsProcessTrusted` で確認する。未許可なら、システム設定の「プライバシーとセキュリティ → アクセシビリティ」を開くボタンを表示する。許可後の反映を確認するため、メイン画面の表示中とアプリ復帰時に再確認する。
- Windows: 確認しない。管理者権限で動くアプリへは入力が届かないことを、画面のヘルプに記載する。

## ホットキーの重複

| OS | 検知できるもの | 方法 |
| --- | --- | --- |
| Windows | 他のアプリが `RegisterHotKey` で登録済みのキー | 登録時の `AlreadyRegistered` |
| macOS | OS標準のショートカット（有効なもの） | `com.apple.symbolichotkeys` の `AppleSymbolicHotKeys` を読む |

- 検知できない重複（キー入力の監視で動くアプリ、各アプリ内のショートカット）があることを、ホットキー設定欄の注記で示す。
- Windowsの `AlreadyRegistered` は登録できていないため、ホットキーが効かない状態として扱う（[コマンド](commands.md) の `hotkeyStatus`）。
- macOSで重複を検知しても登録はできるため、案内だけを示す。

## タイマー

- Windows: `CreateWaitableTimerExW`（`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`）で待機する。既定のタイマー分解能（約15.6ms）では10msの間隔を守れないため。
- macOS: 標準のスレッド待機（条件変数のタイムアウト）を使う。

## 未検証事項

[検証計画](../06_execution/verification.md) で実機確認する。複数ディスプレイとWindowsのタイマー精度（S1・S3・S4）は先送りした。

- macOSで、スケールの異なる複数ディスプレイの座標変換。
- macOSの `com.apple.symbolichotkeys` の読み取り可否と形式。
- Windowsの高分解能タイマーでの許容誤差。

## 関連画面・資料

- [連打の動作](automation.md)
- [入力送信とホットキーのライブラリ](../04_decisions/2026-12-09-input-backends.md)
