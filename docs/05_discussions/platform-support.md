---
title: 対象OSと入力送信の制約
status: discussion
priority: high
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../04_decisions/2026-12-09-tech-stack.md
tags: [platform, input, permissions]
---

# 論点

- Linux を対象OSに含めるか。含める場合、X11 と Wayland のどちらまで対応するか。
- 各OSの最低バージョン。
- 入力送信とグローバルホットキーに使うライブラリ。
- OS権限の扱いと、配布時の署名。

## 背景

WindowsとmacOSは必須。Linuxは要望があるが未決。OSごとに入力送信の仕組みと制約が異なる。

## 検討状況

### Windows

- `SendInput` でクリック・キー入力を送信できる。
- 管理者権限で動くウィンドウへは、通常権限のアプリから入力を送れない（UIPI）。

### macOS

- 入力の送信にはアクセシビリティ権限が必要。権限は利用者がシステム設定で許可する。
- 署名が変わると権限の再許可が必要になる場合がある。配布時の署名方針と合わせて決める。

### Linux

- X11 では XTest で送信できる。
- Wayland ではアプリからの入力送信が原則制限される。`/dev/uinput`（権限設定が必要）や、デスクトップポータル（RemoteDesktop）経由の方法があるが、環境ごとの差が大きい。
- グローバルホットキーも Wayland では制限される。

### ライブラリ候補

- 入力送信: `enigo` crate（Windows / macOS / X11 に対応。Wayland は実験的）
- グローバルホットキー: `tauri-plugin-global-shortcut`

## 選択肢

1. Windows と macOS を先に作り、Linux は後で判断する。
2. 最初から Linux（X11）も対象にし、Wayland は対象外と明記する。
3. Linux（X11 / Wayland）まで対象にする。

## 結論

未定。決まったら requirements / spec へ反映し、必要なら `04_decisions/` に決定記録を作成する。

## 関連資料

- [Tauri の前提条件](https://v2.tauri.app/start/prerequisites/)
