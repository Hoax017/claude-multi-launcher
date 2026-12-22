//! macOS: per-profile Dock icon for Claude Desktop.
//!
//! The Dock and the app switcher show the icon of the app bundle a process
//! runs from, and no other process can change it later. So each profile gets
//! its own APFS clone of `Claude.app` (`clonefile`: shares every block with
//! the original, takes almost no disk space, every file stays byte for byte
//! identical, so Claude's code signature is unchanged). The profile's rosette,
//! in its badge color, is set as the Finder custom icon of the clone (an
//! `Icon\r` file at the bundle root, outside the signed contents). The
//! launcher then starts the clone instead of `/Applications/Claude.app`.
//!
//! Clones live in `<launcher dir>/bundles.noindex/<profile id>/`, excluded from
//! Spotlight (`.noindex`) and Time Machine. A clone is rebuilt when the
//! original Claude.app changes (update), its icon is redrawn when the badge
//! color changes, and the folder is removed with the profile.
//!
//! The clone is named after the profile (`Claude Perso.app`): Launch
//! Services shows a renamed bundle under its file name, so the Dock label and
//! the app switcher read "Claude Perso" while `Info.plist` stays untouched.
//! The clone is renamed at the next launch when the profile is renamed (never
//! while it runs). On Windows and Linux every entry point is a no-op.

use std::path::{Path, PathBuf};

/// Folder holding every profile clone, inside the launcher base folder.
pub const BUNDLES_DIR_NAME: &str = "bundles.noindex";

/// Four tones of the rosette emblem (same rules as `resolveBrandPalette` in
/// `src/lib/brandPalette.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrandPalette {
    pub bg: String,
    pub back: String,
    pub mid: String,
    pub front: String,
}

const DEFAULT_BRAND_COLOR: &str = "#D97757";

/// `(bg, back, mid, front)` of the curated presets.
const PRESETS: [(&str, &str, &str, &str); 6] = [
    ("#D97757", "#A44B2E", "#F4C7B8", "#FAF3EE"),
    ("#2563EB", "#1D4ED8", "#93C5FD", "#EFF6FF"),
    ("#059669", "#047857", "#6EE7B7", "#ECFDF5"),
    ("#7C3AED", "#5B21B6", "#C4B5FD", "#F5F3FF"),
    ("#D97706", "#B45309", "#FCD34D", "#FFFBEB"),
    ("#18181B", "#3F3F46", "#A1A1AA", "#FAFAFA"),
];

/// Same outline as `ROSETTE_PATH_D` in `src/components/BrandMark.tsx`.
const ROSETTE_PATH_D: &str = "M -4 -14 L -7 -44 C -7 -47 -3 -49 0 -49 C 3 -49 6 -47 6 -44 L 4 -15 L 18 -40 C 20 -43 24 -43 27 -41 C 30 -39 31 -36 29 -33 L 14 -10 L 39 -25 C 42 -27 46 -26 48 -23 C 50 -20 49 -16 46 -14 L 19 -3 L 46 -3 C 49 -3 51 0 51 3 C 51 6 49 9 46 9 L 18 7 L 42 19 C 45 21 46 25 44 28 C 42 31 38 32 35 30 L 12 14 L 29 36 C 31 39 30 43 27 45 C 24 47 20 46 18 43 L 4 17 L 5 44 C 5 47 2 49 -1 49 C -4 49 -7 47 -7 44 L -4 16 L -21 40 C -23 43 -27 43 -30 41 C -33 39 -34 35 -32 32 L -13 10 L -38 22 C -41 24 -45 22 -47 19 C -49 16 -48 12 -45 10 L -18 2 L -45 -2 C -48 -2 -50 -5 -50 -8 C -50 -11 -48 -14 -45 -14 L -18 -9 L -40 -26 C -43 -28 -43 -32 -41 -35 C -39 -38 -35 -39 -32 -37 L -11 -17 L -24 -40 C -26 -43 -24 -47 -21 -49 C -18 -51 -14 -50 -12 -47 Z";

fn normalize_hex(raw: &str) -> Option<String> {
    let hex = raw.trim().trim_start_matches('#');
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        6 => Some(format!("#{}", hex.to_ascii_uppercase())),
        3 => Some(format!(
            "#{}",
            hex.chars()
                .flat_map(|c| [c, c])
                .collect::<String>()
                .to_ascii_uppercase()
        )),
        _ => None,
    }
}

