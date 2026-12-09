// 文言は docs/03_spec/screens/main.md の「表示する内容」を正とする。
export const M = {
  interval: "間隔は10〜86,400,000ミリ秒で指定してください。",
  count: "回数は1〜1,000,000回で指定してください。",
  seconds: "時間は1〜86,400秒で指定してください。",
  shortInterval:
    "短い間隔のクリックは、受け取るアプリがダブルクリックとして扱う場合があります。",
  cursorNote: "連打中にカーソルを動かすと、クリック位置も動きます。",
  manualNote: "ホットキーか停止ボタンで止めるまで続けます。",
  hotkeyNote:
    "OSや他のアプリのショートカットと重なっていても、検知できない場合があります。",
  hotkeyTaken:
    "このキーは他のアプリが使用中のため登録できませんでした。別のキーを指定してください。",
  blocked: "開始できません。上の表示を確認してください。",
  nameEmpty: "名前を入力してください。",
  nameTooLong: "名前は40文字以内で入力してください。",
  noPresets: "保存したプリセットはありません。",
  permissionTitle: "アクセシビリティの許可が必要です",
  permissionBody:
    "クリックやキー入力を送るには、システム設定でLoopActにアクセシビリティを許可してください。",
  sendFailedTitle: "連打を止めました",
  resetTitle: "設定を初期化しました",
  resetBody:
    "設定を読み込めなかったため、初期値で起動しました。元のファイルは別名で残しています。",
  newerTitle: "設定を保存できません",
  newerBody:
    "新しいバージョンのLoopActで保存された設定です。アップデートすると保存できるようになります。",
  internalTitle: "処理を完了できませんでした",
  internalBody:
    "もう一度お試しください。続く場合はアプリを再起動してください。",
  updateAvailableTitle: (v: string) => `v${v} に更新できます`,
  downloadingTitle: "更新をダウンロードしています",
  downloadingBody: (percent: number | null) =>
    percent === null
      ? "完了すると自動で再起動します"
      : `${percent}%（完了すると自動で再起動します）`,
  updateFailedTitle: "更新できませんでした",
  updateFailedBody: "通信を確認して、もう一度お試しください。",
  latestTitle: "最新のバージョンです",
  latestBody: (v: string) => `LoopAct v${v} は最新です。`,
} as const;
