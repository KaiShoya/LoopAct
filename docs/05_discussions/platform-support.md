---
title: 対象OSと入力送信の制約
status: approved
priority: high
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../04_decisions/2026-12-09-tech-stack.md
tags: [platform, input, permissions]
---

# 論点

決定済み（2026-12-09）:

- Linux と Intel Mac は現時点では対象外。
将来追加するときは、OS差分のtraitに実装を追加し、この文書の検討状況から再検討する。

- 最低OSバージョンは macOS 26（Apple Silicon）・Windows 11（JDLバックアップ分析と同じ）。
- OS差分の構成は `../04_decisions/2026-12-09-platform-abstraction.md`。
- 配布と署名は `../04_decisions/2026-12-09-public-updater.md`。
- ライブラリは `../04_decisions/2026-12-09-input-backends.md`。

未確定の論点はない。
この文書はLinux・Intel Macを再検討するときの資料として残す。

## 背景

WindowsとmacOSは必須。
Linuxは要望があるが未決。
Linuxを追加するときは、OS差分のtraitに実装を追加する。
OSごとに入力送信の仕組みと制約が異なる。

## 検討状況

### Windows

- `SendInput` でクリック・キー入力を送信できる。
- 管理者権限で動くウィンドウへは、通常権限のアプリから入力を送れない（UIPI）。

### macOS

- 入力の送信にはアクセシビリティ権限が必要。
権限は利用者がシステム設定で許可する。
- 署名が変わると権限の再許可が必要になる場合がある。
配布時の署名方針と合わせて決める。

### Linux

- X11 では XTest で送信できる。
- Wayland ではアプリからの入力送信が原則制限される。
`/dev/uinput`（権限設定が必要）や、デスクトップポータル（RemoteDesktop）経由の方法があるが、環境ごとの差が大きい。
- グローバルホットキーも Wayland では制限される。

### ライブラリ候補

- 入力送信: `enigo` crate（Windows / macOS / X11 に対応。Wayland は実験的）
- グローバルホットキー: `tauri-plugin-global-shortcut`

## 選択肢

1. Windows と macOS を先に作り、Linux は後で判断する。
2. 最初から Linux（X11）も対象にし、Wayland は対象外と明記する。
3. Linux（X11 / Wayland）まで対象にする。

## 結論

選択肢1を採用する。
Linux は現時点では対応しない（2026-12-09）。
対象OSは `../02_requirements/mvp.md` に反映済み。
ライブラリは `../04_decisions/2026-12-09-input-backends.md` で決定した。

## 関連資料

- [Tauri の前提条件](https://v2.tauri.app/start/prerequisites/)
