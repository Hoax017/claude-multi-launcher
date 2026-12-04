import { useEffect, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";

/** Built version in the bottom-right corner, with a "dev" badge when served by Vite. */
export function VersionBadge() {
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    void getVersion()
      .then(setVersion)
      .catch(() => {});
  }, []);

  if (!version) return null;

  return (
    <div className="pointer-events-none fixed bottom-2.5 right-3.5 z-10 flex select-none items-center gap-1.5 text-[10px] text-neutral-500">
      <span className="tabular-nums">v{version}</span>
      {import.meta.env.DEV && (
        <span className="rounded border border-amber-500/40 bg-amber-500/15 px-1 py-px font-semibold uppercase tracking-wide text-amber-400">
          dev
        </span>
      )}
    </div>
  );
}
