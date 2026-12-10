# ドキュメント

このディレクトリはプロダクト仕様の唯一の正本（Source of Truth）です。
コミットしない作業用成果物はリポジトリルートの `tmp/<作業名>/` に置きます。

## 文書を読む・作る

文書の責務と更新手順は[ドキュメントガイド](AGENTS.md)、新規作成時の型は[テンプレート一覧](00_templates/README.md)を参照する。
このREADMEは主要資料への入口とし、個別機能の詳細は機能別設計から辿る。

共通スキルの採用版・導入・更新方法は、各自の端末に配置する `06_execution/skills.md` を参照する。
このリポジトリは公開のため、このガイドはGitで追跡しない。

## ディレクトリ構成

| ディレクトリ | 内容 |
| --- | --- |
| `00_templates/` | 新規ドキュメントのテンプレート |
| `01_product/` | プロダクト概要・コンセプト・ビジョン・MVP・ペルソナ |
| `02_requirements/` | ユーザー要件・画面要件・ユースケース（何を実現するか。実装方法は書かない） |
| `03_spec/` | 実装仕様・API・DB・画面仕様（どう実装するか。Why は書かない） |
| `04_decisions/` | 決定記録（ADR）。`YYYY-MM-DD-<slug>.md` |
| `05_discussions/` | 未確定事項・設計議論 |
| `06_execution/` | 開発・デプロイ・QA・リリースの実行資料 |

## 主要ドキュメント

- [MVP要件](02_requirements/mvp.md)
- [アプリ内更新と配布](02_requirements/updates.md)
- [アーキテクチャ](03_spec/architecture.md)
- [連打の動作](03_spec/automation.md)
- [OS実装](03_spec/platform.md)
- [コマンドとイベント](03_spec/commands.md)
- [設定とプリセットの保存](03_spec/settings.md)
- [表示言語](03_spec/localization.md)
- [アプリ内更新](03_spec/updater.md)
- 画面: [画面一覧](03_spec/screens/README.md)、[メイン](03_spec/screens/main.md)、[座標指定オーバーレイ](03_spec/screens/point-picker.md)、[メニューバー／通知領域](03_spec/screens/tray.md)
- [検証計画](06_execution/verification.md)、[リリース手順](06_execution/releases.md)
- [Windows版のStore限定配布](06_execution/windows-store.md)
- [技術構成の決定](04_decisions/2026-12-09-tech-stack.md)
- [入力送信とホットキーのライブラリ](04_decisions/2026-12-09-input-backends.md)
- [OS差分をtraitと実装に切り出す](04_decisions/2026-12-09-platform-abstraction.md)
- [公開GitHub Releasesからのアプリ内更新](04_decisions/2026-12-09-public-updater.md)
- [対象OSと入力送信の制約](05_discussions/platform-support.md)

## status

| status | 意味 |
| --- | --- |
| draft | 作成中 |
| discussion | 議論中 |
| approved | 承認済み |
| implemented | 実装済み |
| deprecated | 廃止 |

## priority

critical / high / medium / low / icebox
