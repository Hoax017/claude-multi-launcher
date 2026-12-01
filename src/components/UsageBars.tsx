import type { PlanUsage } from "../types/profile";

const FIVE_HOURS_MS = 5 * 60 * 60 * 1000;

function barColor(pct: number): string {
  if (pct >= 90) return "bg-red-500";
  if (pct >= 70) return "bg-amber-400";
  return "bg-emerald-400";
}

function formatAge(ms: number): string {
  const min = Math.max(0, Math.round((Date.now() - ms) / 60000));
  if (min < 1) return "à l'instant";
  if (min < 60) return `il y a ${min} min`;
  const h = Math.round(min / 60);
  if (h < 48) return `il y a ${h} h`;
  return `il y a ${Math.round(h / 24)} j`;
}

function Bar({
  label,
  pct,
  stale,
  compact,
}: {
  label: string;
  pct: number;
  stale: boolean;
  compact: boolean;
}) {
  return (
    <div
      className={`flex items-center gap-1.5 ${stale ? "opacity-45" : ""}`}
    >
      <span className="w-5 shrink-0 text-[10px] text-neutral-500">{label}</span>
      <div
        className={`h-1.5 overflow-hidden rounded-full bg-neutral-800 ${
          compact ? "w-14" : "w-20"
        }`}
      >
        <div
          className={`h-full rounded-full ${barColor(pct)}`}
          style={{ width: `${Math.max(pct, 2)}%` }}
        />
      </div>
      <span className="w-8 shrink-0 text-right font-mono text-[10px] text-neutral-300">
        {pct}%
      </span>
    </div>
  );
}

/** 5-hour and 7-day plan usage, as last recorded by Claude Desktop. */
export function UsageBars({
  usage,
  compact = false,
}: {
  usage: PlanUsage | null | undefined;
  compact?: boolean;
}) {
  if (!usage) {
    return (
      <p className="text-[10px] text-neutral-600">
        Usage inconnu (lance Claude une fois)
      </p>
    );
  }
  const fiveHourStale = Date.now() - usage.sampledAtMs > FIVE_HOURS_MS;
  const sampledAt = new Date(usage.sampledAtMs).toLocaleString("fr-FR", {
    dateStyle: "short",
    timeStyle: "short",
  });
  const detail = [
    `Fenêtre 5 h : ${usage.fiveHour}% utilisé${fiveHourStale ? " (relevé ancien, sans doute réinitialisée)" : ""}`,
    `Semaine (7 j) : ${usage.sevenDay}% utilisé`,
    `Relevé par Claude Desktop le ${sampledAt} (${formatAge(usage.sampledAtMs)})`,
  ].join("\n");
  return (
    <div
      className={`flex flex-wrap items-center ${compact ? "gap-x-2 gap-y-0.5" : "gap-x-4 gap-y-1"}`}
      title={detail}
    >
      <Bar label="5 h" pct={usage.fiveHour} stale={fiveHourStale} compact={compact} />
      <Bar label="7 j" pct={usage.sevenDay} stale={false} compact={compact} />
      {!compact && (
        <span className="text-[10px] text-neutral-600">
          {formatAge(usage.sampledAtMs)}
        </span>
      )}
    </div>
  );
}

export default UsageBars;