fn rgb(hex: &str) -> (f64, f64, f64) {
    let v = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
    (
        ((v >> 16) & 0xff) as f64,
        ((v >> 8) & 0xff) as f64,
        (v & 0xff) as f64,
    )
}

fn mix(a: &str, b: &str, ratio_b: f64) -> String {
    let (ar, ag, ab) = rgb(a);
    let (br, bg, bb) = rgb(b);
    let ch = |x: f64, y: f64| (x * (1.0 - ratio_b) + y * ratio_b).round().clamp(0.0, 255.0) as u8;
    format!("#{:02X}{:02X}{:02X}", ch(ar, br), ch(ag, bg), ch(ab, bb))
}

fn relative_luminance(hex: &str) -> f64 {
    let lin = |c: f64| {
        let s = c / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = rgb(hex);
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// Rosette palette for a profile badge color.
pub fn brand_palette(color: &str) -> BrandPalette {
    let bg = normalize_hex(color).unwrap_or_else(|| DEFAULT_BRAND_COLOR.into());
    if let Some(&(_, back, mid, front)) = PRESETS.iter().find(|p| p.0 == bg) {
        return BrandPalette { bg, back: back.into(), mid: mid.into(), front: front.into() };
    }
    let (back, mid, front) = if relative_luminance(&bg) < 0.08 {
        (mix(&bg, "#FFFFFF", 0.18), mix(&bg, "#FFFFFF", 0.58), mix(&bg, "#FFFFFF", 0.94))
    } else {
        (mix(&bg, "#000000", 0.28), mix(&bg, "#FFFFFF", 0.58), mix(&bg, "#FFFFFF", 0.9))
    };
    BrandPalette { bg, back, mid, front }
}

/// The profile emblem (the `BrandMark` badge) as a standalone SVG, with the
/// margin of the macOS app icon grid so it matches the other Dock icons.
pub fn profile_icon_svg(color: &str) -> String {
    let p = brand_palette(color);
    let layers = [
        ("translate(83, 41) scale(0.54) rotate(14)", &p.back),
        ("translate(71, 53) scale(0.68) rotate(-8)", &p.mid),
        ("translate(56, 69) scale(0.78)", &p.front),
    ];
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-8 -8 144 144" width="1024" height="1024"><rect x="6" y="6" width="116" height="116" rx="28" fill="{}"/>"#,
        p.bg
    );
    for (transform, fill) in layers {
        svg.push_str(&format!(
            r#"<path transform="{transform}" d="{ROSETTE_PATH_D}" fill="none" stroke="{}" stroke-width="11" stroke-linejoin="round"/><path transform="{transform}" d="{ROSETTE_PATH_D}" fill="{fill}"/>"#,
            p.bg
        ));
    }
    svg.push_str("</svg>");
    svg
}

/// File name of a profile clone: `Claude <profile name>.app`, with the
/// characters a file name cannot hold removed. Falls back to `fallback` (the
/// original bundle name) when nothing usable is left.
pub fn clone_file_name(profile_name: &str, fallback: &str) -> String {
    let cleaned: String = profile_name
        .chars()
        .map(|c| if c == '/' || c == ':' || c.is_control() { ' ' } else { c })
        .collect();
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let cleaned = cleaned.trim_start_matches('.').trim();
    let cleaned: String = cleaned.chars().take(60).collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        return fallback.to_string();
    }
    let stem = Path::new(fallback)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Claude");
    if cleaned.eq_ignore_ascii_case(stem) || cleaned.to_lowercase().starts_with(&format!("{} ", stem.to_lowercase())) {
        format!("{cleaned}.app")
    } else {
        format!("{stem} {cleaned}.app")
    }
}

/// Folder holding the clone of a profile.
pub fn profile_bundle_dir(base_dir: &Path, profile_id: &str) -> PathBuf {
    base_dir.join(BUNDLES_DIR_NAME).join(profile_id)
}

#[cfg(target_os = "macos")]
pub use imp::{prepare, refresh_icon, remove};

/// Clone of `source_bundle` for the profile, with its icon (macOS only).
#[cfg(not(target_os = "macos"))]
pub fn prepare(
    _base_dir: &Path,
    _profile_id: &str,
    _name: &str,
    _color: &str,
    _source_bundle: &Path,
) -> Option<PathBuf> {
    None
}
#[cfg(not(target_os = "macos"))]
pub fn refresh_icon(_base_dir: &Path, _profile_id: &str, _color: &str) {}
#[cfg(not(target_os = "macos"))]
pub fn remove(_base_dir: &Path, _profile_id: &str) {}

