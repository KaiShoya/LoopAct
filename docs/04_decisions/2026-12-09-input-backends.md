---
title: 入力送信とホットキーのライブラリ
status: approved
priority: high
owner:
created: 2026-12-09
updated: 2026-12-10
related: 2026-12-09-platform-abstraction.md
tags: [platform, input, hotkey]
---

# 結論

- マウス操作は各OSのAPIを直接使う（macOSはCGEvent、WindowsはSendInput）。
- キー入力は `enigo` 0.6系を各OS実装の内側で使う。
- グローバルホットキーは `tauri-plugin-global-shortcut` 2系（内部は `global-hotkey`）を使う。
- マウスのOS APIは、enigoと同じ版の `core-graphics` 0.25（macOS）と `windows` 0.61（Windows）から呼ぶ。
- キーは物理キーで送る。macOSは仮想キーコード、Windowsはスキャンコードを `enigo` の `raw` で送る。
Windowsの拡張キー（矢印・Home など）は `enigo` の `raw` で送れないため、仮想キーコードで送る。
テンキーのEnterは仮想キーコードが本体のEnterと同じため、スキャンコード（0x1C）に拡張キーの印を付けて `SendInput` で直接送る（2026-12-10）。
テンキーのEnterを区別するアプリ（表計算・ゲームなど）があり、利用者が記録したキーと違うキーを送らないため。

## 背景

`../05_discussions/platform-support.md` で、ライブラリは仕様作成時に検証して決めるとしていた。
2026-12-09に `enigo` 0.6.1、`global-hotkey` 0.8.0 のソースを確認した。

## 確認した事実

- `enigo` のmacOS実装は、同じボタンの前回の押下からOSのダブルクリック間隔以内なら、クリック回数（`MOUSE_EVENT_CLICK_STATE`）を自動で1つずつ増やす。
ダブルクリックを連打すると、2組目が3・4回目として送られる。
- `enigo` のWindows実装は、絶対座標を `SM_CXSCREEN`／`SM_CYSCREEN`（メインディスプレイの大きさ）で正規化し、`MOUSEEVENTF_VIRTUALDESK` を使わない。
サブディスプレイ上の座標へ正しく移動できない。
- `global-hotkey` はWindowsで `RegisterHotKey` が `ERROR_HOTKEY_ALREADY_REGISTERED` を返すと `AlreadyRegistered` を返す。
macOSの `RegisterEventHotKey` の失敗は `FailedToRegister` にまとめられ、他アプリとの重複かどうかを区別できない。

## 検討した案

### 案1: マウスはOSのAPIを直接使い、キーはenigoを使う

#### メリット

- ダブルクリックのクリック回数と、複数ディスプレイの座標を自分で制御できる。
- キーコードの対応表はenigoのものを使える。

#### デメリット

- マウス部分のOS別コードを自前で保守する。

### 案2: すべてenigoを使う

#### メリット

- 実装量が最も少ない。

#### デメリット

- ダブルクリックの連打とサブディスプレイの座標指定で要件を満たせない。

### 案3: すべてOSのAPIを直接使う

#### メリット

- 外部crateの挙動に依存しない。

#### デメリット

- キーコードの対応表を自前で持つ必要があり、MVPでは負担に見合わない。

## 採用理由

要件を満たせない部分だけを自前にし、それ以外は既存のcrateを使える。
OS差分のtraitの内側で使い分けるため、後から案3へ移しても他の層に影響しない。

## 採用しなかった理由

案2は要件を満たせない。
案3はMVPでは保守コストが高い。

## 影響範囲

`src-tauri/src/platform/` のmacOS・Windows実装、`Cargo.toml` の依存。

## 将来見直す条件

- enigoがクリック回数の指定や仮想デスクトップ座標に対応したとき。
- キー入力でenigoの不具合や未対応キーが見つかったとき。

## 関連資料

- [仕様: OS実装](../03_spec/platform.md)
