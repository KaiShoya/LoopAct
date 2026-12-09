import { vi } from "vitest";
import type { Api } from "../api/client";
import type {
  Language,
  LanguageState,
  ActionConfig,
  AppState,
  Hotkey,
  HotkeyStatus,
  PickResult,
  RunState,
  UpdateAvailable,
  UpdateCheck,
  UpdateProgress,
} from "../api/types";

export function baseState(over: Partial<AppState> = {}): AppState {
  return {
    language: "system",
    locale: "ja",
    config: {
      action: {
        kind: "click",
        button: "left",
        clicks: 1,
        position: { mode: "cursor" },
      },
      intervalMs: 100,
      stop: { kind: "manual" },
    },
    issues: [],
    hotkey: { key: "F6", modifiers: [] },
    hotkeyStatus: { kind: "registered" },
    presets: [],
    run: { kind: "idle" },
    permission: { granted: true },
    notice: null,
    version: "0.1.0",
    ...over,
  };
}

type Listeners = {
  run: ((s: RunState) => void)[];
  hotkey: ((s: HotkeyStatus) => void)[];
  pick: ((r: PickResult) => void)[];
  config: ((c: ActionConfig) => void)[];
  updateAvailable: ((u: UpdateAvailable) => void)[];
  updateCheckRequested: (() => void)[];
};

/** 状態を持つ偽のAPI。呼び出しは vi.fn で記録する。 */
export function fakeApi(initial: AppState = baseState()) {
  const state: AppState = structuredClone(initial);
  const ls: Listeners = {
    run: [],
    hotkey: [],
    pick: [],
    config: [],
    updateAvailable: [],
    updateCheckRequested: [],
  };
  const sub =
    <K extends keyof Listeners>(k: K) =>
    (f: Listeners[K][number]) => {
      (ls[k] as unknown[]).push(f);
      return Promise.resolve(() => {});
    };
  const copy = <T>(v: T): T => structuredClone(v);
  const api = {
    getState: vi.fn(async () => copy(state)),
    setLanguage: vi.fn(async (language: Language): Promise<LanguageState> => {
      state.language = language;
      state.locale = language === "en" ? "en" : "ja";
      return { language, locale: state.locale };
    }),
    saveConfig: vi.fn(async (config: ActionConfig) => {
      state.config = copy(config);
      return { issues: copy(state.issues) };
    }),
    setHotkey: vi.fn(async (hotkey: Hotkey): Promise<HotkeyStatus> => {
      state.hotkey = copy(hotkey);
      return { kind: "registered" };
    }),
    suspendHotkey: vi.fn(
      async (_suspended: boolean): Promise<HotkeyStatus> => ({
        kind: "registered",
      }),
    ),
    toggleRun: vi.fn(async (): Promise<RunState> => {
      state.run = { kind: "running", startedAt: 0, sent: 0 };
      return copy(state.run);
    }),
    stopRun: vi.fn(async (): Promise<RunState> => {
      state.run = { kind: "idle" };
      return copy(state.run);
    }),
    beginPick: vi.fn(async () => {}),
    pickPoint: vi.fn(async (_x: number, _y: number) => {}),
    cancelPick: vi.fn(async () => {}),
    savePreset: vi.fn(async (name: string) => {
      const n = name.trim();
      const existing = state.presets.find((p) => p.name === n);
      if (existing) existing.config = copy(state.config);
      else
        state.presets.push({
          id: `id-${state.presets.length}`,
          name: n,
          config: copy(state.config),
        });
      return copy(state.presets);
    }),
    applyPreset: vi.fn(async (id: string) => {
      state.config = copy(state.presets.find((p) => p.id === id)!.config);
      return copy(state.config);
    }),
    renamePreset: vi.fn(async (id: string, name: string) => {
      state.presets.find((p) => p.id === id)!.name = name.trim();
      return copy(state.presets);
    }),
    deletePreset: vi.fn(async (id: string) => {
      state.presets = state.presets.filter((p) => p.id !== id);
      return copy(state.presets);
    }),
    checkPermission: vi.fn(async () => copy(state.permission)),
    openPermissionSettings: vi.fn(async () => {}),
    onRunState: sub("run"),
    onHotkeyStatus: sub("hotkey"),
    onPickResult: sub("pick"),
    onConfig: sub("config"),
    checkUpdate: vi.fn(async (): Promise<UpdateCheck> => ({
      available: false,
    })),
    installUpdate: vi.fn(
      async (_onProgress: (p: UpdateProgress) => void) => {},
    ),
    onUpdateAvailable: sub("updateAvailable"),
    onUpdateCheckRequested: sub("updateCheckRequested"),
  } satisfies Api;
  return {
    api,
    emitRun: (s: RunState) => ls.run.forEach((f) => f(s)),
    emitHotkey: (s: HotkeyStatus) => ls.hotkey.forEach((f) => f(s)),
    emitUpdateAvailable: (u: UpdateAvailable) =>
      ls.updateAvailable.forEach((f) => f(u)),
    emitUpdateCheckRequested: () => ls.updateCheckRequested.forEach((f) => f()),
  };
}
