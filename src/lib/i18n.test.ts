import { expect, test } from "vitest";
import { translator, errorText } from "./i18n";
import { M } from "../main/messages";

test("通知のバージョンと進捗を保って翻訳する", () => {
  const t = translator("en");
  expect(t(M.updateAvailableTitle, { version: "0.2.1" })).toBe(
    "Update to v0.2.1",
  );
  expect(t(M.latestBody, { version: "0.1.0" })).toBe(
    "LoopAct v0.1.0 is up to date.",
  );
  expect(t(M.downloadingBody, { percent: 42 })).toBe(
    "42% (The app will restart automatically when complete.)",
  );
  expect(t(M.downloadingUnknown)).toBe(
    "The app will restart automatically when complete.",
  );
});
test("既定の案内文言をすべて翻訳し、不明なエラーは一般的な案内にする", () => {
  for (const text of Object.values(M))
    if (typeof text === "string")
      expect(translator("en")(text)).not.toMatch(/[ぁ-龠]/);
  expect(errorText("en", "不明な内部エラー")).toBe(
    "Try again. If the problem persists, restart the app.",
  );
  expect(translator("ja")("動作")).toBe("動作");
});

test("プリセット名は翻訳せずそのまま埋め込む", () => {
  expect(
    translator("en")("「{name}」を削除しますか？", { name: "日本語の設定" }),
  ).toBe("Delete “日本語の設定”?");
});
