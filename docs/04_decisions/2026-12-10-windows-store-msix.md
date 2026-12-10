---
title: Windows版をMSIXで限定配布する
status: approved
priority: high
created: 2026-12-10
updated: 2026-12-10
related: ../02_requirements/updates.md, ../03_spec/updater.md, ../06_execution/windows-store.md
tags: [windows, release]
---

# 結論

Windows 11 x64版をMSIXにして、Microsoft Storeの限定公開で検証する。
Store版の更新にはMicrosoft Storeを使う。

## 背景と理由

未署名のNSIS版が、スマート アプリ コントロールを有効にしたWindows実機で起動できなかった。
Microsoft Storeは、審査を通過したMSIXの署名と更新配信を扱う。
個人開発の初回配布で、公開用の証明書を購入する必要がない。

## 検討した案

- GitHubのNSIS版に公開用のコード署名を付ける場合、証明書の取得と運用が必要になる。
  日本在住の個人はAzure Artifact SigningのPublic Trustの対象外。
- NSIS版をStoreに登録する方法でも、公開用のコード署名は開発者が用意する。
- 提出用はWindows SDKのMakeAppxで作る。
  手元のMacで構成を検証するときは、Microsoft MSIX SDKのMakeMsixで同じ内容を包む。

## 影響範囲

- Store版では既存の更新メニューからMicrosoft Storeの更新ページを開く。
  アプリ内でGitHubへ確認したり、インストーラーを取得したりしない。
- 提出用パッケージにはPartner Centerが発行した識別情報を入れる。
  ローカルで構成を検証するときは、提出用とは別の識別情報を使う。
- macOS・既存のNSISのビルドとGitHubの更新経路は継続する。
  Store版とNSIS版の設定の引き継ぎは限定配布の対象外とする。

## 将来見直す条件

Store版でグローバルホットキーや他アプリへの入力が使えない場合、または審査の条件を満たせない場合に、Windowsの配布経路を見直す。

## 関連資料

- [Microsoftのコード署名ガイド](https://learn.microsoft.com/ja-jp/windows/apps/package-and-deploy/code-signing-options)
- [Microsoft MSIX SDK](https://github.com/microsoft/msix-packaging)
