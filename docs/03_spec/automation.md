---
title: 連打の動作
status: draft
priority: critical
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../02_requirements/mvp.md
tags: [automation]
---

# 概要

連打設定の型・検証・実行のタイミング・停止条件。

## 対象

`src-tauri/src/automation/`

## 連打設定（`ActionConfig`）

```ts
type ActionConfig = {
  action:
    | { kind: "click"; button: "left" | "right" | "middle"; clicks: 1 | 2;
        position: { mode: "cursor" } | { mode: "fixed"; x: number; y: number } }
    | { kind: "key"; key: KeyCode; modifiers: Modifier[] };
  intervalMs: number;                 // 整数
  stop:
    | { kind: "manual" }
    | { kind: "count"; count: number } // 回数
    | { kind: "duration"; seconds: number };
};
type Modifier = "ctrl" | "shift" | "alt" | "meta"; // meta: macOSはCommand、WindowsはWindowsキー
```

- `KeyCode` はブラウザの `KeyboardEvent.code` の値を使う（例: `KeyA`、`Digit1`、`F5`、`Enter`、`ArrowUp`）。
物理キーの位置を表し、キーボード配列に依存しない。
対応する値は [OS実装](platform.md#キーコード) の表に限る。
- 座標（`x`・`y`）は [OS実装](platform.md#座標系) で定義する画面座標。
- `clicks: 2` は1回の送信でダブルクリックを送る。
回数の停止条件では、ダブルクリック1組を1回と数える。

## バリデーション

| 項目 | 条件 | エラー文言 |
| --- | --- | --- |
| `intervalMs` | 整数、10以上、86,400,000（24時間）以下 | 間隔は10〜86,400,000ミリ秒で指定してください。 |
| `count` | 整数、1以上、1,000,000以下 | 回数は1〜1,000,000で指定してください。 |
| `seconds` | 整数、1以上、86,400以下 | 時間は1〜86,400秒で指定してください。 |
| `key` | 対応表にある値 | このキーは指定できません。 |
| `modifiers` | 重複なし | — （UIで重複を作れない） |
| キー入力とホットキー | 修飾キーを含めて、ホットキーと同じ組み合わせではない | ホットキーと同じキーは連打できません。 |
| 座標 | `fixed` のとき `x`・`y` がある | クリック位置を指定してください。 |

- 検証に失敗した設定は保存できるが、開始できない。
保存時に検証結果をUIへ返す。
- ホットキーと同じキーを禁止するのは、送った入力で連打自身が停止・再開するのを防ぐため。

## タイミング

- 開始時刻を `t0` とし、n回目（0始まり）の送信予定時刻を `t0 + n × intervalMs` とする。
開始直後に1回目を送る。
- 1回の送信後に次の予定時刻まで待つ。
睡眠の誤差を累積させない。
- 予定時刻を過ぎていた場合（負荷・スリープ復帰など）、遅れた分をまとめて送らない。
過ぎた予定時刻を飛ばし、次の未来の予定時刻に合わせる。
- 時計は単調増加時計（`Instant`）を使う。
待機は `Clock` trait（[OS実装](platform.md)）を通し、テストでは仮想時計に差し替える。

### 許容誤差

- 間隔10msで10秒間連打したとき、送信回数は期待値（1,000回）の±2%以内。
他の重い処理がない状態で実機確認する。
- 1回ごとの遅れは保証しない。

## 停止条件

| 種類 | 止まるとき |
| --- | --- |
| `manual` | 停止操作を受けたとき |
| `count` | 指定回数を送信し終えたとき |
| `duration` | 開始から指定秒数が経過したとき。経過後の予定時刻では送らない |

すべての種類で、停止操作（ホットキー・トレイ・画面のボタン）と、送信の失敗でも止まる。

## 状態遷移

```
idle ──start──▶ running ──停止条件・停止操作──▶ idle
                   └────送信失敗────▶ idle（エラーを通知）
```

- `running` 中の `start` は停止として扱う（トグル）。
- 停止操作を受けた後、新しい送信を始めない。
送信中の1回（ダブルクリック1組・キー入力1回）は最後まで送り、押したままの修飾キーやボタンを残さない。
- 座標指定モード中は開始できない。

## 例外

| 状況 | 動作 |
| --- | --- |
| 権限がない | 開始しない。`PERMISSION_REQUIRED` を返し、画面で設定手順を示す |
| 送信に失敗 | 停止し、`SEND_FAILED` を通知する |
| 連打中に設定を保存 | 実行中の連打には反映しない。次回開始から使う |
| 連打中にアプリを終了 | 停止してから終了する |

## 関連画面・資料

- [メイン画面](screens/main.md)
- [OS実装](platform.md)
