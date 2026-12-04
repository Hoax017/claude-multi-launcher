import type { ReactNode } from "react";
import { useT } from "../i18n";
import type { UpdateInfo } from "../lib/updates";

interface ReleaseNotesModalProps {
  update: UpdateInfo;
  onClose: () => void;
  onOpenOnGitHub: () => void;
}

/** `code` spans of one line, rendered as React nodes (no HTML injection). */
function inline(text: string): ReactNode[] {
  return text.split(/(`[^`]+`)/g).map((part, i) =>
    part.startsWith("`") && part.endsWith("`") && part.length > 2 ? (
      <code key={i} className="rounded bg-neutral-800 px-1 py-px font-mono text-[11px] text-neutral-200">
        {part.slice(1, -1)}
      </code>
    ) : (
      <span key={i}>{part}</span>
    ),
  );
}

/** Minimal Markdown: `## headings`, `- list items`, paragraphs, `code`. */
function renderNotes(markdown: string): ReactNode[] {
  const blocks: ReactNode[] = [];
  let items: string[] = [];
  const flush = () => {
    if (items.length === 0) return;
    blocks.push(
      <ul key={`ul-${blocks.length}`} className="list-disc space-y-1 pl-4 marker:text-neutral-600">
        {items.map((item, i) => (
          <li key={i}>{inline(item)}</li>
        ))}
      </ul>,
    );
    items = [];
  };
  for (const raw of markdown.replace(/\r\n/g, "\n").split("\n")) {
    const line = raw.trim();
    const item = /^[-*]\s+(.*)$/.exec(line);
    if (item) {
      items.push(item[1]);
      continue;
    }
    flush();
    if (!line) continue;
    const heading = /^#{1,6}\s+(.*)$/.exec(line);
    blocks.push(
      heading ? (
        <h3 key={blocks.length} className="pt-1 text-xs font-semibold text-neutral-100">
          {heading[1]}
        </h3>
      ) : (
        <p key={blocks.length}>{inline(line)}</p>
      ),
    );
  }
  flush();
  return blocks;
}

/** Notes of the available version (GitHub release body), shown before updating. */
export function ReleaseNotesModal({ update, onClose, onOpenOnGitHub }: ReleaseNotesModalProps) {
  const t = useT();
  return (
    <div
      className="modal-overlay fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs"
      onClick={onClose}
    >
      <div
        className="flex max-h-[85vh] w-full max-w-lg flex-col rounded-2xl border border-neutral-800 bg-neutral-900 p-5 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-3 border-b border-neutral-800 pb-3">
          <h2 className="min-w-0 flex-1 text-sm font-semibold text-neutral-100">
            {t("update.notesTitle", { version: update.version })}
          </h2>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg px-2 py-1 text-xs text-neutral-400 hover:bg-neutral-800 cursor-pointer"
          >
            {t("common.close")}
          </button>
        </div>
        <div className="mt-3 min-h-0 flex-1 space-y-2 overflow-y-auto pr-1 text-xs leading-relaxed text-neutral-300 select-text">
          {update.notes.trim() ? renderNotes(update.notes) : <p>{t("update.noNotes")}</p>}
        </div>
        <div className="mt-4 flex justify-end border-t border-neutral-800 pt-3">
          <button
            type="button"
            onClick={onOpenOnGitHub}
            className="rounded-md px-2.5 py-1.5 text-xs text-neutral-300 hover:bg-white/10 hover:text-white cursor-pointer"
          >
            {t("update.viewOnGitHub")}
          </button>
        </div>
      </div>
    </div>
  );
}
