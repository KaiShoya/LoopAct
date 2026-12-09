---
title: 設定とプリセットの保存
status: draft
priority: high
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../02_requirements/mvp.md
tags: [settings, presets]
---

# 概要

現在の設定・ホットキー・プリセットを端末内のファイルに保存する。

## 保存先

Tauriの `app_config_dir` の `settings.json`。

- macOS: `~/Library/Application Support/com.bracelabs.loopact/settings.json`
- Windows: `%APPDATA%\com.bracelabs.loopact\settings.json`

## 形式

```json
{
  "schemaVersion": 1,
  "language": "system",
  "config": { "...": "ActionConfig" },
  "hotkey": { "key": "F6", "modifiers": [] },
  "presets": [
    { "id": "uuid", "name": "左クリック100ms", "config": { "...": "ActionConfig" } }
  ]
}
```

## 初期値

ファイルがないときの値。

- `config`: 左クリック・シングル・現在のカーソル位置・間隔100ms・停止は手動
- `hotkey`: F6（修飾キーなし）
- `presets`: 空

## 書き込み

- 同じディレクトリの一時ファイルへ書いてから置き換える。
書き込み中に終了しても、元のファイルを壊さない。
- 書き込みは直列化する。

## 読み込みの例外

| 状況 | 動作 |
| --- | --- |
| ファイルが壊れている・形式が違う | 元のファイルを `settings.broken-<UNIX秒>.json` に改名して残し、初期値で起動する。画面で一度だけ知らせる |
| `schemaVersion` が新しい | 書き込まず読み取り専用で起動し、更新を促す |
| 個々のプリセットが検証に失敗 | そのプリセットは残し、適用時に検証エラーを示す |

## プリセット

- 名前は前後の空白を除いて1〜40文字。
大文字・小文字を区別して一意。
- 保存件数の上限は100件。
- 並び順は保存した順。
名前変更で順序は変わらない。
- 適用すると現在の設定をプリセットの内容で置き換え、保存する。
連打中は適用できない。
- ホットキーはプリセットに含めない。
- 名前変更で他のプリセットと同じ名前にはできない（「同じ名前のプリセットがあります。別の名前を入力してください。」）。
保存で同じ名前を指定したときは、画面で上書きを確認してから内容を置き換える。

## ホットキー

- 対応表（[OS実装](platform.md#キーコード)）にあるキーに限る。
- F1〜F20は修飾キーなしで使える。
- それ以外のキーは、Ctrl・Alt・Meta のどれかとの組み合わせに限る。
文字やShift付きの入力を、ホットキーが奪わないようにするため。
- 使えないキーは「このキーはホットキーに使えません。別のキーを指定してください。」とし、変更前のホットキーを残す。

## 関連資料

- [コマンドとイベント](commands.md)

## 表示言語

`language`は`system`・`ja`・`en`のみ。
初期値と既存ファイルで項目がない場合は`system`。
既存のschemaVersion 1に後方互換の任意項目として追加する。
不正な値は形式エラーとして既存の初期化処理に従う。
言語はプリセットに含めない。
保存失敗時は以前の言語を維持する。
