import { useEffect, useMemo, useState } from "react";
import type { ConversationSummary, CopyConversationReport, Profile } from "../types/profile";
import { BrandMark } from "./BrandMark";
import { folderName } from "./CliLaunchModal";
import { tauriApi } from "../lib/tauriApi";
import { formatAge, useT } from "../i18n";

/** Source id of the default Claude installation (see `conversations.rs`). */
export const DEFAULT_SOURCE_ID = "@default";

/** A profile, or the default installation. */
export type CopySource = Pick<Profile, "id" | "name" | "badgeColor">;

export interface CopyConversationModalProps {
  /** Where the conversation is copied from; null keeps the modal closed. */
  source: CopySource | null;
  profiles: Profile[];
  onClose: () => void;
  onCopied: (report: CopyConversationReport) => void;
}

/**
 * Orders sessions as a tree: each one followed by those started from it.
 * The newest-first input order is kept, a family ranking by its newest member.
 */
function asTree(items: ConversationSummary[]) {
  const keys = new Set(items.map((c) => c.key));
  const children = new Map<string | null, ConversationSummary[]>();
  const rank = new Map<string, number>();
  const byKey = new Map(items.map((c) => [c.key, c]));
  items.forEach((c, index) => {
    const parent = c.parentKey && keys.has(c.parentKey) ? c.parentKey : null;
    children.set(parent, [...(children.get(parent) ?? []), c]);
    for (
      let node: ConversationSummary | undefined = c;
      node && !rank.has(node.key);
      node = node.parentKey ? byKey.get(node.parentKey) : undefined
    ) {
      rank.set(node.key, index);
    }
  });

  const rows: { item: ConversationSummary; depth: number }[] = [];
  const visit = (parent: string | null, depth: number) => {
    const list = children.get(parent) ?? [];
    for (const item of [...list].sort((a, b) => rank.get(a.key)! - rank.get(b.key)!)) {
      rows.push({ item, depth });
      visit(item.key, depth + 1);
    }
  };
  visit(null, 0);
  return rows;
}

