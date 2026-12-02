import type { PlanUsage } from "../types/profile";
import { formatAge, formatDateTime, useT } from "../i18n";

const FIVE_HOURS_MS = 5 * 60 * 60 * 1000;

function barColor(pct: number): string {
  if (pct >= 90) return "bg-red-500";
  if (pct >= 70) return "bg-amber-400";
  return "bg-emerald-400";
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
      <span className="min-w-5 shrink-0 text-[10px] text-neutral-500">{label}</span>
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
      <span className="w-8 shrink-0 text-end font-mono text-[10px] text-neutral-300">
        {pct}%
      </span>
    </div>
  );
}

/** 5-hour and 7-day plan usage, from Claude Desktop's file or the live API. */
export function UsageBars({
  usage,
  compact = false,
}: {
  usage: PlanUsage | null | undefined;
  compact?: boolean;
}) {
  const t = useT();
  if (!usage) {
    return (
      <p className="text-[10px] text-neutral-600">
        {t("usage.unknown")}
      </p>
    );
  }
  const now = Date.now();
  const fiveHourStale =
    usage.fiveHourResetsAtMs != null
      ? usage.fiveHourResetsAtMs < now
      : now - usage.sampledAtMs > FIVE_HOURS_MS;
  const sampledAt = formatDateTime(usage.sampledAtMs);
  const resets = (ms: number | null) =>
    ms != null ? t("usage.resetsAt", { date: formatDateTime(ms) }) : "";
  const detail = [
    t("usage.fiveHourDetail", { pct: usage.fiveHour }) +
      (fiveHourStale ? t("usage.staleSuffix") : resets(usage.fiveHourResetsAtMs)),
    t("usage.weekDetail", { pct: usage.sevenDay }) + resets(usage.sevenDayResetsAtMs),
    t(usage.live ? "usage.sampledLive" : "usage.sampled", {
      date: sampledAt,
      age: formatAge(usage.sampledAtMs),
    }),
  ].join("\n");
  return (
    <div
      className={`flex flex-wrap items-center ${compact ? "gap-x-2 gap-y-0.5" : "gap-x-4 gap-y-1"}`}
      data-tip={detail}
    >
      <Bar label={t("usage.fiveHourShort")} pct={usage.fiveHour} stale={fiveHourStale} compact={compact} />
      <Bar label={t("usage.sevenDayShort")} pct={usage.sevenDay} stale={false} compact={compact} />
      {!compact && (
        <span className="text-[10px] text-neutral-600">
          {formatAge(usage.sampledAtMs)}
        </span>
      )}
    </div>
  );
}

export default UsageBars;
