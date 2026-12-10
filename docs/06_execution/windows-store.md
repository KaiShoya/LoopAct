---
title: Windows版のStore限定配布
status: approved
priority: high
created: 2026-12-10
updated: 2026-12-10
related: ../04_decisions/2026-12-10-windows-store-msix.md, ../03_spec/updater.md
tags: [windows, release, qa]
---

# パッケージを用意する

対象はWindows 11 x64。
既存のTauri実行ファイルをWindowsデスクトップアプリとしてMSIXに包む。
Windows 11に含まれるWebView2を使う。

Partner Centerでアプリ名を予約し、[製品 ID](https://learn.microsoft.com/windows/apps/publish/view-app-identity-details)に表示される3項目を手元の `tmp/msix/store-identity.json` に記録する。

```json
{
  "name": "Package/Identity/Name の値",
  "publisher": "Package/Identity/Publisher の値",
  "publisherDisplayName": "Package/Properties/PublisherDisplayName の値"
}
```

WindowsでRustのx64 MSVCターゲットとWindows SDKを用意する。
`MakeAppx.exe` が使える開発者用プロンプトで実行する。

```powershell
npm ci
npm run desktop:msix -- --identity tmp/msix/store-identity.json
```

出力は `tmp/msix/LoopAct_<パッケージバージョン>_x64.msix`。
アプリ版 `major.minor.patch` を、Store向けの4桁の版 `major+1.minor.patch.0` に変換する。
例えばアプリ版 `0.1.0` は `1.1.0.0` になる。
MSIXはPartner Centerへの提出用とし、審査後にMicrosoft Storeが署名する。

`--preview` を使うと、ローカル検証用IDで `-preview.msix` を作る。
Macで構成を検証するときは、`cargo-xwin` を `PATH` に加え、`--makemsix <実行ファイル>` でMicrosoft MSIX SDKのMakeMsixを指定する。

## 限定配布

1. Partner Centerの「価格と使用可能状況」で、初回の公開範囲を `Private audience` にする。
   登録するメールアドレスは、テスターがWindowsのMicrosoft StoreにサインインするMicrosoftアカウントを使う。
2. 正式なIDを入れたMSIXをアップロードし、登録情報と審査メモを入力する。
   審査メモに、連打は利用者の操作で開始・停止し、前面のウィンドウへクリックやキー入力を送ることを記載する。
3. 審査後に限定グループへ配布し、下の項目を実機で確認する。
   一般公開は限定配布の結果を確認してから判断する。

## 実機確認

| 操作 | 期待結果 |
| --- | --- |
| スマート アプリ コントロールをオンにしてStoreから導入し、スタートメニューから起動 | インストールと初回起動が成功する |
| 他アプリでグローバルホットキーを押し、クリック・キー入力を開始・停止 | 指定した入力が届き、停止後は入力が続かない |
| 画面で座標を選ぶ、Escで取り消す、10msで10秒間計測する | 座標指定と取り消しが成功する。クリックは1,000回の±2%以内 |
| メイン画面と通知領域の「アップデートを確認」を選択 | Microsoft Storeの更新ページが開く。LoopActに更新結果のバナーを表示しない |
| Store経由で次の版へ更新する | 新しい版が起動し、設定・プリセットが引き継がれる |

結果は[検証記録](verification.md)に記載する。

- [Storeの公開範囲設定](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/visibility-options)
- [MSIXのパッケージ要件](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/package-version-numbering?pivots=store-installer-msix)
