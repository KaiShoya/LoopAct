# LoopAct

[English](README.md)

LoopActは、マウスクリックやキー入力を指定した間隔で繰り返すアプリです。  
別のアプリを操作しながら、F6で開始・停止できます。  
このキーは設定で変更できます。

## LoopActを入手する

対象は **macOS 26以降（Apple Silicon）** と **Windows 11（x64）** です。

v0.1.0の配布ファイルを作成し、公開前の実機確認を残しています。  
今すぐ試すには[ソースから起動](#ソースから起動する)してください。  
配布ファイルは公開後に[GitHub Releases](https://github.com/KaiShoya/LoopAct/releases)から入手できます。

- **macOS**は`.dmg`を開き、LoopActを「アプリケーション」にコピーします。  
  Appleの公証を受けていないため、初回起動がブロックされる場合があります。  
  [Appleのアプリ起動ガイド](https://support.apple.com/ja-jp/102445)
- **Windows**は`-setup.exe`を実行します。  
  現在のWindows版は未署名のため、SmartScreenの警告やスマート アプリ コントロールによる起動のブロックが起きる場合があります。\
  インストーラーは日本語です。\
  アプリの表示は起動後に英語へ変更できます。\
  [Microsoftのスマート アプリ コントロールFAQ](https://support.microsoft.com/ja-jp/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions)

両OSでのインストールと基本動作は、実機での確認が残っています。  
v0.1.0からの更新は、次の配布版で確認します。  
[検証記録](docs/06_execution/verification.md)

## クリックやキー入力を繰り返す

1. macOSでは、LoopActの「システム設定を開く」を押し、「プライバシーとセキュリティ」→「アクセシビリティ」でLoopActを許可します。  
   [Appleのアクセシビリティ権限ガイド](https://support.apple.com/ja-jp/guide/mac-help/mh43185/mac)
2. 「クリック」か「キー入力」を選びます。  
   クリックでは、左・右・中ボタン、シングル・ダブル、現在のカーソル位置・固定座標を選べます。  
   キー入力では、送りたいキーを記録します。  
   CtrlやShiftなどを組み合わせることもできます。
3. 間隔と停止条件を決めます。  
   初めは **500ミリ秒で3回** を目安に試してください。  
   指定時間で止めたり、手動で止めるまで続けたりすることもできます。
4. 入力を届けたいアプリを前面に出し、必要に応じてカーソルを移動して **F6** を押します。  
   連打中は、もう一度 **F6** を押すか、画面や常駐メニューの「停止」を選びます。  
   指定回数や時間で止まった後にF6を押すと再び始まるので、先に状態を確認してください。

固定座標を使う場合は「画面で指定」を押し、クリックしたい位置を選びます。  
Escか右クリックで取り消せます。  
指定画面は約30秒で閉じます。

設定画面を閉じても、LoopActはmacOSのメニューバーやWindowsの通知領域に残ります。  
再表示は「設定を開く」、終了は「LoopAct を終了」を選びます。

## 設定を保存する・表示言語を変える

「現在の設定を保存」で設定に名前を付け、プリセットとして保存できます。  
一覧から適用、名前変更、削除ができます。

右上の「…」から「アプリ設定」を開きます。  
F6を変更するには「開始・停止のホットキー」を使います。  
キーを記録している間は、ホットキーが一時的に無効になります。  
新しいキーを登録できなかった場合は、前の設定が残ります。

「表示言語」では「OSに合わせる」「日本語」「English」を選べます。  
「OSに合わせる」では、OSの言語が日本語なら日本語、それ以外なら英語で表示します。  
インストール済みのバージョンは、アプリ設定の一番下に表示します。

## 動作の制限

- 一度に繰り返せる動作は1種類です。  
  間隔は10ミリ秒から指定できます。  
  短い間隔のシングルクリックは、受け取るアプリがダブルクリックとして扱う場合があります。
- 入力は前面のアプリへ送ります。  
  Windowsでは、管理者権限で動くアプリに入力が届かない場合があります。

## 設定の保存先と更新の通信

動作の設定、ホットキー、プリセット、表示言語は端末内に保存します。  
送信したクリックやキーはログに残さず、外部にも送りません。  
[設定ファイルの保存先](docs/03_spec/settings.md#保存先)

起動後にGitHubへ接続して更新を確認します。  
右上の「…」や常駐メニューの「アップデートを確認」から手動でも確認できます。  
適用するには「更新して再起動」を選んでください。

## ソースから起動する

[`.node-version`](.node-version)で指定したNode.js、Rust stable、各OSの開発ツールを用意します。\
[Tauriの開発要件](https://v2.tauri.app/start/prerequisites/)

リポジトリのルートで実行します。

```sh
npm ci
npm run desktop:dev
```

macOSで`.app`を開いてアクセシビリティ権限を設定する場合は、`npm run desktop:build`を実行し、`src-tauri/target/release/bundle/macos/LoopAct.app`を開きます。  
Windowsのローカル用インストーラーは`npm run desktop:build:windows`で作れます。

画面とRustのテストは次のコマンドで実行します。

```sh
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

デスクトップ部分はTauriとRust、画面はReactとTypeScriptで実装しています。  
[プロジェクトの文書](docs/README.md) · [リリース手順](docs/06_execution/releases.md) · [不具合の報告](https://github.com/KaiShoya/LoopAct/issues)

## ライセンス

[MIT](LICENSE)