/// Value of `key` in an XML `Info.plist` (`<key>k</key><string>v</string>`).
fn plist_string(plist: &[u8], key: &str) -> Option<String> {
    let text = std::str::from_utf8(plist).ok()?;
    let after = &text[text.find(&format!("<key>{key}</key>"))? + key.len() + 11..];
    let start = after.find("<string>")? + 8;
    let end = after[start..].find("</string>")? + start;
    Some(after[start..end].trim().to_string())
}

/// Version of the Claude bundle an executable runs from (`Info.plist` of the
/// enclosing `.app`), or `None` outside a bundle.
pub fn bundle_version_of_exe(exe: &Path) -> Option<String> {
    let bundle = exe
        .ancestors()
        .find(|a| a.extension().is_some_and(|e| e == "app"))?;
    let plist = std::fs::read(bundle.join("Contents").join("Info.plist")).ok()?;
    plist_string(&plist, "CFBundleShortVersionString")
        .or_else(|| plist_string(&plist, "CFBundleVersion"))
}

/// Percent-decoded path of a `file://` URL.
fn file_url_path(url: &str) -> Option<PathBuf> {
    let raw = url.strip_prefix("file://")?.as_bytes();
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' && i + 2 < raw.len() {
            let byte = std::str::from_utf8(&raw[i + 1..i + 3])
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(b) = byte {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(raw[i]);
        i += 1;
    }
    Some(PathBuf::from(String::from_utf8(out).ok()?))
}

/// Version of the Claude update staged by Squirrel (`ShipItState.plist`) for
/// the clone of `profile_id`, when it is newer than the clone itself. Claude
/// downloaded it but its installer has not replaced the clone yet (it waits
/// for every instance of the clone to quit).
pub fn pending_update(base_dir: &Path, profile_id: &str) -> Option<String> {
    let home = std::env::var_os("HOME")?;
    let state = Path::new(&home)
        .join("Library/Caches/com.anthropic.claudefordesktop.ShipIt/ShipItState.plist");
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(state).ok()?).ok()?;
    let target = file_url_path(json.get("targetBundleURL")?.as_str()?)?;
    let update = file_url_path(json.get("updateBundleURL")?.as_str()?)?;
    if !target.starts_with(profile_bundle_dir(base_dir, profile_id)) {
        return None;
    }
    let plist = |b: &Path| std::fs::read(b.join("Contents").join("Info.plist")).ok();
    let (new, old) = (plist(&update)?, plist(&target)?);
    if !is_newer_plist(&new, &old) {
        return None;
    }
    plist_string(&new, "CFBundleShortVersionString")
}

/// Version of the app copy of a profile (`Info.plist` of its clone).
pub fn clone_version(base_dir: &Path, profile_id: &str) -> Option<String> {
    let dir = profile_bundle_dir(base_dir, profile_id);
    let app = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "app"))?;
    let plist = std::fs::read(app.join("Contents").join("Info.plist")).ok()?;
    plist_string(&plist, "CFBundleShortVersionString")
}

