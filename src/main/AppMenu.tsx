import { useEffect, useId, useRef, useState, type RefObject } from "react";
import { useTranslation } from "../lib/i18n";

export function AppMenu({
  trigger,
  updating,
  onSettings,
  onCheckUpdate,
}: {
  trigger: RefObject<HTMLButtonElement | null>;
  updating: boolean;
  onSettings: () => void;
  onCheckUpdate: () => void;
}) {
  const t = useTranslation();
  const [open, setOpen] = useState(false);
  const menu = useRef<HTMLDivElement>(null);
  const menuId = useId();

  useEffect(() => {
    if (!open) return;
    const outside = (event: PointerEvent) => {
      if (!menu.current?.contains(event.target as Node)) setOpen(false);
    };
    document.addEventListener("pointerdown", outside);
    return () => document.removeEventListener("pointerdown", outside);
  }, [open]);

  const choose = (action: () => void) => {
    setOpen(false);
    trigger.current?.focus();
    action();
  };

  return (
    <div
      className="app-menu"
      ref={menu}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) setOpen(false);
      }}
      onKeyDown={(event) => {
        if (open && event.key === "Escape") {
          event.preventDefault();
          setOpen(false);
          trigger.current?.focus();
        }
      }}
    >
      <button
        ref={trigger}
        type="button"
        className="btn secondary app-menu-trigger"
        aria-label={t("アプリメニュー")}
        aria-expanded={open}
        aria-controls={menuId}
        onClick={() => setOpen(!open)}
      >
        …
      </button>
      <div id={menuId} className="app-menu-panel" hidden={!open}>
        <button type="button" onClick={() => choose(onSettings)}>
          {t("アプリ設定")}
        </button>
        <button
          type="button"
          disabled={updating}
          onClick={() => choose(onCheckUpdate)}
        >
          {t("アップデートを確認")}
        </button>
      </div>
    </div>
  );
}
