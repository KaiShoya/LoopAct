---
title: コマンドとイベント
status: draft
priority: high
owner:
created: 2026-12-09
updated: 2026-12-10
related: architecture.md
tags: [api]
---

# 概要

UIとRustの間のTauriコマンドとイベント。
UIはここにあるものだけを使う。

## エラー形式

```ts
type AppError = { code: string; message: string }; // messageは日本語の既定文言。UIは表示言語の辞書へ対応付ける
```

| code | 意味 |
| --- | --- |
| `INVALID_CONFIG` | 設定の検証に失敗。`issues` に項目ごとのエラーを含む |
| `PERMISSION_REQUIRED` | 入力送信の権限がない |
| `POSITION_OFFSCREEN` | 指定座標がどのディスプレイにもない |
| `PICKING` | 座標指定モード中 |
| `SEND_FAILED` | 入力の送信に失敗 |
| `PRESET_NOT_FOUND` | プリセットがない |
| `PRESET_NAME_INVALID` | プリセット名が空・長すぎる・重複 |
| `HOTKEY_INVALID` | ホットキーとして使えないキー |
| `UPDATE_FAILED` | 更新の確認・取得・適用に失敗 |
| `INTERNAL` | その他 |

エラー文言に、送信したキー・座標などの入力内容を含めない。

## コマンド

| コマンド | 入力 | 結果 |
| --- | --- | --- |
| `get_state` | — | `AppState`（下記） |
| `save_config` | `config: ActionConfig` | `{ issues: Issue[] }`。保存は常に行い、検証結果を返す |
| `set_language` | `language: "system" \| "ja" \| "en"` | `{ language, locale: "ja" \| "en" }`。保存成功後にトレイを更新 |
| `set_hotkey` | `hotkey: Hotkey` | `HotkeyStatus` |
| `suspend_hotkey` | `suspended: boolean` | `HotkeyStatus`。キーの記録中にホットキーを一時的に外す・登録し直す（[OS実装](platform.md#キーの記録中のホットキー)） |
| `toggle_run` | — | `RunState`。開始できないときは `AppError` |
| `stop_run` | — | `RunState` |
| `begin_pick` | — | なし。オーバーレイを表示する |
| `pick_point` | `x: number, y: number` | なし。オーバーレイ上のクリック位置（ウィンドウ内の座標）を画面座標に直して保存し、指定を終える |
| `cancel_pick` | — | なし |
| `save_preset` | `name: string` | `Preset[]`。現在の設定を保存。同名があれば上書きの確認をUIで済ませてから呼ぶ |
| `apply_preset` | `id: string` | `ActionConfig` |
| `rename_preset` | `id: string, name: string` | `Preset[]` |
| `delete_preset` | `id: string` | `Preset[]` |
| `check_permission` | — | `{ granted: boolean }` |
| `open_permission_settings` | — | なし |
| `check_update` | — | `{ available: false } \| { available: true; version: string; notes: string }`。Store版はStoreの更新ページを開き、`{ available: false; storeOpened: true }` を返す |
| `install_update` | `onProgress: Channel<{ downloaded: number; total: number \| null }>` | なし。適用後に再起動する。連打中・座標指定中・Store版は `UPDATE_FAILED` |

```ts
type AppState = {
  config: ActionConfig;
  issues: Issue[];
  hotkey: Hotkey;
  hotkeyStatus: HotkeyStatus;
  presets: Preset[];
  run: RunState;
  permission: { granted: boolean };
  notice: "settingsReset" | "newerSettings" | null; // 起動時の設定読み込みの結果
  language: "system" | "ja" | "en";
  locale: "ja" | "en";
  version: string;
};
type Issue = { field: string; message: string };
type Hotkey = { key: KeyCode; modifiers: Modifier[] };
type HotkeyStatus =
  | { kind: "registered" }
  | { kind: "failed"; reason: "alreadyRegistered" | "other" };
type Preset = { id: string; name: string; config: ActionConfig };
type RunState =
  | { kind: "idle"; lastError?: AppError }
  | { kind: "running"; startedAt: number; sent: number }
  | { kind: "picking" };
```

## イベント

| イベント | 内容 | 頻度 |
| --- | --- | --- |
| `run-state` | `RunState` | 状態が変わったとき。`running` 中の `sent` は最大で250msに1回 |
| `pick-result` | `{ x: number; y: number } \| { cancelled: true }` | 座標指定の終了時。確定した座標は設定に保存済み |
| `update-available` | `{ version: string; notes: string }` | 起動時の確認で更新が見つかったとき |
| `update-check-requested` | なし | トレイメニューで「アップデートを確認」を選んだとき |
| `hotkey-status` | `HotkeyStatus` | 起動時の登録結果 |
| `config` | `ActionConfig` | 座標指定などで、画面の操作以外から設定が変わったとき |

## 関連資料

- [連打の動作](automation.md)
- [設定とプリセットの保存](settings.md)
