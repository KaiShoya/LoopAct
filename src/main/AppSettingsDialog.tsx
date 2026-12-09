import {
  useEffect,
  useId,
  useRef,
  type ReactNode,
  type RefObject,
} from "react";
import { useTranslation } from "../lib/i18n";

export function AppSettingsDialog({
  children,
  actions,
  version,
  trigger,
  onClose,
}: {
  children: ReactNode;
  actions: ReactNode;
  version: string;
  trigger: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
}) {
  const t = useTranslation();
  const titleId = useId();
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const node = dialog.current;
    if (!node) return;
    node.showModal();
    return () => {
      node.close();
      trigger.current?.focus();
    };
  }, [trigger]);

  return (
    <dialog
      ref={dialog}
      className="dialog app-settings"
      aria-labelledby={titleId}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
    >
      <div className="app-settings-content">
        <div className="app-settings-head">
          <h2 className="dt" id={titleId}>
            {t("アプリ設定")}
          </h2>
          <div className="acts">{actions}</div>
        </div>
        {children}
        <fieldset className="card">
          <legend className="ttl">{t("バージョン")}</legend>
          <p className="app-version">LoopAct v{version}</p>
        </fieldset>
      </div>
    </dialog>
  );
}
