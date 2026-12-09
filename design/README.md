# デザイン原本の運用

OpenPencilの原本と、その原本から生成した画像を管理する。
設計のコミットで要件・機能設計・画面設計・原本・対応表・画像を同期し、実装ではコミット済みの設計との一致を確認する。

## 配置

- `foundations/components.fig` — 共通部品の正本
- `foundations/catalog.json` — 部品の用途・状態・ノードID・版と参照画像
- `features/<機能名>.fig` — 機能別の原本
- `manifest.json` — 原本ファイル・画面コード・状態・ノードIDの対応
- `previews/<機能名>/` — 原本から生成したPNG
- `tooling/` — 版を固定したOpenPencil CLIの実行環境

画面設計書は `../docs/03_spec/screens/` に置く。
ノードIDは必ず原本ファイルと組で扱う。

## プロジェクトで確定する手順

### ツール

- OpenPencil CLI `@open-pencil/cli` 0.18.0 を `tooling/` に固定する。
- 導入は `npm --prefix design/tooling ci` とする。
- 呼び出しは `npm run design:cli -- <サブコマンド>` を使う。
- 原本はファイルとして扱うため、OpenPencilアプリは必須ではない。
アプリで開いている原本へCLIから書き込まない。

### 編集・保存・出力

| 目的 | コマンド |
| --- | --- |
| 構造の確認 | `npm run design:cli -- tree design/features/main.fig --depth 1` |
| 編集して保存 | `npm run design:cli -- eval design/features/main.fig -w --stdin < 編集.js` |
| 画像の出力 | `npm run design:export`（画面コードを渡すとその画面だけ） |
| 対応の確認 | `npm run design:check` |

`eval` はFigmaのプラグインAPIで原本を編集する。
保存してもノードIDは変わらない。
HTMLから取り込み直すとノードIDが変わるため、取り込みは初版の作成だけに使う。
初版はHTMLから `import --components --variables` で作り、フォントと自動レイアウトを `eval` で整えた。

画像は必ず `--font-policy strict` で出力し、フォントの置き換えがあれば失敗させる。

### フォント

- 本文・見出しは「Hiragino Sans」（W3・W6・W7）を使う。
- 取り込み直後の文字はInterになるため、`eval` でヒラギノ角ゴに置き換える。
- `design:check` はヒラギノ角ゴ以外のフォントが残っていないかを確認する。

### 共有プラグインデータ

名前空間は `loopact` とする。

| 対象 | キー | 値 |
| --- | --- | --- |
| アートボード | `screen_code` | 画面コード（例：`MAIN-01`） |
| 部品セット | `component_key` | 部品キー（例：`FND-01`） |
| 部品セット | `catalog_version` | 部品一覧の版 |
| 機能内の部品の複製 | `source_file`・`source_node_id` | 参照元の原本とノードID |

### 部品の複製

機能別の原本は、先頭に非表示の `FND-library` フレームを持ち、使う部品セットを複製して置く。
複製と参照元の対応は `features/<機能名>.components.json` に記録する。
部品を変更したら、部品の原本・複製・`catalog.json` の版を同じ変更で更新する。

### Git LFS

`design/**/*.fig` と `design/previews/**/*.png` をGit LFSで管理する（`.gitattributes`）。

### 進め方

共通部品の確認・再利用・拡張を先に行い、不足する部品を設計してから画面を組み立てる。
同一原本を並行する作業で編集しない。
変更後は原本の再オープンとPNG生成を確認し、フォント置換・クリッピング・参照切れを検査する。

## 既存原本からの移行

適用先の既存原本、参照元、メタデータ、出力処理を調べ、移行計画を先に確定する。
旧原本の保持・廃止はその計画で決め、標準の適用だけで旧原本を削除・変換しない。
画面メタデータは新規文書から `design_tool`・`design_file`・`design_node_id` を使う。
既存のキーは利用箇所の確認後に移行する。
