import { describe, expect, test } from "vitest";
import { capture, comboLabel, isSupported, keyLabel } from "./keys";

const ev = (
  code: string,
  mods: Partial<
    Record<"ctrlKey" | "shiftKey" | "altKey" | "metaKey", boolean>
  > = {},
) => ({
  code,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  metaKey: false,
  ...mods,
});

describe("キー", () => {
  test("対応表と同じキーを受け付ける", () => {
    for (const c of [
      "KeyA",
      "Digit0",
      "F1",
      "F20",
      "Enter",
      "ArrowUp",
      "Numpad9",
      "NumpadEnter",
    ])
      expect(isSupported(c)).toBe(true);
    for (const c of ["ShiftLeft", "F21", "Lang1", "IntlYen", "KeyAB"])
      expect(isSupported(c)).toBe(false);
  });

  test("表示名", () => {
    expect(keyLabel("KeyA")).toBe("A");
    expect(keyLabel("Digit5")).toBe("5");
    expect(keyLabel("Numpad5")).toBe("テンキー5");
    expect(comboLabel("Enter", ["shift"])).toBe("Shift + Enter");
    expect(comboLabel("KeyS", ["shift", "ctrl"])).toBe("Ctrl + Shift + S");
  });

  test("記録中のキー入力", () => {
    expect(capture(ev("ShiftLeft", { shiftKey: true }))).toEqual({
      kind: "ignore",
    });
    expect(capture(ev("Escape"))).toEqual({ kind: "cancel" });
    expect(capture(ev("Escape", { ctrlKey: true }))).toEqual({
      kind: "combo",
      key: "Escape",
      modifiers: ["ctrl"],
    });
    expect(capture(ev("Enter", { shiftKey: true, metaKey: true }))).toEqual({
      kind: "combo",
      key: "Enter",
      modifiers: ["shift", "meta"],
    });
  });
});
