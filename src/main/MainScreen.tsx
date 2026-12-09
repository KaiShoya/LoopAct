import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactElement,
} from "react";
import type { Api } from "../api/client";
import {
  isAppError,
  type ActionConfig,
  type AppError,
  type AppState,
  type Issue,
  type Modifier,
  type Preset,
  type RunState,
  type StopCondition,
} from "../api/types";
import {
  Banner,
  Button,
  Dialog,
  FieldMessage,
  KeyCapture,
  NumberField,
  Segmented,
  StatusBadge,
  TextField,
} from "../components/ui";
import { hotkeyLabel } from "../lib/keys";
import { M } from "./messages";

const SAVE_DELAY_MS = 300;
const NAME_MAX = 40;

type Numbers = { interval: string; count: string; seconds: string };
type LocalErrors = Partial<
  Record<"intervalMs" | "stop.count" | "stop.seconds", string>
>;
type DialogState =
  | { kind: "save"; name: string; error: string | null }
  | { kind: "overwrite"; name: string }
  | { kind: "delete"; preset: Preset }
  | null;
type UpdateState =
  | { kind: "none" }
  | { kind: "checking" }
  | { kind: "available"; version: string; notes: string }
  | { kind: "downloading"; percent: number | null }
  | { kind: "failed"; retry: { version: string; notes: string } | null }
  | { kind: "latest" };

function numbersOf(c: ActionConfig, prev?: Numbers): Numbers {
  return {
    interval: String(c.intervalMs),
    count:
      c.stop.kind === "count" ? String(c.stop.count) : (prev?.count ?? "100"),
    seconds:
      c.stop.kind === "duration"
        ? String(c.stop.seconds)
        : (prev?.seconds ?? "60"),
  };
}

function parseInteger(text: string): number | null {
  const t = text.replace(/,/g, "").trim();
  return /^\d+$/.test(t) ? Number(t) : null;
}

function nameError(name: string): string | null {
  const n = name.trim();
  if (n.length === 0) return M.nameEmpty;
  if ([...n].length > NAME_MAX) return M.nameTooLong;
  return null;
}

function formatElapsed(ms: number): string {
  const s = Math.max(0, Math.floor(ms / 1000));
  const two = (n: number) => String(n).padStart(2, "0");
  const h = Math.floor(s / 3600);
  return h > 0
    ? `${h}:${two(Math.floor((s % 3600) / 60))}:${two(s % 60)}`
    : `${two(Math.floor(s / 60))}:${two(s % 60)}`;
}

