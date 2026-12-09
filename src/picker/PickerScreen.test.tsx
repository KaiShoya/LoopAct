import { act, fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { fakeApi } from "../test/fakeApi";
import { PICK_TIMEOUT_MS, PickerScreen } from "./PickerScreen";

test("左クリックで位置を送り、右クリックとEscで取り消す", async () => {
  const f = fakeApi();
  render(<PickerScreen api={f.api} primary />);
  const area = await screen.findByRole("application", { name: "座標指定" });
  fireEvent.mouseDown(area, { button: 0, clientX: 812, clientY: 446 });
  expect(f.api.pickPoint).toHaveBeenCalledWith(812, 446);
  fireEvent.mouseDown(area, { button: 2 });
  fireEvent.keyDown(window, { key: "Escape" });
  expect(f.api.cancelPick).toHaveBeenCalledTimes(2);
});

test("30秒操作がなければ1枚目だけが取り消す", () => {
  vi.useFakeTimers();
  try {
    const f = fakeApi();
    render(
      <>
        <PickerScreen api={f.api} primary />
        <PickerScreen api={f.api} primary={false} />
      </>,
    );
    act(() => vi.advanceTimersByTime(PICK_TIMEOUT_MS));
    expect(f.api.cancelPick).toHaveBeenCalledTimes(1);
  } finally {
    vi.useRealTimers();
  }
});

test("英語の案内で座標指定できる", async () => {
  const f = fakeApi({
    ...(await import("../test/fakeApi")).baseState(),
    language: "en",
    locale: "en",
  });
  render(<PickerScreen api={f.api} primary={false} />);
  const area = await screen.findByRole("application", {
    name: "Pick a position",
  });
  expect(
    screen.getByText("Click to select a position. Press Esc to cancel."),
  ).toBeTruthy();
  fireEvent.mouseDown(area, { button: 0, clientX: 12, clientY: 34 });
  expect(f.api.pickPoint).toHaveBeenCalledWith(12, 34);
});
