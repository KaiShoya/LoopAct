---
title: OS実装
status: draft
priority: high
owner:
created: 2026-12-09
updated: 2026-12-10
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
| `ScreenSpace` | 座標指定オーバーレイの位置を画面座標へ変換する | ポイント | 物理ピクセル |
| `Clock` | 現在時刻と、指定時刻までの待機（停止で中断できる） | 標準のスレッド待機 | 高分解能タイマー |

- traitのシグネチャには `automation` の型と標準ライブラリの型だけを使う。
- `fake.rs` は全traitを実装する。
`InputSender` は送信内容を記録し、`Clock` は仮想時刻を進める。
- グローバルホットキーの登録自体は `tauri-plugin-global-shortcut` が両OSを扱うため、traitにしない（`desktop/hotkey.rs`）。

## 座標系

- macOS: グローバル表示座標（ポイント）。
メインディスプレイの左上が原点で、下方向が正。
CGEventがそのまま受け取る値。
- Windows: 仮想デスクトップの物理ピクセル。
メインディスプレイの左上が原点。
アプリはモニターごとのDPI対応（Per-Monitor V2）で動かす。
- 保存した座標はOSをまたいで共有しない。
ディスプレイ構成が変わり座標が画面外になった場合は、開始時に `POSITION_OFFSCREEN` を返して開始しない。

## マウス

- `cursor` モード: 現在のカーソル位置でボタンを押して離す。
- `fixed` モード: カーソルを座標へ移動してから押して離す。
カーソルは移動先に残す。
- ダブルクリック: 押す・離す・押す・離すを間隔を空けずに送る。
  - macOS: 1組目のイベントにクリック回数1、2組目に2を明示的に設定する。
    次の送信では1から数え直す。
  - Windows: 4つのイベントを1回の `SendInput` で送る。
    座標は `MOUSEEVENTF_VIRTUALDESK` 付きの絶対座標で指定する。
- シングルクリックを短い間隔で連打すると、受け取るアプリがダブルクリックとして扱う場合がある。
物理マウスと同じ挙動として許容し、画面で注意を示す。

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

- macOS: `AXIsProcessTrusted` で確認する。
未許可なら、システム設定の「プライバシーとセキュリティ → アクセシビリティ」を開くボタンを表示する。
許可後の反映を確認するため、メイン画面の表示中とアプリ復帰時に再確認する。
- Windows: 確認しない。
管理者権限で動くアプリへは入力が届かないことを、画面のヘルプに記載する。

## ホットキーの重複

- 重複は、ホットキーの登録結果だけで判定する。
登録に失敗したら、ホットキーが効かない状態として扱う（[コマンド](commands.md) の `hotkeyStatus`）。
  - Windows: 他のアプリが `RegisterHotKey` で登録済みなら `AlreadyRegistered` になる。
  - macOS: `RegisterEventHotKey` の失敗はすべて `other` として扱う。
- macOSの標準ショートカットとの重複は検知しない。
`com.apple.symbolichotkeys` には利用者が変更した項目しか保存されず、既定のショートカットを知るには既定値の表をアプリで持つ必要があるため（S2、2026-12-09）。
- 検知できない重複（macOSの標準ショートカット、キー入力の監視で動くアプリ、各アプリ内のショートカット）があることを、ホットキー設定欄の注記で示す。

## キーの記録中のホットキー

- メイン画面でキーを記録している間（送るキー・ホットキーのどちらも）は、ホットキーの登録を一時的に外す。
ホットキーと同じキーを押したときに、連打が開始・停止しないようにするため。
- 記録を終えたら（確定・取り消し・欄から離れたとき）登録し直す。
ホットキーを変更した場合は、新しいホットキーを登録した時点で一時停止も終わる。
- 登録し直せなかったときは、起動時と同じく `hotkey-status` で効かないことを示す。

## タイマー

- Windows: `CreateWaitableTimerExW`（`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`）で待機する。
既定のタイマー分解能（約15.6ms）では10msの間隔を守れないため。
- macOS: 標準のスレッド待機（条件変数のタイムアウト）を使う。

Windows実機で10ms間隔・10秒間の送信回数が許容範囲内に収まった。
[検証記録（S3）](../06_execution/verification.md#実装前の検証スパイク)を参照する。

## 未検証事項

[検証計画](../06_execution/verification.md) で実機確認する。

- macOSで、スケールの異なる複数ディスプレイにCGEventで送ったクリックの位置。
座標変換（オーバーレイのウィンドウ位置 ÷ 倍率 + ウィンドウ内のクリック位置）は確認済み。
- Windowsで複数ディスプレイを使った座標指定（S4）。

## 関連画面・資料

- [連打の動作](automation.md)
- [入力送信とホットキーのライブラリ](../04_decisions/2026-12-09-input-backends.md)
