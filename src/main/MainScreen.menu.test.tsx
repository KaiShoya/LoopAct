import { fireEvent, render, screen, within } from "@testing-library/react";
import { expect, test } from "vitest";
import { MainScreen } from "./MainScreen";
import { baseState, fakeApi } from "../test/fakeApi";
import { openAppMenu, openAppSettings } from "../test/appMenu";

test("全体の設定とバージョンはアプリ設定にまとめる", async () => {
  render(<MainScreen api={fakeApi().api} />);
  await screen.findByRole("button", { name: "アプリメニュー" });
  expect(screen.queryByText("LoopAct v0.1.0")).toBeNull();
  expect(screen.queryByRole("group", { name: "表示言語" })).toBeNull();
  expect(
    screen.queryByRole("button", { name: "開始・停止のホットキー" }),
  ).toBeNull();
  expect(screen.getByRole("group", { name: "プリセット" })).toBeTruthy();

  const opener = openAppSettings();
  const settings = screen.getByRole("dialog", { name: "アプリ設定" });
  expect(
    within(settings).getByRole("button", { name: "開始・停止のホットキー" }),
  ).toBeTruthy();
  expect(
    within(settings).getByRole("radiogroup", { name: "表示言語" }),
  ).toBeTruthy();
  const version = within(settings).getByRole("group", { name: "バージョン" });
  expect(within(version).getByText("LoopAct v0.1.0")).toBeTruthy();
  expect(settings.textContent?.endsWith("LoopAct v0.1.0")).toBe(true);
  fireEvent.click(within(settings).getByRole("button", { name: "閉じる" }));
  expect(screen.queryByRole("dialog", { name: "アプリ設定" })).toBeNull();
  expect(document.activeElement).toBe(opener);
});

test("Escと外側のクリックでメニューを閉じる", async () => {
  render(<MainScreen api={fakeApi().api} />);
  await screen.findByRole("button", { name: "アプリメニュー" });
  const opener = openAppMenu();
  fireEvent.keyDown(screen.getByRole("button", { name: "アプリ設定" }), {
    key: "Escape",
  });
  expect(opener.getAttribute("aria-expanded")).toBe("false");
  expect(document.activeElement).toBe(opener);
  openAppMenu();
  fireEvent.pointerDown(screen.getByRole("heading", { name: "LoopAct" }));
  expect(opener.getAttribute("aria-expanded")).toBe("false");
});

test("保存済みホットキーの登録失敗からアプリ設定を開ける", async () => {
  const { api } = fakeApi(
    baseState({ hotkeyStatus: { kind: "failed", reason: "other" } }),
  );
  render(<MainScreen api={api} />);
  const alert = await screen.findByRole("alert");
  fireEvent.click(within(alert).getByRole("button", { name: "アプリ設定" }));
  expect(screen.getByRole("dialog", { name: "アプリ設定" })).toBeTruthy();
});

test("連打中はホットキー変更を無効にし、設定から停止できる", async () => {
  const { api } = fakeApi(
    baseState({ run: { kind: "running", startedAt: 0, sent: 2 } }),
  );
  render(<MainScreen api={api} />);
  await screen.findByRole("button", { name: "アプリメニュー" });
  openAppSettings();
  const settings = within(screen.getByRole("dialog", { name: "アプリ設定" }));
  expect(
    (
      settings.getByRole("button", {
        name: "開始・停止のホットキー",
      }) as HTMLButtonElement
    ).disabled,
  ).toBe(true);
  fireEvent.click(settings.getByRole("button", { name: "停止（F6）" }));
  expect(api.stopRun).toHaveBeenCalledOnce();
});
