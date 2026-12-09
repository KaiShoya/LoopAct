---
title: 技術構成
status: approved
priority: high
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../05_discussions/platform-support.md
tags: [tech-stack, desktop]
---

# 結論

Tauri 2（Rust）をデスクトップ本体、React + TypeScript + Viteを UI とする。
テストは Vitest（UI）と `cargo test`（Rust）を使う。
構成は社内の既存デスクトップアプリ（JDLバックアップ分析）にそろえる。

## 背景

Windows と macOS で動く、マウスクリックやキー入力を繰り返し送信するアプリを作る。
Linux も候補にある。
入力の送信とグローバルホットキーはOSのAPIを使うため、ネイティブ層が必要になる。

## 課題

- 複数OSで同じUIを提供し、OS依存処理だけを切り替えたい。
- 配布物を小さく保ちたい。
- 既存プロジェクトの知見（ビルド・署名・リリース手順）を再利用したい。

## 検討した案

### 案1: Tauri 2 + React + TypeScript

#### メリット

- 既存のJDLバックアップ分析と同じ構成で、ビルド・署名・リリースの手順を流用できる。
- OSのWebViewを使うため配布物が小さい。
- 入力送信やホットキーをRustで実装でき、OS依存処理を分離しやすい。

#### デメリット

- WebViewの挙動がOSごとに異なる。
- Rust と TypeScript の2言語を保守する。

### 案2: Electron

#### メリット

- 全OSで同じChromiumを使い、表示差が少ない。

#### デメリット

- 配布物が大きい。
入力送信には結局ネイティブモジュールが必要になる。
- 既存プロジェクトの資産を使えない。

## 採用理由

既存構成を再利用でき、OS依存の入力処理をRustに閉じ込められるため。

## 採用しなかった理由

Electronは配布サイズとネイティブモジュール管理の負担に見合う利点がない。

## 影響範囲

リポジトリ構成（`src/`、`src-tauri/`、`scripts/`）、ビルド・配布手順。

## 将来見直す条件

- 入力送信・ホットキーの要件をTauriとRustのcrateで満たせないと分かった場合。
- Linux（特にWayland）対応を必須にし、WebView依存が問題になった場合。

## 未確定事項

次の候補は採否を検証してから決める（`../05_discussions/platform-support.md`）。

- 入力送信: `enigo` crate
- グローバルホットキー: `tauri-plugin-global-shortcut`
- 設定ファイルのJSON: `serde`・`serde_json`（Tauriが内部で使うものと同じ。追加の依存を増やさない）
- プリセットのIDは時刻と連番から作り、UUIDのcrateは使わない

OS依存処理の構成は [OS差分をtraitと実装に切り出す](2026-12-09-platform-abstraction.md) に従う。

## 関連資料

- [Tauri 2](https://v2.tauri.app/)
