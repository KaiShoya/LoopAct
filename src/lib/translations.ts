// 日本語の既定文言と英語訳。利用者の入力はこの辞書に渡さない。
export const english: Record<string, string> = {
  アプリメニュー: "App menu",
  アプリ設定: "App settings",
  バージョン: "Version",
  ホットキーを登録できませんでした: "Could not register the hotkey",
  "アプリ設定で別のキーを指定してください。":
    "Choose a different hotkey in App settings.",
  "表示言語を保存できませんでした。": "Could not save the display language.",
  "開始（{hotkey}）": "Start ({hotkey})",
  "停止（{hotkey}）": "Stop ({hotkey})",
  "連打中 ・ 送信 {count}回 ・ 経過 {elapsed}":
    "Running · Sent {count} · Elapsed {elapsed}",
  "ホットキー {hotkey} でも開始・停止できます。":
    "You can also start and stop with {hotkey}.",
  "{name}の名前を変更": "Rename {name}",
  "{name}を削除": "Delete {name}",
  "「{name}」を上書きしますか？": "Overwrite “{name}”?",
  "「{name}」を削除しますか？": "Delete “{name}”?",
  "v{version} に更新できます": "Update to v{version}",
  "LoopAct v{version} は最新です。": "LoopAct v{version} is up to date.",
  "{percent}%（完了すると自動で再起動します）":
    "{percent}% (The app will restart automatically when complete.)",
  キー: "Key",
  動作: "Action",
  クリック: "Click",
  キー入力: "Key press",
  ボタン: "Button",
  左: "Left",
  右: "Right",
  中: "Middle",
  回数: "Count",
  シングル: "Single",
  ダブル: "Double",
  送るキー: "Key to send",
  クリック位置: "Click position",
  現在のカーソル位置: "Current cursor",
  座標を指定: "Fixed position",
  未設定: "Not set",
  画面で指定: "Pick on screen",
  間隔: "Interval",
  "間隔（ミリ秒）": "Interval (milliseconds)",
  ミリ秒: "ms",
  停止条件: "Stop condition",
  手動で止めるまで: "Until stopped",
  時間: "Duration",
  回: "times",
  "時間（秒）": "Duration (seconds)",
  秒: "seconds",
  "開始・停止のホットキー": "Start/stop hotkey",
  プリセット: "Presets",
  プリセット名: "Preset name",
  保存: "Save",
  キャンセル: "Cancel",
  適用: "Apply",
  名前変更: "Rename",
  削除: "Delete",
  現在の設定を保存: "Save current settings",
  "確認しています…": "Checking…",
  アップデートを確認: "Check for updates",
  プリセットを保存: "Save preset",
  名前: "Name",
  上書き: "Overwrite",
  "同じ名前のプリセットがあります。現在の設定で置き換えます。":
    "A preset with this name already exists. It will be replaced with the current settings.",
  "この操作は取り消せません。": "This action cannot be undone.",
  閉じる: "Dismiss",
  再試行: "Retry",
  システム設定を開く: "Open System Settings",
  更新して再起動: "Update and restart",
  停止中: "Stopped",
  連打中: "Running",
  キーを押してください: "Press a key",
  Escで取り消し: "Esc to cancel",
  変更: "Change",
  クリックして指定: "Click to record",
  座標指定: "Pick a position",
  "クリックした位置を登録します。Escで取り消し":
    "Click to select a position. Press Esc to cancel.",
  表示言語: "Language",
  OSに合わせる: "System default",
  "OSの言語が日本語のときは日本語、それ以外は英語で表示します。":
    "Uses Japanese when the OS language is Japanese, and English otherwise.",
  "間隔は10〜86,400,000ミリ秒で指定してください。":
    "Enter an interval from 10 to 86,400,000 milliseconds.",
  "回数は1〜1,000,000回で指定してください。":
    "Enter a count from 1 to 1,000,000.",
  "時間は1〜86,400秒で指定してください。":
    "Enter a duration from 1 to 86,400 seconds.",
  "短い間隔のクリックは、受け取るアプリがダブルクリックとして扱う場合があります。":
    "At short intervals, the receiving app may treat clicks as double-clicks.",
  "連打中にカーソルを動かすと、クリック位置も動きます。":
    "Moving the cursor while running also moves the click position.",
  "ホットキーか停止ボタンで止めるまで続けます。":
    "Continues until you press the hotkey or the Stop button.",
  "OSや他のアプリのショートカットと重なっていても、検知できない場合があります。":
    "Conflicts with OS or other app shortcuts may not be detected.",
  "このキーは他のアプリが使用中のため登録できませんでした。別のキーを指定してください。":
    "This hotkey could not be registered because another app is using it. Choose another key.",
  "開始できません。上の表示を確認してください。":
    "Cannot start. Check the messages above.",
  "名前を入力してください。": "Enter a name.",
  "名前は40文字以内で入力してください。": "Use a name of up to 40 characters.",
  "保存したプリセットはありません。": "No saved presets.",
  アクセシビリティの許可が必要です: "Accessibility permission required",
  "クリックやキー入力を送るには、システム設定でLoopActにアクセシビリティを許可してください。":
    "Allow LoopAct in System Settings > Accessibility to send clicks and key presses.",
  連打を止めました: "Stopped sending input",
  設定を初期化しました: "Settings were reset",
  "設定を読み込めなかったため、初期値で起動しました。元のファイルは別名で残しています。":
    "Settings could not be loaded, so defaults were used. The original file was kept under another name.",
  設定を保存できません: "Settings cannot be saved",
  "新しいバージョンのLoopActで保存された設定です。アップデートすると保存できるようになります。":
    "These settings were saved by a newer version of LoopAct. Update the app to save changes.",
  処理を完了できませんでした: "Could not complete the operation",
  "もう一度お試しください。続く場合はアプリを再起動してください。":
    "Try again. If the problem persists, restart the app.",
  更新をダウンロードしています: "Downloading update",
  完了すると自動で再起動します:
    "The app will restart automatically when complete.",
  更新できませんでした: "Could not update",
  "通信を確認して、もう一度お試しください。":
    "Check your connection and try again.",
  最新のバージョンです: "You are up to date",
  "クリック位置を指定してください。": "Choose a click position.",
  "送るキーを指定してください。": "Choose a key to send.",
  "このキーは指定できません。": "This key is not supported.",
  "ホットキーと同じキーは送れません。別のキーを指定してください。":
    "The key to send must differ from the hotkey. Choose another key.",
  "このキーはホットキーに使えません。別のキーを指定してください。":
    "This key cannot be used as a hotkey. Choose another key.",
  "同じ名前のプリセットがあります。別の名前を入力してください。":
    "A preset with this name already exists. Enter another name.",
  "プリセットは100件まで保存できます。不要なものを削除してください。":
    "You can save up to 100 presets. Delete an unused preset first.",
  "プリセットが見つかりません。": "Preset not found.",
  "指定した座標がどの画面にもありません。もう一度指定してください。":
    "The selected position is outside all screens. Pick a position again.",
  "座標の指定中は開始できません。": "Cannot start while picking a position.",
  "入力を送れなかったため停止しました。もう一度開始してください。":
    "Stopped because input could not be sent. Try starting again.",
  "設定を保存できませんでした。": "Could not save settings.",
  "連打中は変更できません。停止してから操作してください。":
    "Stop sending input before making changes.",
  "連打を開始できませんでした。": "Could not start sending input.",
  "連打中は座標を指定できません。":
    "Stop sending input before picking a position.",
};
