import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { describe, expect, test, vi } from "vitest";
import { baseState, fakeApi } from "../test/fakeApi";
import { openAppSettings } from "../test/appMenu";
import { MainScreen } from "./MainScreen";
import { M } from "./messages";

async function setup(state = baseState()) {
  const f = fakeApi(state);
  render(<MainScreen api={f.api} now={() => 12_000} />);
  await screen.findByRole("heading", { name: "LoopAct" });
  return f;
}

const startButton = () => screen.getByRole("button", { name: /^開始（/ });

describe("メイン画面", () => {
  test("基本形：停止中で開始できる", async () => {
    await setup();
    expect(screen.getByText("停止中")).toBeTruthy();
    expect(startButton().textContent).toBe("開始（F6）");
    expect((startButton() as HTMLButtonElement).disabled).toBe(false);
    expect(
      screen.getByText("ホットキー F6 でも開始・停止できます。"),
    ).toBeTruthy();
    expect(screen.getByText(M.noPresets)).toBeTruthy();
  });

  test("間隔の変更は少し待ってから保存し、短い間隔を警告する", async () => {
    vi.useFakeTimers();
    try {
      const f = fakeApi();
      render(<MainScreen api={f.api} />);
      await act(async () => {
        await vi.runOnlyPendingTimersAsync();
      });
      fireEvent.change(screen.getByLabelText("間隔（ミリ秒）"), {
        target: { value: "50" },
      });
      expect(screen.getByText(M.shortInterval)).toBeTruthy();
      expect(f.api.saveConfig).not.toHaveBeenCalled();
      await act(async () => {
        await vi.advanceTimersByTimeAsync(300);
      });
      expect(f.api.saveConfig).toHaveBeenCalledWith(
        expect.objectContaining({ intervalMs: 50 }),
      );
    } finally {
      vi.useRealTimers();
    }
  });

  test("間隔を10msへ変えてすぐ開始しても保存を待つ", async () => {
    const { api } = await setup();
    let finishSave!: () => void;
    api.saveConfig.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          finishSave = () => resolve({ issues: [] });
        }),
    );
    fireEvent.change(screen.getByLabelText("間隔（ミリ秒）"), {
      target: { value: "10" },
    });
    fireEvent.click(startButton());
    await waitFor(() =>
      expect(api.saveConfig).toHaveBeenCalledWith(
        expect.objectContaining({ intervalMs: 10 }),
      ),
    );
    expect(api.toggleRun).not.toHaveBeenCalled();
    await act(async () => finishSave());
    expect(api.toggleRun).toHaveBeenCalledOnce();
  });

  test("間隔の保存に失敗したら古い値で開始せず、再度開始すると保存をやり直す", async () => {
    const { api } = await setup();
    api.saveConfig.mockRejectedValueOnce(new Error("save failed"));
    fireEvent.change(screen.getByLabelText("間隔（ミリ秒）"), {
      target: { value: "10" },
    });
    fireEvent.click(startButton());
    expect(await screen.findByText(M.internalTitle)).toBeTruthy();
    expect(api.toggleRun).not.toHaveBeenCalled();
    fireEvent.click(startButton());
    await waitFor(() => expect(api.toggleRun).toHaveBeenCalledOnce());
    expect(api.saveConfig).toHaveBeenCalledTimes(2);
    expect(api.saveConfig).toHaveBeenLastCalledWith(
      expect.objectContaining({ intervalMs: 10 }),
    );
  });

  test("座標指定を開く前に座標モードを保存する", async () => {
    const { api } = await setup();
    api.beginPick.mockImplementationOnce(async () => {
      const state = await api.getState();
      expect(state.config.action).toMatchObject({
        position: { mode: "fixed" },
      });
    });
    fireEvent.click(screen.getByRole("radio", { name: "座標を指定" }));
    fireEvent.click(screen.getByRole("button", { name: "画面で指定" }));
    await waitFor(() => expect(api.beginPick).toHaveBeenCalledOnce());
    await api.beginPick.mock.results[0].value;
  });

  test("数値でない入力は項目の下にエラーを出し、保存せず開始できない", async () => {
    const f = await setup();
    fireEvent.change(screen.getByLabelText("間隔（ミリ秒）"), {
      target: { value: "" },
    });
    expect(screen.getByText(M.interval)).toBeTruthy();
    expect((startButton() as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByText(M.blocked)).toBeTruthy();
    await new Promise((r) => setTimeout(r, 350));
    expect(f.api.saveConfig).not.toHaveBeenCalled();
  });

  test("検証の問題は項目の下に出す", async () => {
    await setup(
      baseState({
        config: {
          ...baseState().config,
          action: {
            kind: "click",
            button: "left",
            clicks: 1,
            position: { mode: "fixed", x: null, y: null },
          },
        },
        issues: [
          {
            field: "action.position",
            message: "クリック位置を指定してください。",
          },
        ],
      }),
    );
    expect(screen.getByText("未設定")).toBeTruthy();
    expect(screen.getByText("クリック位置を指定してください。")).toBeTruthy();
    expect((startButton() as HTMLButtonElement).disabled).toBe(true);
  });

  test("連打中は設定を操作できず、停止と進み具合を出す", async () => {
    const f = await setup();
    act(() => f.emitRun({ kind: "running", startedAt: 0, sent: 1284 }));
    expect(screen.getByText("連打中")).toBeTruthy();
    expect(screen.getByRole("button", { name: "停止（F6）" })).toBeTruthy();
    expect(
      screen.getByText("連打中 ・ 送信 1,284回 ・ 経過 00:12"),
    ).toBeTruthy();
    expect(
      (screen.getByLabelText("間隔（ミリ秒）") as HTMLInputElement).disabled,
    ).toBe(true);
    expect(
      (
        screen.getByRole("button", {
          name: "現在の設定を保存",
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: "停止（F6）" }));
    expect(f.api.stopRun).toHaveBeenCalled();
  });

  test("権限がなければ案内を出し開始できない", async () => {
    const f = await setup(baseState({ permission: { granted: false } }));
    expect(screen.getByText(M.permissionTitle)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "システム設定を開く" }));
    expect(f.api.openPermissionSettings).toHaveBeenCalled();
    expect((startButton() as HTMLButtonElement).disabled).toBe(true);
  });

  test("座標が画面外で開始できなかったら、クリック位置の下に出す", async () => {
    const f = await setup(
      baseState({
        config: {
          ...baseState().config,
          action: {
            kind: "click",
            button: "left",
            clicks: 1,
            position: { mode: "fixed", x: 9000, y: 10 },
          },
        },
      }),
    );
    f.api.toggleRun.mockRejectedValueOnce({
      code: "POSITION_OFFSCREEN",
      message:
        "指定した座標がどの画面にもありません。もう一度指定してください。",
    });
    fireEvent.click(startButton());
    expect(
      await screen.findByText(
        "指定した座標がどの画面にもありません。もう一度指定してください。",
      ),
    ).toBeTruthy();
    expect(screen.getByText(M.blocked)).toBeTruthy();
  });

  test("送信の失敗はバナーで知らせる", async () => {
    const f = await setup();
    act(() =>
      f.emitRun({
        kind: "idle",
        lastError: {
          code: "SEND_FAILED",
          message:
            "入力を送れなかったため停止しました。もう一度開始してください。",
        },
      }),
    );
    expect(screen.getByText(M.sendFailedTitle)).toBeTruthy();
  });

  test("ホットキーを登録できなければ項目の下に出す", async () => {
    const f = await setup();
    f.api.setHotkey.mockResolvedValueOnce({
      kind: "failed",
      reason: "alreadyRegistered",
    });
    openAppSettings();
    fireEvent.click(
      screen.getByRole("button", { name: "開始・停止のホットキー" }),
    );
    expect(screen.getByText("キーを押してください")).toBeTruthy();
    fireEvent.keyDown(
      screen.getByRole("button", { name: "開始・停止のホットキー" }),
      { code: "F7" },
    );
    expect(await screen.findByText(M.hotkeyTaken)).toBeTruthy();
    expect(f.api.setHotkey).toHaveBeenCalledWith({ key: "F7", modifiers: [] });
  });

  test("キー入力のキーを記録する", async () => {
    vi.useFakeTimers();
    try {
      const f = fakeApi();
      render(<MainScreen api={f.api} />);
      await act(async () => {
        await vi.runOnlyPendingTimersAsync();
      });
      fireEvent.click(screen.getByRole("radio", { name: "キー入力" }));
      const field = screen.getByRole("button", { name: "送るキー" });
      expect(field.textContent).toContain("未設定");
      fireEvent.click(field);
      fireEvent.keyDown(field, { code: "ShiftLeft", shiftKey: true });
      fireEvent.keyDown(field, { code: "Enter", shiftKey: true });
      expect(field.textContent).toContain("Shift + Enter");
      await act(async () => {
        await vi.advanceTimersByTimeAsync(300);
      });
      expect(f.api.saveConfig).toHaveBeenLastCalledWith(
        expect.objectContaining({
          action: { kind: "key", key: "Enter", modifiers: ["shift"] },
        }),
      );
    } finally {
      vi.useRealTimers();
    }
  });

  test("プリセット：保存・同名の上書き確認・削除", async () => {
    const f = await setup();
    fireEvent.click(screen.getByRole("button", { name: "現在の設定を保存" }));
    let dialog = screen.getByRole("dialog", { name: "プリセットを保存" });
    fireEvent.click(within(dialog).getByRole("button", { name: "保存" }));
    expect(within(dialog).getByText(M.nameEmpty)).toBeTruthy();
    fireEvent.change(within(dialog).getByLabelText("名前"), {
      target: { value: " 左クリック " },
    });
    fireEvent.click(within(dialog).getByRole("button", { name: "保存" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(screen.getByText("左クリック")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "現在の設定を保存" }));
    dialog = screen.getByRole("dialog", { name: "プリセットを保存" });
    fireEvent.change(within(dialog).getByLabelText("名前"), {
      target: { value: "左クリック" },
    });
    fireEvent.click(within(dialog).getByRole("button", { name: "保存" }));
    const confirm = screen.getByRole("dialog", {
      name: "「左クリック」を上書きしますか？",
    });
    fireEvent.click(within(confirm).getByRole("button", { name: "上書き" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(f.api.savePreset).toHaveBeenCalledTimes(2);

    fireEvent.click(screen.getByRole("button", { name: "左クリックを削除" }));
    const del = screen.getByRole("dialog", {
      name: "「左クリック」を削除しますか？",
    });
    fireEvent.click(within(del).getByRole("button", { name: "削除" }));
    expect(await screen.findByText(M.noPresets)).toBeTruthy();
  });

  test("プリセット：名前の変更と適用", async () => {
    const preset = {
      id: "a",
      name: "A",
      config: { ...baseState().config, intervalMs: 250 },
    };
    const f = await setup(baseState({ presets: [preset] }));
    fireEvent.click(screen.getByRole("button", { name: "Aの名前を変更" }));
    const input = screen.getByLabelText("プリセット名");
    fireEvent.change(input, { target: { value: "x".repeat(41) } });
    fireEvent.keyDown(input, { key: "Enter" });
    expect(await screen.findByText(M.nameTooLong)).toBeTruthy();
    fireEvent.change(input, { target: { value: "B" } });
    fireEvent.keyDown(input, { key: "Enter" });
    expect(await screen.findByText("B")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "適用" }));
    await waitFor(() =>
      expect(
        (screen.getByLabelText("間隔（ミリ秒）") as HTMLInputElement).value,
      ).toBe("250"),
    );
    expect(f.api.applyPreset).toHaveBeenCalledWith("a");
  });

  test("設定を初期化したことを一度知らせて閉じられる", async () => {
    await setup(baseState({ notice: "settingsReset" }));
    expect(screen.getByText(M.resetTitle)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "閉じる" }));
    expect(screen.queryByText(M.resetTitle)).toBeNull();
  });
  test("キーの記録中はホットキーを一時的に外し、終えたら戻す", async () => {
    const f = await setup();
    fireEvent.click(screen.getByRole("radio", { name: "キー入力" }));
    const field = screen.getByRole("button", { name: "送るキー" });
    fireEvent.click(field);
    await waitFor(() =>
      expect(f.api.suspendHotkey).toHaveBeenLastCalledWith(true),
    );
    fireEvent.keyDown(field, { code: "Escape" });
    await waitFor(() =>
      expect(f.api.suspendHotkey).toHaveBeenLastCalledWith(false),
    );

    openAppSettings();
    const hotkey = screen.getByRole("button", {
      name: "開始・停止のホットキー",
    });
    fireEvent.click(hotkey);
    await waitFor(() =>
      expect(f.api.suspendHotkey).toHaveBeenLastCalledWith(true),
    );
    fireEvent.keyDown(hotkey, { code: "F8" });
    await waitFor(() =>
      expect(f.api.suspendHotkey).toHaveBeenLastCalledWith(false),
    );
    expect(f.api.setHotkey).toHaveBeenCalledWith({ key: "F8", modifiers: [] });
    expect(f.api.suspendHotkey).toHaveBeenCalledTimes(4);
  });
});
