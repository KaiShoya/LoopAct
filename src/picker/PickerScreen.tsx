import { useEffect, useState } from "react";
import type { Api } from "../api/client";
import { translator } from "../lib/i18n";
import type { Locale } from "../api/types";
import { isMac } from "../lib/keys";

/** 30秒操作がなければ取り消す。 */
export const PICK_TIMEOUT_MS = 30_000;

/** 座標指定オーバーレイ（docs/03_spec/screens/point-picker.md）。ディスプレイごとに表示する。 */
export function PickerScreen({ api, primary }: { api: Api; primary: boolean }) {
  const [locale, setLocale] = useState<Locale | null>(null);
  useEffect(() => {
    let active = true;
    void api
      .getState()
      .then((s) => {
        if (active) setLocale(s.locale);
      })
      .catch(() => {
        if (active) setLocale("en");
      });
    return () => {
      active = false;
    };
  }, [api]);
  const t = translator(locale ?? "en");
  const [cursor, setCursor] = useState<{ x: number; y: number } | null>(null);

  useEffect(() => {
    document.documentElement.classList.add("picker-page");
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") void api.cancelPick();
    };
    window.addEventListener("keydown", onKey);
    // 取り消しは1枚目のウィンドウだけが送る。
    const timer = primary
      ? setTimeout(() => void api.cancelPick(), PICK_TIMEOUT_MS)
      : undefined;
    return () => {
      document.documentElement.classList.remove("picker-page");
      window.removeEventListener("keydown", onKey);
      if (timer) clearTimeout(timer);
    };
  }, [api, primary]);

  // 表示用の目安。保存する座標はRust側でウィンドウの位置と倍率から求める。
  const scale = isMac ? 1 : window.devicePixelRatio || 1;
  const label = cursor
    ? `X ${Math.round((window.screenX + cursor.x) * scale)} / Y ${Math.round((window.screenY + cursor.y) * scale)}`
    : "";

  if (!locale) return null;
  return (
    <div
      lang={locale}
      className="picker"
      role="application"
      aria-label={t("座標指定")}
      onMouseMove={(e) => setCursor({ x: e.clientX, y: e.clientY })}
      onMouseDown={(e) => {
        if (e.button === 0) void api.pickPoint(e.clientX, e.clientY);
        if (e.button === 2) void api.cancelPick();
      }}
      onContextMenu={(e) => e.preventDefault()}
    >
      <div className="guide">
        {t("クリックした位置を登録します。Escで取り消し")}
      </div>
      {cursor && (
        <>
          <div className="hline" style={{ top: cursor.y }} />
          <div className="vline" style={{ left: cursor.x }} />
          <div
            className="pos"
            style={{ left: cursor.x + 12, top: cursor.y + 12 }}
          >
            {label}
          </div>
        </>
      )}
    </div>
  );
}
