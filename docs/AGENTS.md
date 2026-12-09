# ドキュメントガイド

## docs の役割

`docs/` はプロダクト仕様の唯一の正本（Source of Truth）。実装より先にドキュメントを更新する。

## ディレクトリの責務

- `01_product/` — ビジョン、MVP、ペルソナ、コンセプト
- `02_requirements/` — 何を実現したいか。実装方法は書かない
- `03_spec/` — 実装方法・API・DB・UI 挙動。Why は書かない。画面ごとの仕様は `03_spec/screens/`
- `04_decisions/` — ADR。技術選定／ライブラリ採否／DB・API 設計変更／アーキテクチャ変更／運用ルール変更のときに追加
- `05_discussions/` — 未確定事項のみ。結論が出たら close し、requirements/spec へ反映、必要なら decision を作成
- `00_templates/` — 新規ドキュメントのテンプレート。テンプレ自体を正本として参照しない

## 作業フロー

新機能を追加する場合:

1. `02_requirements/` を更新
2. 必要なら `05_discussions/` を追加
3. `03_spec/` を作成・更新
4. 採用した設計は `04_decisions/` に記録
5. 実装

## 決定記録に残すこと

背景 / 決定事項 / 理由 / 採用しなかった案 / 影響範囲 / 将来見直す条件

## 完了前チェック

`docs/` を変更したら確認する:

- `01_product/` を更新する必要はないか
- `02_requirements/` を更新したか
- `03_spec/` を更新したか
- `04_decisions/` が必要ではないか
- `05_discussions/` を close できるか
- `docs/README.md` の主要ドキュメント一覧を更新する必要はないか
