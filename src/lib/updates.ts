import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { relaunch } from "@tauri-apps/plugin-process";
import { check } from "@tauri-apps/plugin-updater";
import { isMac, isWindows } from "./platform";

const LATEST_RELEASE_API =
  "https://api.github.com/repos/Hoax017/claude-multi-launcher/releases/latest";

/** Interval between automatic checks while the app keeps running. */
export const UPDATE_CHECK_INTERVAL_MS = 24 * 60 * 60 * 1000;

export interface UpdateInfo {
  version: string;
  /** Direct link to the installer for this OS (release page if none). */
  downloadUrl: string;
  releaseUrl: string;
  /** Release notes (Markdown): the commits since the previous version. */
  notes: string;
}

/** True when `latest` is a strictly higher dotted version than `current`. */
export function isNewerVersion(latest: string, current: string): boolean {
  const parse = (v: string) =>
    v.replace(/^v/, "").split(/[.-]/).slice(0, 3).map((n) => Number.parseInt(n, 10) || 0);
  const a = parse(latest);
  const b = parse(current);
  for (let i = 0; i < 3; i++) {
    if ((a[i] ?? 0) !== (b[i] ?? 0)) return (a[i] ?? 0) > (b[i] ?? 0);
  }
  return false;
}

interface ReleaseAsset {
  name: string;
  browser_download_url: string;
}

function pickInstaller(assets: ReleaseAsset[]): ReleaseAsset | undefined {
  const [stable, pattern] = isMac
    ? ["Claude-Launcher-macos.dmg", /\.dmg$/i]
    : ["Claude-Launcher-windows-setup.exe", /-setup\.exe$/i];
  return assets.find((a) => a.name === stable) ?? assets.find((a) => pattern.test(a.name));
}

/**
 * Reads the latest published release from GitHub (one anonymous request,
 * nothing about the user is sent) and returns it when it is newer than the
 * running app.
 */
export async function checkForUpdate(): Promise<{ current: string; update: UpdateInfo | null }> {
  const current = await getVersion();
  const response = await fetch(LATEST_RELEASE_API, {
    headers: { Accept: "application/vnd.github+json" },
    // GitHub sends max-age=60: skip the WebView's HTTP cache so a release
    // published moments ago is not hidden behind a stale answer.
    cache: "no-store",
  });
  if (response.status === 404) return { current, update: null };
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  const release = await response.json();
  const latest = String(release.tag_name ?? "").replace(/^v/, "");
  if (!latest || release.draft || release.prerelease || !isNewerVersion(latest, current)) {
    return { current, update: null };
  }
  const installer = pickInstaller(release.assets ?? []);
  return {
    current,
    update: {
      version: latest,
      downloadUrl: installer?.browser_download_url ?? release.html_url,
      releaseUrl: release.html_url,
      notes: String(release.body ?? ""),
    },
  };
}

export function openReleaseUrl(url: string) {
  return invoke<void>("open_release_url", { url });
}

/** Download progress, in percent when the size is known. */
export type InstallProgress =
  | { phase: "downloading"; percent: number | null }
  | { phase: "installing" };

/**
 * Downloads, verifies (minisign signature, see `plugins.updater` in
 * tauri.conf.json) and installs the latest version, then restarts the app.
 * On Windows the installer closes the app and starts the new version itself.
 *
 * Returns false when no in-app update applies (a release published before
 * the updater existed, the portable exe, a deb or rpm without rights): the
 * caller then opens the download link instead.
 */
export async function installUpdate(onProgress: (p: InstallProgress) => void): Promise<boolean> {
  let update;
  try {
    update = await check();
  } catch {
    return false;
  }
  if (!update) return false;
  let total: number | null = null;
  let received = 0;
  await update.downloadAndInstall((event) => {
    if (event.event === "Started") {
      total = event.data.contentLength ?? null;
      onProgress({ phase: "downloading", percent: total ? 0 : null });
    } else if (event.event === "Progress") {
      received += event.data.chunkLength;
      onProgress({
        phase: "downloading",
        percent: total ? Math.min(100, Math.round((received / total) * 100)) : null,
      });
    } else if (event.event === "Finished") {
      onProgress({ phase: "installing" });
    }
  });
  if (!isWindows) await relaunch();
  return true;
}
