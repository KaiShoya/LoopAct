---
title: 検証計画
status: draft
priority: high
owner:
created: 2026-12-09
updated: 2026-12-09
related: ../03_spec/platform.md
tags: [qa]
---

# 検証計画

実際に入力を送る確認は自動テストに含めず、ここに手順と結果を残す。

## 自動テスト

| 対象 | 方法 |
| --- | --- |
| 設定の検証・停止条件・スケジュール | `cargo test`。`platform` のfakeと仮想時計を使う |
| 設定ファイルの読み書き・破損時の扱い | `cargo test`。一時ディレクトリを使う |
| 画面の表示状態と操作 | Vitest + Testing Library。Tauriコマンドはモックする |

## 実装前の検証（スパイク）

仕様の未検証事項を、実装に入る前に `tmp/spike/` で確かめる。結果はこの表と該当する仕様へ反映する。

| # | 内容 | OS | 結果 |
| --- | --- | --- | --- |
| S1 | スケールの異なる2台のディスプレイで、オーバーレイのクリック位置と、CGEventで送ったクリック位置が一致する | macOS | 先送り（[#1](https://github.com/KaiShoya/LoopAct/issues/1)） |
| S2 | `com.apple.symbolichotkeys` を読み、有効なショートカットのキーと修飾キーを取り出せる | macOS | 読めるが、利用者が変更した項目しかない。標準ショートカットとの重複検知は対応しないことにした |
| S3 | 高分解能タイマーで、10ms間隔・10秒間の送信回数が±2%以内 | Windows | 先送り（[#2](https://github.com/KaiShoya/LoopAct/issues/2)） |
| S4 | 2台のディスプレイで、`MOUSEEVENTF_VIRTUALDESK` の絶対座標がオーバーレイの位置と一致する | Windows | 先送り（[#3](https://github.com/KaiShoya/LoopAct/issues/3)） |
| S5 | 透過オーバーレイ（`macOSPrivateApi`）でクリックを受け取り、下のアプリへ届かない | macOS | 未実施 |

### 先送りした検証（2026-12-09）

S1・S3・S4は実機（複数ディスプレイ、Windows）が必要なため、将来の課題として先送りする。仕様どおりに実装し、検証するまでは次を保証しない。GitHub Issue（#1〜#3）で管理する。

- macOS: スケールの異なる複数ディスプレイでの座標指定（S1）
- Windows: 10ms付近の短い間隔での精度（S3）、複数ディスプレイでの座標指定（S4）

## リリース前の手動確認

- [ ] 要件の受け入れ条件（`../02_requirements/mvp.md`）をmacOS・Windowsの実機で確認する
- [ ] 他アプリが最前面の状態で、ホットキーによる開始・停止
- [ ] 停止後に入力が続かず、修飾キーが押されたまま残らない
- [ ] 旧版からのアプリ内更新と、macOSのアクセシビリティ権限の維持
