// 共通部品（design/foundations/catalog.json の FND-01〜08）。
import { useEffect, useRef, type ReactNode } from "react";
import type { Modifier } from "../api/types";
import { useTranslation } from "../lib/i18n";
import { capture, comboLabel } from "../lib/keys";

type ButtonProps = {
  kind?: "primary" | "secondary" | "danger";
  size?: "l" | "s";
  disabled?: boolean;
  onClick?: () => void;
  children: ReactNode;
  type?: "button" | "submit";
};

export function Button({
  kind = "secondary",
  size = "s",
  disabled,
  onClick,
  children,
  type = "button",
}: ButtonProps) {
  return (
    <button
      type={type}
      className={`btn ${kind} ${size}`}
      disabled={disabled}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

export function Segmented<T extends string | number>({
  label,
  items,
  value,
  onChange,
  disabled,
}: {
  label: string;
  items: { value: T; label: string }[];
  value: T;
  onChange: (v: T) => void;
  disabled?: boolean;
}) {
  return (
    <div className="seggroup" role="radiogroup" aria-label={label}>
      {items.map((it) => (
        <button
          key={String(it.value)}
          type="button"
          role="radio"
          aria-checked={it.value === value}
          className="seg"
          disabled={disabled}
          onClick={() => it.value !== value && onChange(it.value)}
        >
          {it.label}
        </button>
      ))}
    </div>
  );
}

export function NumberField({
  label,
  value,
  unit,
  error,
  disabled,
  onChange,
}: {
  label: string;
  value: string;
  unit: string;
  error?: boolean;
  disabled?: boolean;
  onChange: (text: string) => void;
}) {
  return (
    <div className={`field${error ? " error" : ""}${disabled ? " dis" : ""}`}>
      <input
        aria-label={label}
        aria-invalid={error || undefined}
        inputMode="numeric"
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(e.target.value)}
      />
      <span className="u">{unit}</span>
    </div>
  );
}

export function TextField({
  label,
  value,
  error,
  autoFocus,
  onChange,
  onEnter,
  onEscape,
}: {
  label: string;
  value: string;
  error?: boolean;
  autoFocus?: boolean;
  onChange: (v: string) => void;
  onEnter?: () => void;
  onEscape?: () => void;
}) {
  return (
    <div className={`field${error ? " error" : ""}`}>
      <input
        aria-label={label}
        aria-invalid={error || undefined}
        value={value}
        autoFocus={autoFocus}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.nativeEvent.isComposing) return;
          if (e.key === "Enter") onEnter?.();
          if (e.key === "Escape") onEscape?.();
        }}
      />
    </div>
  );
}

export type Tone = "note" | "warning" | "error";

export function FieldMessage({
  tone,
  children,
}: {
  tone: Tone;
  children: ReactNode;
}) {
  return (
    <p className={`msg ${tone}`} role={tone === "error" ? "alert" : undefined}>
      {children}
    </p>
  );
}

/** キーを押して登録する欄（FND-05）。 */
export function KeyCapture({
  label,
  value,
  recording,
  error,
  disabled,
  onStart,
  onCapture,
  onCancel,
}: {
  label: string;
  value: { key: string; modifiers: Modifier[] } | null;
  recording: boolean;
  error?: boolean;
  disabled?: boolean;
  onStart: () => void;
  onCapture: (key: string, modifiers: Modifier[]) => void;
  onCancel: () => void;
}) {
  const t = useTranslation();
  const ref = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (recording) ref.current?.focus();
  }, [recording]);
  const cls = recording ? "rec" : error ? "error" : value ? "" : "empty";
  return (
    <button
      ref={ref}
      type="button"
      aria-label={label}
      className={`key ${cls}`}
      disabled={disabled}
      onClick={() => !recording && onStart()}
      onBlur={() => recording && onCancel()}
      onKeyDown={(e) => {
        if (!recording) return;
        e.preventDefault();
        const c = capture(e.nativeEvent);
        if (c.kind === "cancel") onCancel();
        if (c.kind === "combo") onCapture(c.key, c.modifiers);
      }}
    >
      <span className="v">
        {recording
          ? t("キーを押してください")
          : value
            ? comboLabel(value.key, value.modifiers)
            : t("未設定")}
      </span>
      <span className="h">
        {recording
          ? t("Escで取り消し")
          : disabled
            ? ""
            : value
              ? t("変更")
              : t("クリックして指定")}
      </span>
    </button>
  );
}

export function Banner({
  tone,
  title,
  body,
  action,
  progress,
}: {
  tone: "info" | "warning" | "error";
  title: string;
  body?: string;
  action?: { label: string; onClick: () => void; disabled?: boolean };
  /** 0〜100。値が分からないときは null。 */
  progress?: number | null;
}) {
  return (
    <section
      className={`banner ${tone}`}
      role={tone === "info" ? "status" : "alert"}
    >
      <span className="t">{title}</span>
      {body && <span className="b">{body}</span>}
      {progress !== undefined && <ProgressBar value={progress} />}
      {action && (
        <Button disabled={action.disabled} onClick={action.onClick}>
          {action.label}
        </Button>
      )}
    </section>
  );
}

/** FND-11 ProgressBar */
export function ProgressBar({ value }: { value: number | null }) {
  return (
    <div
      className="progress"
      role="progressbar"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={value ?? undefined}
    >
      <div className="fill" style={{ width: `${value ?? 30}%` }} />
    </div>
  );
}

export function StatusBadge({ running }: { running: boolean }) {
  const t = useTranslation();
  return (
    <span className={`badge${running ? " running" : ""}`}>
      {running ? t("連打中") : t("停止中")}
    </span>
  );
}

export function Dialog({
  title,
  children,
  actions,
}: {
  title: string;
  children?: ReactNode;
  actions: ReactNode;
}) {
  return (
    <div className="scrim">
      <div
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-label={title}
      >
        <h2 className="dt">{title}</h2>
        {children}
        <div className="acts">{actions}</div>
      </div>
    </div>
  );
}
