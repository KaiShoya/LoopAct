import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { describe, expect, test } from "vitest";
import type { UpdateProgress } from "../api/types";
import { baseState, fakeApi } from "../test/fakeApi";
import { MainScreen } from "./MainScreen";
import { openAppMenu } from "../test/appMenu";
import { M } from "./messages";

async function setup(state = baseState()) {
  const f = fakeApi(state);
  render(<MainScreen api={f.api} />);
  await screen.findByRole("heading", { name: "LoopAct" });
  return f;
}

const button = (name: string) =>
  screen.getByRole("button", { name }) as HTMLButtonElement;

function checkFromAppMenu() {
  openAppMenu();
  fireEvent.click(button("アップデートを確認"));
}

describe("アプリ内更新", () => {
  test("手動で確認して更新があれば、版と変更点の1行目を出し、更新を始めると進捗を出す", async () => {
    const f = await setup();
    f.api.checkUpdate.mockResolvedValueOnce({
      available: true,
      version: "0.2.0",
      notes: "連打の精度を改善\n詳細",
    });
    let progress: ((p: UpdateProgress) => void) | undefined;
    f.api.installUpdate.mockImplementationOnce((onProgress) => {
      progress = onProgress;
      return new Promise(() => {});
    });
    checkFromAppMenu();
    expect(await screen.findByText("v0.2.0 に更新できます")).toBeTruthy();
    expect(screen.getByText("連打の精度を改善")).toBeTruthy();
    expect(screen.queryByText("詳細")).toBeNull();

    fireEvent.click(button("更新して再起動"));
    expect(await screen.findByText(M.downloadingTitle)).toBeTruthy();
    act(() => progress!({ downloaded: 42, total: 100 }));
    expect(
      screen.getByText("42%（完了すると自動で再起動します）"),
    ).toBeTruthy();
    expect(screen.getByRole("progressbar").getAttribute("aria-valuenow")).toBe(
      "42",
    );
    openAppMenu();
    expect(button("アップデートを確認").disabled).toBe(true);
  });

  test("最新なら知らせて閉じられる", async () => {
    await setup();
    checkFromAppMenu();
    expect(await screen.findByText(M.latestTitle)).toBeTruthy();
    expect(screen.getByText("LoopAct v0.1.0 は最新です。")).toBeTruthy();
    fireEvent.click(button("閉じる"));
    expect(screen.queryByText(M.latestTitle)).toBeNull();
  });

  test("確認中はバナーを出し、メニューからの二重実行を止める", async () => {
    const f = await setup();
    f.api.checkUpdate.mockReturnValueOnce(new Promise(() => {}));
    checkFromAppMenu();
    expect(screen.getByText("確認しています…")).toBeTruthy();
    openAppMenu();
    expect(button("アップデートを確認").disabled).toBe(true);
    act(() => f.emitUpdateCheckRequested());
    expect(f.api.checkUpdate).toHaveBeenCalledOnce();
  });

  test("手動確認に失敗したらエラーを出し、再試行で確認し直す", async () => {
    const f = await setup();
    f.api.checkUpdate.mockRejectedValueOnce({
      code: "UPDATE_FAILED",
      message: "x",
    });
    checkFromAppMenu();
    expect(await screen.findByText(M.updateFailedTitle)).toBeTruthy();
    expect(screen.getByText(M.updateFailedBody)).toBeTruthy();
    fireEvent.click(button("再試行"));
    await waitFor(() => expect(f.api.checkUpdate).toHaveBeenCalledTimes(2));
    expect(await screen.findByText(M.latestTitle)).toBeTruthy();
  });

  test("適用に失敗したら、再試行で適用し直す", async () => {
    const f = await setup();
    f.api.installUpdate.mockRejectedValueOnce({
      code: "UPDATE_FAILED",
      message: "x",
    });
    act(() => f.emitUpdateAvailable({ version: "0.2.0", notes: "" }));
    fireEvent.click(button("更新して再起動"));
    expect(await screen.findByText(M.updateFailedTitle)).toBeTruthy();
    fireEvent.click(button("再試行"));
    await waitFor(() => expect(f.api.installUpdate).toHaveBeenCalledTimes(2));
    expect(f.api.checkUpdate).not.toHaveBeenCalled();
  });

  test("起動時の確認で見つかった更新を出し、連打中は適用できない", async () => {
    const f = await setup();
    act(() => f.emitUpdateAvailable({ version: "0.2.0", notes: "変更点" }));
    expect(screen.getByText("v0.2.0 に更新できます")).toBeTruthy();
    expect(button("更新して再起動").disabled).toBe(false);
    act(() => f.emitRun({ kind: "running", startedAt: 0, sent: 0 }));
    expect(button("更新して再起動").disabled).toBe(true);
  });

  test("トレイから確認を求められたら確認する", async () => {
    const f = await setup();
    act(() => f.emitUpdateCheckRequested());
    await waitFor(() => expect(f.api.checkUpdate).toHaveBeenCalledTimes(1));
    expect(await screen.findByText(M.latestTitle)).toBeTruthy();
  });

  test("新しい版の設定を読んだときの案内から確認できる", async () => {
    const f = await setup(baseState({ notice: "newerSettings" }));
    fireEvent.click(
      screen.getAllByRole("button", { name: "アップデートを確認" })[0],
    );
    await waitFor(() => expect(f.api.checkUpdate).toHaveBeenCalledTimes(1));
  });
});
