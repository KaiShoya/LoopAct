import { Channel, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Language,
  LanguageState,
  ActionConfig,
  AppState,
  Hotkey,
  HotkeyStatus,
  Issue,
  PickResult,
  Preset,
  RunState,
  UpdateAvailable,
  UpdateCheck,
  UpdateProgress,
} from "./types";

/** 画面から使う操作。テストでは差し替える。 */
export interface Api {
  getState(): Promise<AppState>;
  setLanguage(language: Language): Promise<LanguageState>;
  saveConfig(config: ActionConfig): Promise<{ issues: Issue[] }>;
  setHotkey(hotkey: Hotkey): Promise<HotkeyStatus>;
  /** キーの記録中にホットキーを一時的に外す・登録し直す。 */
  suspendHotkey(suspended: boolean): Promise<HotkeyStatus>;
  toggleRun(): Promise<RunState>;
  stopRun(): Promise<RunState>;
  beginPick(): Promise<void>;
  pickPoint(x: number, y: number): Promise<void>;
  cancelPick(): Promise<void>;
  savePreset(name: string): Promise<Preset[]>;
  applyPreset(id: string): Promise<ActionConfig>;
  renamePreset(id: string, name: string): Promise<Preset[]>;
  deletePreset(id: string): Promise<Preset[]>;
  checkPermission(): Promise<{ granted: boolean }>;
  openPermissionSettings(): Promise<void>;
  onRunState(f: (s: RunState) => void): Promise<UnlistenFn>;
  onHotkeyStatus(f: (s: HotkeyStatus) => void): Promise<UnlistenFn>;
  onPickResult(f: (r: PickResult) => void): Promise<UnlistenFn>;
  onConfig(f: (c: ActionConfig) => void): Promise<UnlistenFn>;
  checkUpdate(): Promise<UpdateCheck>;
  /** 適用が終わるとアプリが再起動するため、成功時は戻らないことがある。 */
  installUpdate(onProgress: (p: UpdateProgress) => void): Promise<void>;
  onUpdateAvailable(f: (u: UpdateAvailable) => void): Promise<UnlistenFn>;
  onUpdateCheckRequested(f: () => void): Promise<UnlistenFn>;
}

const on =
  <T>(event: string) =>
  (f: (v: T) => void) =>
    listen<T>(event, (e) => f(e.payload));

export const tauriApi: Api = {
  getState: () => invoke("get_state"),
  setLanguage: (language) => invoke("set_language", { language }),
  saveConfig: (config) => invoke("save_config", { config }),
  setHotkey: (hotkey) => invoke("set_hotkey", { hotkey }),
  suspendHotkey: (suspended) => invoke("suspend_hotkey", { suspended }),
  toggleRun: () => invoke("toggle_run"),
  stopRun: () => invoke("stop_run"),
  beginPick: () => invoke("begin_pick"),
  pickPoint: (x, y) => invoke("pick_point", { x, y }),
  cancelPick: () => invoke("cancel_pick"),
  savePreset: (name) => invoke("save_preset", { name }),
  applyPreset: (id) => invoke("apply_preset", { id }),
  renamePreset: (id, name) => invoke("rename_preset", { id, name }),
  deletePreset: (id) => invoke("delete_preset", { id }),
  checkPermission: () => invoke("check_permission"),
  openPermissionSettings: () => invoke("open_permission_settings"),
  onRunState: on<RunState>("run-state"),
  onHotkeyStatus: on<HotkeyStatus>("hotkey-status"),
  onPickResult: on<PickResult>("pick-result"),
  onConfig: on<ActionConfig>("config"),
  checkUpdate: () => invoke("check_update"),
  installUpdate: (onProgress) => {
    const channel = new Channel<UpdateProgress>();
    channel.onmessage = onProgress;
    return invoke("install_update", { onProgress: channel });
  },
  onUpdateAvailable: on<UpdateAvailable>("update-available"),
  onUpdateCheckRequested: (f) => listen("update-check-requested", () => f()),
};
