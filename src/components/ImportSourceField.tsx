import { useEffect, useState } from "react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { tauriApi } from "../lib/tauriApi";
import { formatDateTime, useT, type MessageKey } from "../i18n";
import type { SourceInspection, SourceKind } from "../types/profile";

export interface ImportSourceFieldProps {
  id: string;
  label: string;
  hint: string;
  kind: SourceKind;
  value: string;
  onChange: (value: string) => void;
  onInspection: (inspection: SourceInspection | null) => void;
}

const LEVEL_STYLES: Record<SourceInspection["level"], string> = {
  ok: "border-emerald-700/60 bg-emerald-950/40 text-emerald-300",
  warning: "border-amber-700/60 bg-amber-950/40 text-amber-300",
  error: "border-red-800/60 bg-red-950/40 text-red-300",
};

const LEVEL_ICON: Record<SourceInspection["level"], string> = {
  ok: "OK",
  warning: "!",
  error: "X",
};

/** Folder input with a browse button and live structure validation. */
export function ImportSourceField({
  id,
  label,
  hint,
  kind,
  value,
  onChange,
  onInspection,
}: ImportSourceFieldProps) {
  const t = useT();
  const [inspection, setInspection] = useState<SourceInspection | null>(null);
  const [checking, setChecking] = useState(false);
  const [recheckNonce, setRecheckNonce] = useState(0);
  const [closing, setClosing] = useState(false);
  const [closeError, setCloseError] = useState<string | null>(null);

  useEffect(() => {
    const path = value.trim();
    if (!path) {
      setInspection(null);
      setChecking(false);
      onInspection(null);
      return;
    }
    let cancelled = false;
    setChecking(true);
    const timer = window.setTimeout(async () => {
      try {
        const res = await tauriApi.inspectImportSource(path, kind);
        if (cancelled) return;
        setInspection(res);
        onInspection(res);
      } catch {
        if (!cancelled) {
          setInspection(null);
          onInspection(null);
        }
      } finally {
        if (!cancelled) setChecking(false);
      }
    }, 250);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
    // onInspection is a stable state setter supplied by the parent.
  }, [value, kind, recheckNonce]);

  const closeClaude = async () => {
    const path = value.trim();
    const ok = window.confirm(t("import.confirmClose", { path }));
    if (!ok) return;
    setClosing(true);
    setCloseError(null);
    try {
      await tauriApi.closeClaudeUsingFolder(path);
      await new Promise((r) => window.setTimeout(r, 1500));
    } catch (err) {
      setCloseError(String(err));
    } finally {
      setClosing(false);
      setRecheckNonce((n) => n + 1);
    }
  };

  const browse = async () => {
    try {
      const picked = await openDialog({
        directory: true,
        multiple: false,
        title: label,
        defaultPath: value.trim() || undefined,
      });
      if (typeof picked === "string") onChange(picked);
    } catch {
      /* dialog closed or unavailable */
    }
  };

  return (
    <div className="space-y-1.5">
      <label htmlFor={id} className="block text-neutral-300">
        {label}
      </label>
      <p className="text-[11px] text-neutral-500">{hint}</p>
      <div className="flex items-center gap-2">
        <input
          id={id}
          type="text"
          value={value}
          onChange={(e) => onChange(e.target.value)}
          placeholder={t("import.noFolder")}
          className="min-w-0 flex-1 rounded-lg border border-neutral-700 bg-neutral-950 px-2.5 py-1.5 font-mono text-[11px] text-neutral-100 placeholder:text-neutral-500 focus:border-[#D97757] focus:outline-none"
        />
        <button
          type="button"
          onClick={browse}
          className="shrink-0 rounded-lg border border-neutral-700 px-2.5 py-1.5 text-neutral-200 hover:bg-neutral-800 cursor-pointer"
        >
          {t("common.browse")}
        </button>
        {value && (
          <button
            type="button"
            onClick={() => onChange("")}
            data-tip={t("import.clear")}
            aria-label={t("import.clear")}
            className="shrink-0 rounded-lg px-2 py-1.5 text-neutral-500 hover:bg-neutral-800 hover:text-neutral-200 cursor-pointer"
          >
            x
          </button>
        )}
      </div>

      {checking && !inspection && (
        <p className="text-[11px] text-neutral-500">{t("import.checking")}</p>
      )}

      {inspection && (
        <div
          className={`rounded-lg border px-2.5 py-2 space-y-1.5 ${LEVEL_STYLES[inspection.level]}`}
        >
          <p className="flex items-start gap-1.5 font-medium">
            <span className="shrink-0 rounded bg-black/30 px-1 font-mono text-[10px]">
              {LEVEL_ICON[inspection.level]}
            </span>
            <span>
              {t(`importCheck.${inspection.summary}` as MessageKey)}
              {inspection.suggestion ? ` ${t("importCheck.betterFound")}` : ""}
            </span>
          </p>
          {inspection.sessionUpdatedAtMs && (
            <p className="text-[11px] text-neutral-400">
              {t("import.sessionUpdated", {
                date: formatDateTime(inspection.sessionUpdatedAtMs),
              })}
            </p>
          )}
          <ul className="flex flex-wrap gap-x-3 gap-y-0.5 text-[11px]">
            {inspection.items.map((item) => (
              <li
                key={item.label}
                className={
                  item.found
                    ? "text-neutral-300"
                    : item.required
                    ? "text-red-400"
                    : "text-neutral-600"
                }
                data-tip={
                  item.required
                    ? t("import.requiredItem")
                    : t("import.hintItem")
                }
              >
                {item.found ? "+" : "-"}{" "}
                {item.labelKey
                  ? t(`importCheck.${item.labelKey}` as MessageKey)
                  : item.label}
                {item.required ? " *" : ""}
              </li>
            ))}
          </ul>
          <div className="flex flex-wrap items-center gap-2 pt-0.5">
            {inspection.inUse && (
              <button
                type="button"
                onClick={closeClaude}
                disabled={closing}
                className="rounded-md bg-red-600 px-2 py-0.5 text-[11px] font-semibold text-white hover:bg-red-500 disabled:opacity-50 cursor-pointer"
              >
                {closing ? t("import.closing") : t("import.closeClaude")}
              </button>
            )}
            <button
              type="button"
              onClick={() => setRecheckNonce((n) => n + 1)}
              className="rounded-md border border-current/40 px-2 py-0.5 text-[11px] hover:bg-black/20 cursor-pointer"
            >
              {t("import.recheck")}
            </button>
          </div>
          {closeError && (
            <p className="text-[11px] text-red-400">{closeError}</p>
          )}
          {inspection.suggestion && (
            <div className="flex items-center gap-2 pt-0.5">
              <span className="min-w-0 truncate font-mono text-[11px] text-neutral-300">
                {inspection.suggestion}
              </span>
              <button
                type="button"
                onClick={() => onChange(inspection.suggestion ?? "")}
                className="shrink-0 rounded-md bg-neutral-100 px-2 py-0.5 text-[11px] font-semibold text-neutral-900 hover:bg-white cursor-pointer"
              >
                {t("import.useFolder")}
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