/// Dotted numeric version as comparable parts (`1.2.3` gives `[1, 2, 3]`).
fn version_parts(v: &str) -> Vec<u64> {
    v.split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

/// True when `a` is a strictly newer Claude version than `b`. Unreadable
/// versions count as not newer.
fn is_newer_plist(a: &[u8], b: &[u8]) -> bool {
    let version = |p: &[u8]| {
        plist_string(p, "CFBundleShortVersionString")
            .or_else(|| plist_string(p, "CFBundleVersion"))
            .map(|v| version_parts(&v))
            .filter(|v| !v.is_empty())
    };
    match (version(a), version(b)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::CString;
    use std::fs;
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::Mutex;

    use objc2::rc::autoreleasepool;
    use objc2::AllocAnyThread;
    use objc2_app_kit::{NSImage, NSWorkspace, NSWorkspaceIconCreationOptions};
    use objc2_foundation::{NSData, NSString};

    use super::{clone_file_name, profile_bundle_dir, profile_icon_svg, BUNDLES_DIR_NAME};

    const LSREGISTER: &str = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
    /// Badge color the current icon was drawn with.
    const ICON_STAMP: &str = "icon-color";
    /// Finder custom icon file of a folder or bundle.
    const ICON_FILE: &str = "Icon\r";

    /// Serializes clone builds (a profile may be created and launched at once).
    static LOCK: Mutex<()> = Mutex::new(());

    /// Returns the profile's clone of `source_bundle`, (re)building it when
    /// missing or out of date, with the profile icon set. `None` when the
    /// volume cannot clone (never falls back to a full copy): the caller then
    /// launches the original bundle.
    pub fn prepare(
        base_dir: &Path,
        profile_id: &str,
        name: &str,
        color: &str,
        source_bundle: &Path,
    ) -> Option<PathBuf> {
        let _guard = LOCK.lock().ok()?;
        let dir = profile_bundle_dir(base_dir, profile_id);
        let file_name = clone_file_name(name, source_bundle.file_name()?.to_str()?);
        let clone = dir.join(&file_name);
        rename_other_clones(&dir, &clone);
        if !is_current(&clone, source_bundle) {
            let root = base_dir.join(BUNDLES_DIR_NAME);
            if !root.exists() {
                fs::create_dir_all(&root).ok()?;
                exclude_from_backups(&root);
            }
            fs::create_dir_all(&dir).ok()?;
            let tmp = dir.join(".building.app");
            let _ = fs::remove_dir_all(&tmp);
            if !clone_file(source_bundle, &tmp) {
                let _ = fs::remove_dir_all(&tmp);
                return None;
            }
            if clone.exists() {
                unregister(&clone);
                fs::remove_dir_all(&clone).ok()?;
            }
            fs::rename(&tmp, &clone).ok()?;
            let _ = fs::remove_file(dir.join(ICON_STAMP));
        }
        ensure_icon(&dir, &clone, color);
        Some(clone)
    }

    /// Profile renamed: moves the clone under its new name (the caller only
    /// calls `prepare` when the profile is not running), and removes any
    /// other leftover clone of the profile.
    fn rename_other_clones(dir: &Path, clone: &Path) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        let others: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "app") && p.as_path() != clone)
            .filter(|p| p.file_name().is_some_and(|n| n != ".building.app"))
            .collect();
        for old in others {
            unregister(&old);
            if clone.exists() || fs::rename(&old, clone).is_err() {
                let _ = fs::remove_dir_all(&old);
            }
        }
    }

    /// Redraws the icon of an existing clone (badge color change).
    pub fn refresh_icon(base_dir: &Path, profile_id: &str, color: &str) {
        let Ok(_guard) = LOCK.lock() else {
            return;
        };
        let dir = profile_bundle_dir(base_dir, profile_id);
        let Ok(entries) = fs::read_dir(&dir) else {
            return;
        };
        for clone in entries.flatten().map(|e| e.path()) {
            if clone.extension().is_some_and(|e| e == "app") && clone.is_dir() {
                ensure_icon(&dir, &clone, color);
            }
        }
    }

    /// Removes the profile's clone (profile deleted).
    pub fn remove(base_dir: &Path, profile_id: &str) {
        let Ok(_guard) = LOCK.lock() else {
            return;
        };
        let dir = profile_bundle_dir(base_dir, profile_id);
        if let Ok(entries) = fs::read_dir(&dir) {
            for path in entries.flatten().map(|e| e.path()) {
                if path.extension().is_some_and(|e| e == "app") {
                    unregister(&path);
                }
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// The clone matches the original when their `Info.plist` files (which
    /// carry the version) are identical. A Claude update of either side, or
    /// an interrupted build, makes them differ.
    ///
    /// A clone strictly newer than the original is kept: Claude updated
    /// itself in place, and rebuilding from the older original would undo
    /// the update, so Claude would ask for it again at every launch.
    fn is_current(clone: &Path, source: &Path) -> bool {
        let plist = |b: &Path| fs::read(b.join("Contents").join("Info.plist")).ok();
        match (plist(clone), plist(source)) {
            (Some(a), Some(b)) => a == b || super::is_newer_plist(&a, &b),
            _ => false,
        }
    }

    fn clone_file(src: &Path, dst: &Path) -> bool {
        let (Ok(src), Ok(dst)) = (
            CString::new(src.as_os_str().as_bytes()),
            CString::new(dst.as_os_str().as_bytes()),
        ) else {
            return false;
        };
        unsafe { libc::clonefile(src.as_ptr(), dst.as_ptr(), 0) == 0 }
    }

    fn ensure_icon(dir: &Path, clone: &Path, color: &str) {
        let stamp = dir.join(ICON_STAMP);
        let color = color.trim().to_ascii_uppercase();
        let current = fs::read_to_string(&stamp).is_ok_and(|s| s == color);
        if current && clone.join(ICON_FILE).exists() {
            return;
        }
        if set_icon(clone, &profile_icon_svg(&color)) {
            let _ = fs::write(&stamp, &color);
        }
    }

    /// Sets an SVG image as the Finder custom icon of `path`.
    fn set_icon(path: &Path, svg: &str) -> bool {
        autoreleasepool(|_| {
            let data = NSData::with_bytes(svg.as_bytes());
            let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
                return false;
            };
            let path = NSString::from_str(&path.to_string_lossy());
            NSWorkspace::sharedWorkspace().setIcon_forFile_options(
                Some(&image),
                &path,
                NSWorkspaceIconCreationOptions::empty(),
            )
        })
    }

    /// Forgets the clone in Launch Services before it is deleted, so it is
    /// never picked to open `claude://` links or documents.
    fn unregister(bundle: &Path) {
        // The helper apps get their own registration once they have run.
        let helpers = fs::read_dir(bundle.join("Contents").join("Frameworks"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "app"));
        for app in std::iter::once(bundle.to_path_buf()).chain(helpers) {
            run(Command::new(LSREGISTER).arg("-u").arg(app));
        }
    }

    /// Clones share their blocks with Claude.app on disk, but a backup would
    /// store each one in full.
    /// `tmutil` can take several seconds: it runs in the background.
    fn exclude_from_backups(path: &Path) {
        let path = path.to_path_buf();
        std::thread::spawn(move || {
            run(Command::new("/usr/bin/tmutil").arg("addexclusion").arg(path));
        });
    }

    fn run(cmd: &mut Command) {
        let _ = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_matches_presets_and_derived_tones() {
        let blue = brand_palette("#2563eb");
        assert_eq!(blue.back, "#1D4ED8");
        assert_eq!(blue.front, "#EFF6FF");
        // Same derivation as the frontend (`resolveBrandPalette`).
        let custom = brand_palette("#808080");
        assert_eq!(custom.back, "#5C5C5C");
        assert_eq!(custom.mid, "#CACACA");
        let dark = brand_palette("#101010");
        assert_eq!(dark.back, "#3B3B3B");
        assert_eq!(brand_palette("nope").bg, DEFAULT_BRAND_COLOR);
        assert_eq!(brand_palette("#abc").bg, "#AABBCC");
    }

    #[test]
    fn icon_svg_uses_profile_colors() {
        let svg = profile_icon_svg("#059669");
        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains(r##"fill="#059669""##));
        assert!(svg.contains(r##"fill="#ECFDF5""##));
        assert_eq!(svg.matches("<path").count(), 6);
    }

    fn plist(v: &str) -> Vec<u8> {
        format!(
            "<dict><key>CFBundleShortVersionString</key>\n\t<string>{v}</string></dict>"
        )
        .into_bytes()
    }

    #[test]
    fn newer_clone_is_kept_after_in_place_update() {
        assert!(is_newer_plist(&plist("1.10.0"), &plist("1.9.2")));
        assert!(!is_newer_plist(&plist("1.9.2"), &plist("1.10.0")));
        assert!(!is_newer_plist(&plist("1.9.2"), &plist("1.9.2")));
        assert!(!is_newer_plist(b"garbage", &plist("1.0.0")));
    }

    #[test]
    fn file_urls_are_decoded() {
        assert_eq!(
            file_url_path("file:///a/b%20c/Claude%20Perso.app/"),
            Some(PathBuf::from("/a/b c/Claude Perso.app/"))
        );
        assert_eq!(file_url_path("/no/scheme"), None);
    }

    #[test]
    fn clone_is_named_after_profile() {
        assert_eq!(clone_file_name("Perso", "Claude.app"), "Claude Perso.app");
        assert_eq!(clone_file_name("  a/b:c  ", "Claude.app"), "Claude a b c.app");
        assert_eq!(clone_file_name("claude pro", "Claude.app"), "claude pro.app");
        assert_eq!(clone_file_name("Claude", "Claude.app"), "Claude.app");
        assert_eq!(clone_file_name("..", "Claude.app"), "Claude.app");
        assert_eq!(clone_file_name("", "Claude.app"), "Claude.app");
    }

    #[test]
    fn bundle_dir_is_per_profile() {
        assert_eq!(
            profile_bundle_dir(Path::new("/base"), "perso"),
            Path::new("/base").join(BUNDLES_DIR_NAME).join("perso")
        );
    }
}
