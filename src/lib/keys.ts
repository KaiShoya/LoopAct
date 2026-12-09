import type { Hotkey, Modifier } from "../api/types";

export const isMac =
  typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

const NAMED: Record<string, string> = {
  Enter: "Enter",
  Tab: "Tab",
  Space: "Space",
  Backspace: "Backspace",
  Escape: "Esc",
  Delete: "Delete",
  Insert: "Insert",
  Home: "Home",
  End: "End",
  PageUp: "PageUp",
  PageDown: "PageDown",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
  Minus: "-",
  Equal: "=",
  BracketLeft: "[",
  BracketRight: "]",
  Backslash: "\\",
  Semicolon: ";",
  Quote: "'",
  Backquote: "`",
  Comma: ",",
  Period: ".",
  Slash: "/",
  NumpadAdd: "テンキー+",
  NumpadSubtract: "テンキー-",
  NumpadMultiply: "テンキー*",
  NumpadDivide: "テンキー/",
  NumpadDecimal: "テンキー.",
  NumpadEnter: "テンキーEnter",
};

/** 送信・ホットキーに使えるキー（docs/03_spec/platform.md#キーコード）。 */
export function isSupported(code: string): boolean {
  return (
    code in NAMED ||
    /^Key[A-Z]$/.test(code) ||
    /^Digit[0-9]$/.test(code) ||
    /^Numpad[0-9]$/.test(code) ||
    /^F([1-9]|1[0-9]|20)$/.test(code)
  );
}

export function keyLabel(code: string): string {
  if (code in NAMED) return NAMED[code];
  const m = code.match(/^(?:Key|Digit)(.)$/);
  if (m) return m[1];
  const n = code.match(/^Numpad([0-9])$/);
  if (n) return `テンキー${n[1]}`;
  return code;
}

const ORDER: Modifier[] = ["ctrl", "alt", "shift", "meta"];

export function modifierLabel(m: Modifier): string {
  switch (m) {
    case "ctrl":
      return "Ctrl";
    case "shift":
      return "Shift";
    case "alt":
      return isMac ? "Option" : "Alt";
    case "meta":
      return isMac ? "Command" : "Win";
  }
}

export function comboLabel(key: string, modifiers: Modifier[]): string {
  const mods = ORDER.filter((m) => modifiers.includes(m)).map(modifierLabel);
  return [...mods, keyLabel(key)].join(" + ");
}

export function hotkeyLabel(h: Hotkey): string {
  return comboLabel(h.key, h.modifiers);
}

const MODIFIER_CODES = /^(Shift|Control|Alt|Meta|OS)(Left|Right)?$/;

export type Captured =
  | { kind: "combo"; key: string; modifiers: Modifier[] }
  | { kind: "cancel" }
  | { kind: "ignore" };

/** キー記録中の keydown を、記録するキー・取り消し・無視に分ける。 */
export function capture(
  e: Pick<
    KeyboardEvent,
    "code" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey"
  >,
): Captured {
  if (MODIFIER_CODES.test(e.code)) return { kind: "ignore" };
  const modifiers: Modifier[] = [];
  if (e.ctrlKey) modifiers.push("ctrl");
  if (e.altKey) modifiers.push("alt");
  if (e.shiftKey) modifiers.push("shift");
  if (e.metaKey) modifiers.push("meta");
  if (e.code === "Escape" && modifiers.length === 0) return { kind: "cancel" };
  return { kind: "combo", key: e.code, modifiers };
}
