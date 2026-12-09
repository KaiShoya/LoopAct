import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { openAppSettings } from "../test/appMenu";
import { MainScreen } from "./MainScreen";
import { fakeApi, baseState } from "../test/fakeApi";

describe("表示言語", () => {
  it("英語の状態を復元し、表示中の検証エラーとプリセット名を保って日本語へ切り替える", async () => {
    const { api } = fakeApi(
      baseState({
        language: "en",
        locale: "en",
        issues: [
          {
            field: "intervalMs",
            message: "間隔は10〜86,400,000ミリ秒で指定してください。",
          },
        ],
        presets: [{ id: "1", name: "自分の設定", config: baseState().config }],
      }),
    );
    render(<MainScreen api={api} />);
    expect(await screen.findByText("Action")).toBeTruthy();
    expect(
      screen.getByText("Enter an interval from 10 to 86,400,000 milliseconds."),
    ).toBeTruthy();
    expect(screen.getByText("自分の設定")).toBeTruthy();
    openAppSettings("en");
    fireEvent.click(screen.getByRole("radio", { name: "日本語" }));
    await waitFor(() => expect(api.setLanguage).toHaveBeenCalledWith("ja"));
    expect(await screen.findByText("動作")).toBeTruthy();
    expect(
      screen.getByText("間隔は10〜86,400,000ミリ秒で指定してください。"),
    ).toBeTruthy();
    expect(api.saveConfig).not.toHaveBeenCalled();
  });

  it("連打中も言語変更でき、停止操作を維持する", async () => {
    const { api } = fakeApi(
      baseState({ run: { kind: "running", startedAt: 0, sent: 12 } }),
    );
    render(<MainScreen api={api} now={() => 1000} />);
    await screen.findByRole("button", { name: "アプリメニュー" });
    openAppSettings();
    fireEvent.click(screen.getByRole("radio", { name: "English" }));
    const stop = within(
      await screen.findByRole("dialog", { name: "App settings" }),
    ).getByRole("button", { name: "Stop (F6)" });
    fireEvent.click(stop);
    expect(api.stopRun).toHaveBeenCalledOnce();
  });

  it("英語のダイアログと記録案内を表示する", async () => {
    const { api } = fakeApi(baseState({ language: "en", locale: "en" }));
    render(<MainScreen api={api} />);
    fireEvent.click(await screen.findByRole("radio", { name: "Key press" }));
    fireEvent.click(screen.getByRole("button", { name: "Key to send" }));
    expect(screen.getByText("Press a key")).toBeTruthy();
    expect(screen.getByText("Esc to cancel")).toBeTruthy();
    fireEvent.keyDown(screen.getByRole("button", { name: "Key to send" }), {
      key: "Escape",
      code: "Escape",
    });
    fireEvent.click(
      screen.getByRole("button", { name: "Save current settings" }),
    );
    expect(screen.getByRole("dialog", { name: "Save preset" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByText("Enter a name.")).toBeTruthy();
  });

  it("保存失敗では以前の言語を維持する", async () => {
    const { api } = fakeApi();
    api.setLanguage.mockRejectedValueOnce({
      code: "INTERNAL",
      message: "設定を保存できませんでした。",
    });
    render(<MainScreen api={api} />);
    await screen.findByRole("button", { name: "アプリメニュー" });
    openAppSettings();
    fireEvent.click(screen.getByRole("radio", { name: "English" }));
    expect(
      await screen.findByText("表示言語を保存できませんでした。"),
    ).toBeTruthy();
    expect(screen.getByText("動作")).toBeTruthy();
  });
});