export function MainScreen({
  api,
  now = () => Date.now(),
}: {
  api: Api;
  now?: () => number;
}) {
  const [app, setApp] = useState<AppState | null>(null);
  const [numbers, setNumbers] = useState<Numbers>({
    interval: "",
    count: "",
    seconds: "",
  });
  const [localErrors, setLocalErrors] = useState<LocalErrors>({});
  const [startError, setStartError] = useState<AppError | null>(null);
  const [bannerError, setBannerError] = useState<AppError | null>(null);
  const [hotkeyError, setHotkeyError] = useState<string | null>(null);
  const [recording, setRecording] = useState<"action" | "hotkey" | null>(null);
  const [dialog, setDialog] = useState<DialogState>(null);
  const [editing, setEditing] = useState<{
    id: string;
    name: string;
    error: string | null;
  } | null>(null);
  const [noticeClosed, setNoticeClosed] = useState(false);
  const [tick, setTick] = useState(0);
  const [update, setUpdate] = useState<UpdateState>({ kind: "none" });
  const saveTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const fail = useCallback((e: unknown) => {
    setBannerError(
      isAppError(e) ? e : { code: "INTERNAL", message: String(e) },
    );
  }, []);

  const reload = useCallback(async () => {
    const s = await api.getState();
    setApp(s);
    setNumbers((prev) => numbersOf(s.config, prev));
    setLocalErrors({});
    if (s.hotkeyStatus.kind === "failed") setHotkeyError(M.hotkeyTaken);
  }, [api]);

  /** 手動の確認。失敗も画面に出す。 */
  const checkUpdate = useCallback(async () => {
    setUpdate({ kind: "checking" });
    try {
      const r = await api.checkUpdate();
      setUpdate(
        r.available
          ? { kind: "available", version: r.version, notes: r.notes }
          : { kind: "latest" },
      );
    } catch {
      setUpdate({ kind: "failed", retry: null });
    }
  }, [api]);

  const installUpdate = useCallback(
    async (target: { version: string; notes: string }) => {
      setUpdate({ kind: "downloading", percent: 0 });
      try {
        await api.installUpdate(({ downloaded, total }) =>
          setUpdate({
            kind: "downloading",
            percent: total
              ? Math.min(100, Math.floor((downloaded / total) * 100))
              : null,
          }),
        );
      } catch {
        setUpdate({ kind: "failed", retry: target });
      }
    },
    [api],
  );

  useEffect(() => {
    reload().catch(fail);
    const subs = [
      api.onRunState((run) => {
        setApp((a) => (a ? { ...a, run } : a));
        if (run.kind === "idle" && run.lastError) {
          if (
            run.lastError.code === "SEND_FAILED" ||
            run.lastError.code === "INTERNAL"
          )
            setBannerError(run.lastError);
          else setStartError(run.lastError);
        }
      }),
      api.onHotkeyStatus((st) => {
        setApp((a) => (a ? { ...a, hotkeyStatus: st } : a));
        setHotkeyError(st.kind === "failed" ? M.hotkeyTaken : null);
      }),
      api.onConfig(() => {
        setStartError(null);
        reload().catch(fail);
      }),
      api.onUpdateAvailable(({ version, notes }) =>
        setUpdate((u) =>
          u.kind === "downloading" ? u : { kind: "available", version, notes },
        ),
      ),
      api.onUpdateCheckRequested(() => void checkUpdate()),
    ];
    const onFocus = () =>
      api
        .checkPermission()
        .then((permission) => setApp((a) => (a ? { ...a, permission } : a)))
        .catch(() => {});
    window.addEventListener("focus", onFocus);
    return () => {
      window.removeEventListener("focus", onFocus);
      subs.forEach((p) => p.then((un) => un()).catch(() => {}));
      if (saveTimer.current) clearTimeout(saveTimer.current);
    };
  }, [api, reload, fail, checkUpdate]);

  // キーの記録中は、押したキーでホットキーが動かないよう登録を外す。
  const isRecording = recording !== null;
  useEffect(() => {
    if (!isRecording) return;
    api.suspendHotkey(true).catch(() => {});
    return () => {
      api.suspendHotkey(false).catch(() => {});
    };
  }, [api, isRecording]);

  const running = app?.run.kind === "running";
  useEffect(() => {
    if (!running) return;
    const id = setInterval(() => setTick((t) => t + 1), 1000);
    return () => clearInterval(id);
  }, [running]);

  /** 設定を画面に反映し、少し待ってから保存して検証結果を受け取る。 */
  const updateConfig = useCallback(
    (config: ActionConfig) => {
      setApp((a) => (a ? { ...a, config } : a));
      setStartError(null);
      if (saveTimer.current) clearTimeout(saveTimer.current);
      saveTimer.current = setTimeout(() => {
        api
          .saveConfig(config)
          .then(({ issues }) => setApp((a) => (a ? { ...a, issues } : a)))
          .catch(fail);
      }, SAVE_DELAY_MS);
    },
    [api, fail],
  );

  const issueOf = useMemo(() => {
    const m = new Map<string, string>();
    app?.issues.forEach((i: Issue) => m.set(i.field, i.message));
    Object.entries(localErrors).forEach(([k, v]) => v && m.set(k, v));
    return (field: string) => m.get(field);
  }, [app?.issues, localErrors]);

  if (!app) return <div className="win" aria-busy="true" />;

  const { config, hotkey, presets, permission } = app;
  const locked = running;
  const hk = hotkeyLabel(hotkey);

  const setNumber = (field: keyof Numbers, text: string) => {
    setNumbers((n) => ({ ...n, [field]: text }));
    const v = parseInteger(text);
    const key =
      field === "interval"
        ? "intervalMs"
        : field === "count"
          ? "stop.count"
          : "stop.seconds";
    const message =
      field === "interval"
        ? M.interval
        : field === "count"
          ? M.count
          : M.seconds;
    if (v === null) {
      setLocalErrors((e) => ({ ...e, [key]: message }));
      return;
    }
    setLocalErrors((e) => ({ ...e, [key]: undefined }));
    if (field === "interval") updateConfig({ ...config, intervalMs: v });
    if (field === "count")
      updateConfig({ ...config, stop: { kind: "count", count: v } });
    if (field === "seconds")
      updateConfig({ ...config, stop: { kind: "duration", seconds: v } });
  };

  const setStopKind = (kind: StopCondition["kind"]) => {
    const stop: StopCondition =
      kind === "manual"
        ? { kind }
        : kind === "count"
          ? { kind, count: parseInteger(numbers.count) ?? 100 }
          : { kind, seconds: parseInteger(numbers.seconds) ?? 60 };
    setLocalErrors((e) => ({
      ...e,
      "stop.count": undefined,
      "stop.seconds": undefined,
    }));
    setNumbers((n) => numbersOf({ ...config, stop }, n));
    updateConfig({ ...config, stop });
  };

  const action = config.action;
  const shortInterval =
    action.kind === "click" &&
    action.clicks === 1 &&
    config.intervalMs < 500 &&
    !issueOf("intervalMs");

  const start = async () => {
    setBannerError(null);
    try {
      const run = await api.toggleRun();
      setStartError(null);
      setApp((a) => (a ? { ...a, run } : a));
    } catch (e) {
      if (isAppError(e) && e.code !== "INTERNAL") setStartError(e);
      else fail(e);
    }
  };

  const captureHotkey = async (key: string, modifiers: Modifier[]) => {
    setRecording(null);
    try {
      const st = await api.setHotkey({ key, modifiers });
      if (st.kind === "registered") {
        setHotkeyError(null);
        await reload();
      } else setHotkeyError(M.hotkeyTaken);
    } catch (e) {
      if (isAppError(e) && e.code === "HOTKEY_INVALID")
        setHotkeyError(e.message);
      else fail(e);
    }
  };

  const savePreset = async (name: string) => {
    try {
      const list = await api.savePreset(name);
      setApp((a) => (a ? { ...a, presets: list } : a));
      setDialog(null);
    } catch (e) {
      if (isAppError(e) && e.code === "PRESET_NAME_INVALID")
        setDialog({ kind: "save", name, error: e.message });
      else {
        setDialog(null);
        fail(e);
      }
    }
  };

  const submitSave = (name: string) => {
    const err = nameError(name);
    if (err) return setDialog({ kind: "save", name, error: err });
    if (presets.some((p) => p.name === name.trim()))
      return setDialog({ kind: "overwrite", name: name.trim() });
    void savePreset(name);
  };

  const submitRename = async () => {
    if (!editing) return;
    const err = nameError(editing.name);
    if (err) return setEditing({ ...editing, error: err });
    try {
      const list = await api.renamePreset(editing.id, editing.name);
      setApp((a) => (a ? { ...a, presets: list } : a));
      setEditing(null);
    } catch (e) {
      if (isAppError(e) && e.code === "PRESET_NAME_INVALID")
        setEditing({ ...editing, error: e.message });
      else fail(e);
    }
  };

  // ② バナー：エラー・警告・案内の順
  const banners: ReactElement[] = [];
  const updating = update.kind === "checking" || update.kind === "downloading";
  if (bannerError?.code === "SEND_FAILED")
    banners.push(
      <Banner
        key="send"
        tone="error"
        title={M.sendFailedTitle}
        body={bannerError.message}
      />,
    );
  else if (bannerError)
    banners.push(
      <Banner
        key="internal"
        tone="error"
        title={M.internalTitle}
        body={M.internalBody}
        action={{ label: "閉じる", onClick: () => setBannerError(null) }}
      />,
    );
  if (update.kind === "failed") {
    const retry = update.retry;
    banners.push(
      <Banner
        key="update-failed"
        tone="error"
        title={M.updateFailedTitle}
        body={M.updateFailedBody}
        action={{
          label: "再試行",
          disabled: running,
          onClick: () => void (retry ? installUpdate(retry) : checkUpdate()),
        }}
      />,
    );
  }
  if (!permission.granted || startError?.code === "PERMISSION_REQUIRED")
    banners.push(
      <Banner
        key="perm"
        tone="warning"
        title={M.permissionTitle}
        body={M.permissionBody}
        action={{
          label: "システム設定を開く",
          onClick: () => api.openPermissionSettings().catch(fail),
        }}
      />,
    );
  if (app.notice === "newerSettings")
    banners.push(
      <Banner
        key="newer"
        tone="warning"
        title={M.newerTitle}
        body={M.newerBody}
        action={{
          label: "アップデートを確認",
          disabled: updating,
          onClick: () => void checkUpdate(),
        }}
      />,
    );
  if (app.notice === "settingsReset" && !noticeClosed)
    banners.push(
      <Banner
        key="reset"
        tone="info"
        title={M.resetTitle}
        body={M.resetBody}
        action={{ label: "閉じる", onClick: () => setNoticeClosed(true) }}
      />,
    );
  if (update.kind === "available") {
    const target = { version: update.version, notes: update.notes };
    banners.push(
      <Banner
        key="update"
        tone="info"
        title={M.updateAvailableTitle(update.version)}
        body={update.notes.split(/\r?\n/)[0]}
        action={{
          label: "更新して再起動",
          disabled: running,
          onClick: () => void installUpdate(target),
        }}
      />,
    );
  }
  if (update.kind === "downloading")
    banners.push(
      <Banner
        key="downloading"
        tone="info"
        title={M.downloadingTitle}
        body={M.downloadingBody(update.percent)}
        progress={update.percent}
      />,
    );
  if (update.kind === "latest")
    banners.push(
      <Banner
        key="latest"
        tone="info"
        title={M.latestTitle}
        body={M.latestBody(app.version)}
        action={{ label: "閉じる", onClick: () => setUpdate({ kind: "none" }) }}
      />,
    );

  const positionError =
    issueOf("action.position") ??
    (startError?.code === "POSITION_OFFSCREEN"
      ? startError.message
      : undefined);
  const blocked =
    app.issues.length > 0 ||
    Object.values(localErrors).some(Boolean) ||
    !permission.granted ||
    startError?.code === "POSITION_OFFSCREEN" ||
    startError?.code === "PERMISSION_REQUIRED";

  void tick;
  const run: RunState = app.run;

  return (
    <div className="win">
      <header className="head">
        <h1 className="app">LoopAct</h1>
        <StatusBadge running={running} />
      </header>
      <div className="scroll">
        <main className="body">
          {banners}

          <fieldset className="card">
            <legend className="ttl">動作</legend>
            <Segmented
              label="動作"
              value={action.kind}
              disabled={locked}
              items={[
                { value: "click", label: "クリック" },
                { value: "key", label: "キー入力" },
              ]}
              onChange={(kind) =>
                updateConfig({
                  ...config,
                  action:
                    kind === "click"
                      ? {
                          kind: "click",
                          button: "left",
                          clicks: 1,
                          position: { mode: "cursor" },
                        }
                      : { kind: "key", key: null, modifiers: [] },
                })
              }
            />
            {action.kind === "click" ? (
              <>
                <div className="line">
                  <span className="lb">ボタン</span>
                  <Segmented
                    label="ボタン"
                    value={action.button}
                    disabled={locked}
                    items={[
                      { value: "left", label: "左" },
                      { value: "right", label: "右" },
                      { value: "middle", label: "中" },
                    ]}
                    onChange={(button) =>
                      updateConfig({ ...config, action: { ...action, button } })
                    }
                  />
                </div>
                <div className="line">
                  <span className="lb">回数</span>
                  <Segmented
                    label="回数"
                    value={action.clicks}
                    disabled={locked}
                    items={[
                      { value: 1, label: "シングル" },
                      { value: 2, label: "ダブル" },
                    ]}
                    onChange={(clicks) =>
                      updateConfig({ ...config, action: { ...action, clicks } })
                    }
                  />
                </div>
              </>
            ) : (
              <>
                <div className="line">
                  <span className="lb">キー</span>
                  <KeyCapture
                    label="送るキー"
                    value={
                      action.key
                        ? { key: action.key, modifiers: action.modifiers }
                        : null
                    }
                    recording={recording === "action"}
                    error={Boolean(issueOf("action.key"))}
                    disabled={locked}
                    onStart={() => setRecording("action")}
                    onCancel={() => setRecording(null)}
                    onCapture={(key, modifiers) => {
                      setRecording(null);
                      updateConfig({
                        ...config,
                        action: { kind: "key", key, modifiers },
                      });
                    }}
                  />
                </div>
                {issueOf("action.key") && (
                  <FieldMessage tone="error">
                    {issueOf("action.key")}
                  </FieldMessage>
                )}
              </>
            )}
          </fieldset>

          {action.kind === "click" && (
            <fieldset className="card">
              <legend className="ttl">クリック位置</legend>
              <Segmented
                label="クリック位置"
                value={action.position.mode}
                disabled={locked}
                items={[
                  { value: "cursor", label: "現在のカーソル位置" },
                  { value: "fixed", label: "座標を指定" },
                ]}
                onChange={(mode) =>
                  updateConfig({
                    ...config,
                    action: {
                      ...action,
                      position:
                        mode === "cursor"
                          ? { mode }
                          : { mode, x: null, y: null },
                    },
                  })
                }
              />
              {action.position.mode === "cursor" ? (
                <FieldMessage tone="note">{M.cursorNote}</FieldMessage>
              ) : (
                <>
                  <div className="line between">
                    {action.position.x !== null &&
                    action.position.y !== null ? (
                      <span className="coord">
                        X {action.position.x.toLocaleString()} / Y{" "}
                        {action.position.y.toLocaleString()}
                      </span>
                    ) : (
                      <span className="coord unset">未設定</span>
                    )}
                    <Button
                      disabled={locked}
                      onClick={() => api.beginPick().catch(fail)}
                    >
                      画面で指定
                    </Button>
                  </div>
                  {positionError && (
                    <FieldMessage tone="error">{positionError}</FieldMessage>
                  )}
                </>
              )}
            </fieldset>
          )}

          <fieldset className="card">
            <legend className="ttl">間隔</legend>
            <div className="line">
              <NumberField
                label="間隔（ミリ秒）"
                value={numbers.interval}
                unit="ミリ秒"
                error={Boolean(issueOf("intervalMs"))}
                disabled={locked}
                onChange={(t) => setNumber("interval", t)}
              />
            </div>
            {issueOf("intervalMs") ? (
              <FieldMessage tone="error">{issueOf("intervalMs")}</FieldMessage>
            ) : (
              shortInterval && (
                <FieldMessage tone="warning">{M.shortInterval}</FieldMessage>
              )
            )}
          </fieldset>

          <fieldset className="card">
            <legend className="ttl">停止条件</legend>
            <Segmented
              label="停止条件"
              value={config.stop.kind}
              disabled={locked}
              items={[
                { value: "manual", label: "手動で止めるまで" },
                { value: "count", label: "回数" },
                { value: "duration", label: "時間" },
              ]}
              onChange={setStopKind}
            />
            {config.stop.kind === "manual" && (
              <FieldMessage tone="note">{M.manualNote}</FieldMessage>
            )}
            {config.stop.kind === "count" && (
              <>
                <div className="line">
                  <NumberField
                    label="回数"
                    value={numbers.count}
                    unit="回"
                    error={Boolean(issueOf("stop.count"))}
                    disabled={locked}
                    onChange={(t) => setNumber("count", t)}
                  />
                </div>
                {issueOf("stop.count") && (
                  <FieldMessage tone="error">
                    {issueOf("stop.count")}
                  </FieldMessage>
                )}
              </>
            )}
            {config.stop.kind === "duration" && (
              <>
                <div className="line">
                  <NumberField
                    label="時間（秒）"
                    value={numbers.seconds}
                    unit="秒"
                    error={Boolean(issueOf("stop.seconds"))}
                    disabled={locked}
                    onChange={(t) => setNumber("seconds", t)}
                  />
                </div>
                {issueOf("stop.seconds") && (
                  <FieldMessage tone="error">
                    {issueOf("stop.seconds")}
                  </FieldMessage>
                )}
              </>
            )}
          </fieldset>

          <fieldset className="card">
            <legend className="ttl">開始・停止のホットキー</legend>
            <div className="line">
              <KeyCapture
                label="開始・停止のホットキー"
                value={hotkey}
                recording={recording === "hotkey"}
                error={Boolean(hotkeyError)}
                disabled={locked}
                onStart={() => setRecording("hotkey")}
                onCancel={() => setRecording(null)}
                onCapture={(key, modifiers) =>
                  void captureHotkey(key, modifiers)
                }
              />
            </div>
            {hotkeyError && (
              <FieldMessage tone="error">{hotkeyError}</FieldMessage>
            )}
            <FieldMessage tone="note">{M.hotkeyNote}</FieldMessage>
          </fieldset>

          <fieldset className="card">
            <legend className="ttl">プリセット</legend>
            {presets.length === 0 ? (
              <span className="empty">{M.noPresets}</span>
            ) : (
              <ul className="list" aria-label="プリセット">
                {presets.map((p) =>
                  editing?.id === p.id ? (
                    <li key={p.id} className="row">
                      <div className="edit">
                        <TextField
                          label="プリセット名"
                          value={editing.name}
                          error={Boolean(editing.error)}
                          autoFocus
                          onChange={(name) =>
                            setEditing({ ...editing, name, error: null })
                          }
                          onEnter={() => void submitRename()}
                          onEscape={() => setEditing(null)}
                        />
                        {editing.error && (
                          <FieldMessage tone="error">
                            {editing.error}
                          </FieldMessage>
                        )}
                      </div>
                      <div className="acts">
                        <Button
                          kind="primary"
                          onClick={() => void submitRename()}
                        >
                          保存
                        </Button>
                        <Button onClick={() => setEditing(null)}>
                          キャンセル
                        </Button>
                      </div>
                    </li>
                  ) : (
                    <li key={p.id} className={`row${locked ? " dis" : ""}`}>
                      <span className="n">{p.name}</span>
                      <div className="acts">
                        <Button
                          disabled={locked}
                          onClick={() =>
                            api
                              .applyPreset(p.id)
                              .then(() => reload())
                              .then(() => setStartError(null))
                              .catch(fail)
                          }
                        >
                          適用
                        </Button>
                        <button
                          type="button"
                          className="link"
                          disabled={locked}
                          aria-label={`${p.name}の名前を変更`}
                          onClick={() =>
                            setEditing({ id: p.id, name: p.name, error: null })
                          }
                        >
                          名前変更
                        </button>
                        <button
                          type="button"
                          className="link"
                          disabled={locked}
                          aria-label={`${p.name}を削除`}
                          onClick={() =>
                            setDialog({ kind: "delete", preset: p })
                          }
                        >
                          削除
                        </button>
                      </div>
                    </li>
                  ),
                )}
              </ul>
            )}
            <div className="line">
              <Button
                disabled={locked}
                onClick={() =>
                  setDialog({ kind: "save", name: "", error: null })
                }
              >
                現在の設定を保存
              </Button>
            </div>
          </fieldset>
        </main>
        <footer className="foot">
          <span>LoopAct v{app.version}</span>
          <button
            type="button"
            className="link"
            disabled={updating}
            onClick={() => void checkUpdate()}
          >
            {update.kind === "checking"
              ? "確認しています…"
              : "アップデートを確認"}
          </button>
        </footer>
      </div>

      <div className="bar">
        {run.kind === "running" ? (
          <>
            <Button
              kind="danger"
              size="l"
              onClick={() => api.stopRun().catch(fail)}
            >
              停止（{hk}）
            </Button>
            <span className="stat run" role="status">
              連打中 ・ 送信 {run.sent.toLocaleString()}回 ・ 経過{" "}
              {formatElapsed(now() - run.startedAt)}
            </span>
          </>
        ) : (
          <>
            <Button
              kind="primary"
              size="l"
              disabled={blocked}
              onClick={() => void start()}
            >
              開始（{hk}）
            </Button>
            <span className="stat" role="status">
              {blocked
                ? M.blocked
                : `ホットキー ${hk} でも開始・停止できます。`}
            </span>
          </>
        )}
      </div>

      {dialog?.kind === "save" && (
        <Dialog
          title="プリセットを保存"
          actions={
            <>
              <Button onClick={() => setDialog(null)}>キャンセル</Button>
              <Button kind="primary" onClick={() => submitSave(dialog.name)}>
                保存
              </Button>
            </>
          }
        >
          <label>
            名前
            <TextField
              label="名前"
              value={dialog.name}
              error={Boolean(dialog.error)}
              autoFocus
              onChange={(name) =>
                setDialog({ kind: "save", name, error: null })
              }
              onEnter={() => submitSave(dialog.name)}
              onEscape={() => setDialog(null)}
            />
          </label>
          {dialog.error && (
            <FieldMessage tone="error">{dialog.error}</FieldMessage>
          )}
        </Dialog>
      )}
      {dialog?.kind === "overwrite" && (
        <Dialog
          title={`「${dialog.name}」を上書きしますか？`}
          actions={
            <>
              <Button onClick={() => setDialog(null)}>キャンセル</Button>
              <Button
                kind="primary"
                onClick={() => void savePreset(dialog.name)}
              >
                上書き
              </Button>
            </>
          }
        >
          <p className="db">
            同じ名前のプリセットがあります。現在の設定で置き換えます。
          </p>
        </Dialog>
      )}
      {dialog?.kind === "delete" && (
        <Dialog
          title={`「${dialog.preset.name}」を削除しますか？`}
          actions={
            <>
              <Button onClick={() => setDialog(null)}>キャンセル</Button>
              <Button
                kind="danger"
                onClick={() =>
                  api
                    .deletePreset(dialog.preset.id)
                    .then((list) => {
                      setApp((a) => (a ? { ...a, presets: list } : a));
                      setDialog(null);
                    })
                    .catch(fail)
                }
              >
                削除
              </Button>
            </>
          }
        >
          <p className="db">この操作は取り消せません。</p>
        </Dialog>
      )}
    </div>
  );
}
