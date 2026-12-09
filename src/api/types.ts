// Rust側の型（docs/03_spec/commands.md）と対応する。
export type MouseButton = "left" | "right" | "middle";
export type Modifier = "ctrl" | "shift" | "alt" | "meta";
export type Position =
  { mode: "cursor" } | { mode: "fixed"; x: number | null; y: number | null };
export type Action =
  | { kind: "click"; button: MouseButton; clicks: 1 | 2; position: Position }
  | { kind: "key"; key: string | null; modifiers: Modifier[] };
export type StopCondition =
  | { kind: "manual" }
  | { kind: "count"; count: number }
  | { kind: "duration"; seconds: number };
export type ActionConfig = {
  action: Action;
  intervalMs: number;
  stop: StopCondition;
};
export type Hotkey = { key: string; modifiers: Modifier[] };
export type Issue = { field: string; message: string };
export type ErrorCode =
  | "INVALID_CONFIG"
  | "PERMISSION_REQUIRED"
  | "POSITION_OFFSCREEN"
  | "PICKING"
  | "SEND_FAILED"
  | "PRESET_NOT_FOUND"
  | "PRESET_NAME_INVALID"
  | "HOTKEY_INVALID"
  | "UPDATE_FAILED"
  | "INTERNAL";
export type AppError = { code: ErrorCode; message: string };
export type HotkeyStatus =
  | { kind: "registered" }
  | { kind: "failed"; reason: "alreadyRegistered" | "other" };
export type Preset = { id: string; name: string; config: ActionConfig };
export type RunState =
  | { kind: "idle"; lastError?: AppError }
  | { kind: "running"; startedAt: number; sent: number }
  | { kind: "picking" };
export type StartupNotice = "settingsReset" | "newerSettings";
export type Language = "system" | "ja" | "en";
export type Locale = "ja" | "en";
export type LanguageState = { language: Language; locale: Locale };
export type AppState = LanguageState & {
  config: ActionConfig;
  issues: Issue[];
  hotkey: Hotkey;
  hotkeyStatus: HotkeyStatus;
  presets: Preset[];
  run: RunState;
  permission: { granted: boolean };
  notice: StartupNotice | null;
  version: string;
};
export type PickResult = { x: number; y: number } | { cancelled: true };

export function isAppError(e: unknown): e is AppError {
  return typeof e === "object" && e !== null && "code" in e && "message" in e;
}
export type UpdateCheck =
  { available: false } | { available: true; version: string; notes: string };
export type UpdateAvailable = { version: string; notes: string };
export type UpdateProgress = { downloaded: number; total: number | null };