/** Copies one Claude Code conversation of a source to chosen profiles. */
export function CopyConversationModal({
  source,
  profiles,
  onClose,
  onCopied,
}: CopyConversationModalProps) {
  const t = useT();
  const [items, setItems] = useState<ConversationSummary[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<string | null>(null);
  const [targets, setTargets] = useState<Set<string>>(new Set());
  const [copying, setCopying] = useState(false);

  useEffect(() => {
    if (!source) return;
    setItems(null);
    setError(null);
    setQuery("");
    setSelected(null);
    setTargets(new Set());
    tauriApi
      .listConversations(source.id)
      .then(setItems)
      .catch((err) => setError(String(err)));
  }, [source]);

  useEffect(() => {
    if (!source) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [source, onClose]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!items) return [];
    if (!q) return items;
    return items.filter(
      (c) => c.title.toLowerCase().includes(q) || (c.cwd ?? "").toLowerCase().includes(q)
    );
  }, [items, query]);

  const rows = useMemo(() => asTree(filtered), [filtered]);

  if (!source) return null;

  const others = profiles.filter((p) => p.id !== source.id);

  const toggleTarget = (id: string) =>
    setTargets((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

  const submit = async () => {
    if (!selected || targets.size === 0) return;
    setCopying(true);
    setError(null);
    try {
      const report = await tauriApi.copyConversation(source.id, selected, [...targets]);
      onCopied(report);
    } catch (err) {
      setError(String(err));
    } finally {
      setCopying(false);
    }
  };

  return (
    <div className="modal-overlay fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs">
      <div className="flex max-h-[90vh] w-full max-w-lg flex-col rounded-2xl border border-neutral-800 bg-neutral-900 p-5 shadow-2xl">
        <div className="flex items-center gap-3 border-b border-neutral-800 pb-3">
          <BrandMark color={source.badgeColor} size={32} label={source.name} />
          <div className="min-w-0 flex-1">
            <h2 className="text-sm font-semibold text-neutral-100">{t("copyConv.title")}</h2>
            <p className="truncate text-[11px] text-neutral-400">
              {t("copyConv.from", { name: source.name })}
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg px-2 py-1 text-xs text-neutral-400 hover:bg-neutral-800 cursor-pointer"
          >
            {t("common.close")}
          </button>
        </div>

        <div className="mt-3 flex min-h-0 flex-1 flex-col gap-3 text-xs">
          <p className="text-[11px] text-neutral-500">{t("copyConv.scopeNote")}</p>

          <input
            autoFocus
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t("copyConv.search")}
            className="rounded-lg border border-neutral-700 bg-neutral-950 px-2.5 py-1.5 text-neutral-100 placeholder:text-neutral-600 focus:border-[#D97757] focus:outline-none"
          />

          <div className="min-h-[8rem] flex-1 overflow-y-auto rounded-lg border border-neutral-800">
            {items === null && !error ? (
              <p className="p-3 text-neutral-500">{t("copyConv.loading")}</p>
            ) : filtered.length === 0 ? (
              <p className="p-3 text-neutral-500">{t("copyConv.empty")}</p>
            ) : (
              <ul className="divide-y divide-neutral-800">
                {rows.map(({ item: c, depth }) => (
                  <li key={c.key}>
                    <button
                      type="button"
                      onClick={() => setSelected(c.key)}
                      style={{ paddingInlineStart: `${0.75 + depth * 1.25}rem` }}
                      className={`flex w-full items-start gap-2 px-3 py-2 text-left cursor-pointer ${
                        selected === c.key ? "bg-[#D97757]/15" : "hover:bg-neutral-800/60"
                      }`}
                    >
                      <span
                        className={`mt-0.5 h-3 w-3 shrink-0 rounded-full border ${
                          selected === c.key
                            ? "border-[#D97757] bg-[#D97757]"
                            : "border-neutral-600"
                        }`}
                      />
                      <span className="min-w-0 flex-1">
                        <span className="block truncate text-neutral-100">
                          {depth > 0 && <span className="text-neutral-500">↳ </span>}
                          {c.title}
                        </span>
                        <span className="block truncate text-[11px] text-neutral-500">
                          {c.kind === "desktop" ? t("copyConv.kindDesktop") : t("copyConv.kindCli")}
                          {c.cwd ? ` · ${folderName(c.cwd)}` : ""} · {formatAge(c.lastActivityMs)}
                          {c.archived ? ` · ${t("copyConv.archived")}` : ""}
                        </span>
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>

          <div className="space-y-1.5">
            <p className="text-neutral-300">{t("copyConv.to")}</p>
            {others.length === 0 ? (
              <p className="text-[11px] text-neutral-500">{t("copyConv.noOtherProfile")}</p>
            ) : (
              <div className="flex flex-wrap gap-1.5">
                {others.map((p) => (
                  <label
                    key={p.id}
                    className={`flex items-center gap-1.5 rounded-md border px-2 py-1 cursor-pointer ${
                      targets.has(p.id)
                        ? "border-[#D97757] text-[#f0a488]"
                        : "border-neutral-700 text-neutral-300 hover:bg-neutral-800"
                    }`}
                  >
                    <input
                      type="checkbox"
                      checked={targets.has(p.id)}
                      onChange={() => toggleTarget(p.id)}
                      className="accent-[#D97757]"
                    />
                    <span
                      className="h-2 w-2 rounded-full"
                      style={{ backgroundColor: p.badgeColor }}
                    />
                    {p.name}
                  </label>
                ))}
              </div>
            )}
          </div>

          <p className="text-[11px] text-neutral-500">{t("copyConv.forkNote")}</p>

          {error && <p className="text-[11px] text-red-300">{error}</p>}

          <div className="flex justify-end gap-2 pt-1">
            <button
              type="button"
              onClick={onClose}
              className="rounded-lg px-3 py-1.5 text-neutral-300 hover:bg-neutral-800 cursor-pointer"
            >
              {t("common.cancel")}
            </button>
            <button
              type="button"
              onClick={() => void submit()}
              disabled={copying || !selected || targets.size === 0}
              className="rounded-lg bg-[#D97757] px-4 py-1.5 font-semibold text-white hover:bg-[#c56748] disabled:opacity-50 cursor-pointer"
            >
              {copying ? t("common.processing") : t("copyConv.submit")}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

export default CopyConversationModal;
