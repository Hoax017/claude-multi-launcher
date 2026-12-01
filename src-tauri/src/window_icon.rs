//! Marks each running Claude Desktop profile from outside the Claude process:
//! window, taskbar and tray icons in the profile's badge color, and the
//! profile name in the window title (taskbar label) and tray tooltip.
//!
//! Windows only: the launcher sends `WM_SETICON` and `WM_SETTEXT` to Claude's
//! top-level windows, and modifies Claude's tray icon with
//! `Shell_NotifyIconW(NIM_MODIFY)`. Nothing in Claude's files changes.
//! Window icons belong to the launcher process, so they stay valid only while
//! it runs: `restore_all` puts Claude's original icons and titles back on
//! exit. The shell keeps its own copy of tray icons: they stay as set until
//! Claude changes them or restarts (the original tray icon cannot be read back).
//! On macOS and Linux every entry point is a no-op.

/// Parses `#RRGGBB` into `(r, g, b)`.
pub fn parse_hex_color(raw: &str) -> Option<(u8, u8, u8)> {
    let hex = raw.trim().strip_prefix('#')?;
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(hex, 16).ok()?;
    Some(((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// HSL lightness and saturation in `0.0..=1.0` (same formulas as .NET `Color`).
fn lightness_saturation(r: u8, g: u8, b: u8) -> (f32, f32) {
    let max = r.max(g).max(b) as f32 / 255.0;
    let min = r.min(g).min(b) as f32 / 255.0;
    let l = (max + min) / 2.0;
    if max == min {
        return (l, 0.0);
    }
    let s = if l <= 0.5 {
        (max - min) / (max + min)
    } else {
        (max - min) / (2.0 - max - min)
    };
    (l, s)
}

/// Tints one RGBA pixel: keeps alpha and lightness, takes the hue from `target`.
/// Near-grey pixels (white or grey parts of the logo) are kept as they are.
pub fn tint_pixel(rgba: [u8; 4], target: (u8, u8, u8)) -> [u8; 4] {
    let [r, g, b, a] = rgba;
    if a == 0 {
        return rgba;
    }
    let (l, s) = lightness_saturation(r, g, b);
    if s < 0.15 {
        return rgba;
    }
    let (tl, _) = lightness_saturation(target.0, target.1, target.2);
    let k = l / tl.max(0.01);
    let scale = |c: u8| (c as f32 * k).clamp(0.0, 255.0) as u8;
    [scale(target.0), scale(target.1), scale(target.2), a]
}

#[cfg(windows)]
pub use imp::{apply_to_process, prune_closed_windows, restore_all};

#[cfg(not(windows))]
pub fn apply_to_process(_pid: u32, _profile_id: &str, _badge_color: &str, _profile_name: &str) {}
#[cfg(not(windows))]
pub fn prune_closed_windows() {}
#[cfg(not(windows))]
pub fn restore_all() {}

#[cfg(windows)]
mod imp {
    use std::collections::{HashMap, HashSet};
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};

    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        CreateBitmap, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDIBits,
        BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_TIP, NIM_MODIFY, NOTIFYICONDATAW,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateIconIndirect, DestroyIcon, EnumWindows, FindWindowExW, GetIconInfo, GetWindow,
        GetWindowTextW,
        GetWindowThreadProcessId, IsWindow, IsWindowVisible, PrivateExtractIconsW,
        SendMessageTimeoutW, GW_OWNER, HICON, HWND_MESSAGE, ICONINFO, ICON_BIG, ICON_SMALL,
        SMTO_ABORTIFHUNG, WM_GETICON, WM_SETICON, WM_SETTEXT,
    };

    use super::{parse_hex_color, tint_pixel};

    /// Handles are stored as `isize` so the state can live in a `static`.
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct IconPair {
        small: isize,
        big: isize,
    }

    #[derive(Default)]
    struct State {
        /// Tinted icons by `(claude.exe path, color)`. Never destroyed: few
        /// entries, and windows may still point at an old one.
        cache: HashMap<(PathBuf, String), IconPair>,
        /// Claude's original icons per window, put back by `restore_all`.
        originals: HashMap<isize, IconPair>,
        /// Claude's original window titles, put back by `restore_all`.
        original_titles: HashMap<isize, String>,
        /// Tray icon id found for each Electron tray host window.
        tray_ids: HashMap<isize, u32>,
        /// Windows given a per-profile AppUserModelID.
        aumid_windows: HashSet<isize>,
    }

    fn state() -> &'static Mutex<State> {
        static STATE: OnceLock<Mutex<State>> = OnceLock::new();
        STATE.get_or_init(Mutex::default)
    }

    const SMALL: i32 = 16;
    const BIG: i32 = 32;
    const TIMEOUT_MS: u32 = 500;
    /// Hidden window that owns the tray icons of an Electron app.
    const TRAY_HOST_CLASS: &str = "Electron_NotifyIconHostWindow";
    /// Electron numbers tray icons from 1 upward; Claude's is not always 1.
    const MAX_TRAY_ID: u32 = 32;

    /// Label shown in the window title (taskbar) and tray tooltip.
    fn label(profile_name: &str) -> String {
        format!("Claude - {profile_name}")
    }

    /// Sets the profile's tinted icon, title and AppUserModelID on every
    /// top-level window of `pid`, and its icon and tooltip on Claude's tray
    /// icon. Re-applies them when Claude resets them. Cheap when nothing changed.
    ///
    /// The AppUserModelID is what makes the taskbar label show the window
    /// title: under the Store app's own id, the taskbar shows "Claude". It also
    /// gives each profile its own taskbar button instead of one "Claude" group.
    pub fn apply_to_process(pid: u32, profile_id: &str, badge_color: &str, profile_name: &str) {
        let Some(color) = parse_hex_color(badge_color) else {
            return;
        };
        let windows = top_level_windows(pid);
        let tray_hosts = tray_host_windows(pid);
        if windows.is_empty() && tray_hosts.is_empty() {
            return;
        }
        let label = label(profile_name);
        let Some(exe) = process_image_path(pid) else {
            return;
        };
        let Ok(mut st) = state().lock() else {
            return;
        };
        let key = (exe.clone(), badge_color.to_lowercase());
        let icons = match st.cache.get(&key) {
            Some(icons) => *icons,
            None => {
                let (Some(small), Some(big)) =
                    (tinted_exe_icon(&exe, SMALL, color), tinted_exe_icon(&exe, BIG, color))
                else {
                    return;
                };
                let icons = IconPair { small: small as isize, big: big as isize };
                st.cache.insert(key, icons);
                icons
            }
        };
        let aumid = format!("ClaudeSwitcher.Profile.{profile_id}");
        for &hwnd in &windows {
            // Set on every pass (a cheap property write), so it comes back if
            // anything clears it.
            if aumid::set_window_aumid(hwnd, Some(&aumid)) {
                st.aumid_windows.insert(hwnd as isize);
            }
            let title = window_title(hwnd);
            if title != label {
                // First time, or Claude set a new title (page change): remember it.
                st.original_titles.insert(hwnd as isize, title);
                set_title(hwnd, &label);
            }
        }
        for hwnd in windows {
            let current = IconPair {
                small: get_icon(hwnd, ICON_SMALL),
                big: get_icon(hwnd, ICON_BIG),
            };
            if current == icons {
                continue;
            }
            let is_ours = st.cache.values().any(|c| *c == current);
            if !is_ours {
                // First time, or Claude set a new icon of its own: remember it.
                st.originals.insert(hwnd as isize, current);
            }
            set_icons(hwnd, icons);
        }
        let tip = tray_tip(&label);
        for host in tray_hosts {
            let key = host as isize;
            // The shell cannot tell us the current tray icon: set it every
            // time, so a reset by Claude is undone at the next pass.
            let cached = st.tray_ids.get(&key).copied();
            if cached.is_some_and(|id| modify_tray(host, id, icons.big, &tip)) {
                continue;
            }
            st.tray_ids.remove(&key);
            if let Some(id) = (0..=MAX_TRAY_ID).find(|id| modify_tray(host, *id, icons.big, &tip)) {
                st.tray_ids.insert(key, id);
            }
        }
    }

    fn window_title(hwnd: HWND) -> String {
        let mut buf = [0u16; 512];
        let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        String::from_utf16_lossy(&buf[..len.max(0) as usize])
    }

    fn set_title(hwnd: HWND, title: &str) {
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        send(hwnd, WM_SETTEXT, 0, wide.as_ptr() as isize);
    }

    fn tray_tip(label: &str) -> [u16; 128] {
        let mut tip = [0u16; 128];
        let text: Vec<u16> = label.encode_utf16().take(127).collect();
        tip[..text.len()].copy_from_slice(&text);
        tip
    }

    /// Updates the icon and tooltip of tray icon `id` owned by `host`.
    /// Returns false when `host` has no tray icon with this id.
    fn modify_tray(host: HWND, id: u32, icon: isize, tip: &[u16; 128]) -> bool {
        unsafe {
            let mut data: NOTIFYICONDATAW = std::mem::zeroed();
            data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            data.hWnd = host;
            data.uID = id;
            data.uFlags = NIF_ICON | NIF_TIP;
            data.hIcon = icon as HICON;
            data.szTip = *tip;
            Shell_NotifyIconW(NIM_MODIFY, &data) != 0
        }
    }

    /// Electron tray host windows of `pid` (top-level or message-only).
    fn tray_host_windows(pid: u32) -> Vec<HWND> {
        let class: Vec<u16> = TRAY_HOST_CLASS.encode_utf16().chain(std::iter::once(0)).collect();
        let mut found = Vec::new();
        for parent in [std::ptr::null_mut(), HWND_MESSAGE] {
            let mut after: HWND = std::ptr::null_mut();
            loop {
                after = unsafe { FindWindowExW(parent, after, class.as_ptr(), std::ptr::null()) };
                if after.is_null() {
                    break;
                }
                let mut window_pid = 0u32;
                unsafe { GetWindowThreadProcessId(after, &mut window_pid) };
                if window_pid == pid {
                    found.push(after);
                }
            }
        }
        found
    }

    /// Forgets windows that no longer exist.
    pub fn prune_closed_windows() {
        if let Ok(mut st) = state().lock() {
            let alive = |hwnd: &isize| unsafe { IsWindow(*hwnd as HWND) } != 0;
            st.originals.retain(|hwnd, _| alive(hwnd));
            st.original_titles.retain(|hwnd, _| alive(hwnd));
            st.tray_ids.retain(|hwnd, _| alive(hwnd));
            st.aumid_windows.retain(alive);
        }
    }

    /// Puts Claude's original icons back (call before the launcher exits).
    pub fn restore_all() {
        let Ok(mut st) = state().lock() else {
            return;
        };
        for (hwnd, original) in st.originals.drain() {
            let hwnd = hwnd as HWND;
            if unsafe { IsWindow(hwnd) } != 0 {
                set_icons(hwnd, original);
            }
        }
        for (hwnd, title) in st.original_titles.drain() {
            let hwnd = hwnd as HWND;
            if unsafe { IsWindow(hwnd) } != 0 {
                set_title(hwnd, &title);
            }
        }
        for hwnd in st.aumid_windows.drain() {
            let hwnd = hwnd as HWND;
            if unsafe { IsWindow(hwnd) } != 0 {
                aumid::set_window_aumid(hwnd, None);
            }
        }
    }

    /// Per-window `System.AppUserModel.ID` through the window property store.
    /// Raw COM: `windows-sys` has no interface wrappers.
    mod aumid {
        use std::ffi::c_void;

        use windows_sys::core::GUID;
        use windows_sys::Win32::Foundation::HWND;

        #[repr(C)]
        struct PropertyKey {
            fmtid: GUID,
            pid: u32,
        }

        /// Minimal PROPVARIANT: `VT_EMPTY` or `VT_LPWSTR`.
        #[repr(C)]
        struct PropVariant {
            vt: u16,
            reserved: [u16; 3],
            ptr: *const u16,
            pad: *const c_void,
        }

        #[repr(C)]
        struct IPropertyStoreVtbl {
            query_interface: usize,
            add_ref: usize,
            release: unsafe extern "system" fn(*mut c_void) -> u32,
            get_count: usize,
            get_at: usize,
            get_value: usize,
            set_value:
                unsafe extern "system" fn(*mut c_void, *const PropertyKey, *const PropVariant) -> i32,
            commit: unsafe extern "system" fn(*mut c_void) -> i32,
        }

        #[link(name = "shell32")]
        extern "system" {
            fn SHGetPropertyStoreForWindow(hwnd: HWND, riid: *const GUID, ppv: *mut *mut c_void) -> i32;
        }
        #[link(name = "ole32")]
        extern "system" {
            fn CoInitializeEx(reserved: *const c_void, coinit: u32) -> i32;
            fn CoUninitialize();
        }

        const IID_IPROPERTYSTORE: GUID = GUID::from_u128(0x886d8eeb_8cf2_4446_8d02_cdba1dbdcf99);
        const PKEY_APPUSERMODEL_ID: PropertyKey = PropertyKey {
            fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
            pid: 5,
        };
        const VT_EMPTY: u16 = 0;
        const VT_LPWSTR: u16 = 31;
        const COINIT_APARTMENTTHREADED: u32 = 0x2;

        /// Sets (`Some`) or clears (`None`) the window's AppUserModelID.
        pub fn set_window_aumid(hwnd: HWND, aumid: Option<&str>) -> bool {
            try_set_window_aumid(hwnd, aumid).is_ok()
        }

        /// Same as `set_window_aumid`, with the failing step and HRESULT.
        pub fn try_set_window_aumid(hwnd: HWND, aumid: Option<&str>) -> Result<(), String> {
            let wide: Option<Vec<u16>> =
                aumid.map(|s| s.encode_utf16().chain(std::iter::once(0)).collect());
            let value = PropVariant {
                vt: if wide.is_some() { VT_LPWSTR } else { VT_EMPTY },
                reserved: [0; 3],
                ptr: wide.as_ref().map_or(std::ptr::null(), |w| w.as_ptr()),
                pad: std::ptr::null(),
            };
            unsafe {
                // S_OK or S_FALSE: this call owns one init and must undo it.
                let init = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED);
                let mut store: *mut c_void = std::ptr::null_mut();
                let hr = SHGetPropertyStoreForWindow(hwnd, &IID_IPROPERTYSTORE, &mut store);
                let result = if hr < 0 || store.is_null() {
                    Err(format!("SHGetPropertyStoreForWindow 0x{hr:08X} (CoInitializeEx 0x{init:08X})"))
                } else {
                    let vtbl = &**(store as *mut *const IPropertyStoreVtbl);
                    let hr = (vtbl.set_value)(store, &PKEY_APPUSERMODEL_ID, &value);
                    let result = if hr < 0 {
                        Err(format!("SetValue 0x{hr:08X}"))
                    } else {
                        let hr = (vtbl.commit)(store);
                        if hr < 0 { Err(format!("Commit 0x{hr:08X}")) } else { Ok(()) }
                    };
                    (vtbl.release)(store);
                    result
                };
                if init >= 0 {
                    CoUninitialize();
                }
                result
            }
        }
    }

    fn send(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
        let mut result: usize = 0;
        unsafe {
            SendMessageTimeoutW(hwnd, msg, wparam, lparam, SMTO_ABORTIFHUNG, TIMEOUT_MS, &mut result);
        }
        result as isize
    }

    fn get_icon(hwnd: HWND, which: u32) -> isize {
        send(hwnd, WM_GETICON, which as usize, 0)
    }

    fn set_icons(hwnd: HWND, icons: IconPair) {
        send(hwnd, WM_SETICON, ICON_SMALL as usize, icons.small);
        send(hwnd, WM_SETICON, ICON_BIG as usize, icons.big);
    }

    /// Visible, unowned top-level windows of `pid` (the ones in the taskbar).
    fn top_level_windows(pid: u32) -> Vec<HWND> {
        struct Ctx {
            pid: u32,
            found: Vec<HWND>,
        }
        unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> i32 {
            let ctx = &mut *(lparam as *mut Ctx);
            let mut window_pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut window_pid);
            if window_pid == ctx.pid
                && IsWindowVisible(hwnd) != 0
                && GetWindow(hwnd, GW_OWNER).is_null()
            {
                ctx.found.push(hwnd);
            }
            1
        }
        let mut ctx = Ctx { pid, found: Vec::new() };
        unsafe {
            EnumWindows(Some(cb), (&mut ctx as *mut Ctx) as LPARAM);
        }
        ctx.found
    }

    fn process_image_path(pid: u32) -> Option<PathBuf> {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return None;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len);
            CloseHandle(handle);
            (ok != 0).then(|| PathBuf::from(String::from_utf16_lossy(&buf[..len as usize])))
        }
    }

    /// Extracts the first icon of `exe` at `size` px and returns a tinted copy.
    fn tinted_exe_icon(exe: &std::path::Path, size: i32, color: (u8, u8, u8)) -> Option<HICON> {
        let wide: Vec<u16> = exe
            .as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut source: HICON = std::ptr::null_mut();
        let mut id = 0u32;
        let n = unsafe { PrivateExtractIconsW(wide.as_ptr(), 0, size, size, &mut source, &mut id, 1, 0) };
        if n == 0 || n == u32::MAX || source.is_null() {
            return None;
        }
        let pixels = read_icon_pixels(source, size);
        unsafe { DestroyIcon(source) };
        let mut pixels = pixels?;
        for px in pixels.chunks_exact_mut(4) {
            // GDI order is BGRA.
            let [b, g, r, a] = [px[0], px[1], px[2], px[3]];
            let [r, g, b, a] = tint_pixel([r, g, b, a], color);
            px.copy_from_slice(&[b, g, r, a]);
        }
        create_icon(&pixels, size)
    }

    fn bitmap_info(size: i32) -> BITMAPINFO {
        let mut bmi: BITMAPINFO = unsafe { std::mem::zeroed() };
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size, // top-down
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..unsafe { std::mem::zeroed() }
        };
        bmi
    }

    /// Top-down BGRA pixels of an icon's color bitmap.
    fn read_icon_pixels(icon: HICON, size: i32) -> Option<Vec<u8>> {
        unsafe {
            let mut info: ICONINFO = std::mem::zeroed();
            if GetIconInfo(icon, &mut info) == 0 {
                return None;
            }
            let mut pixels = vec![0u8; (size * size * 4) as usize];
            let mut bmi = bitmap_info(size);
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let lines = if info.hbmColor.is_null() {
                0
            } else {
                GetDIBits(dc, info.hbmColor, 0, size as u32, pixels.as_mut_ptr().cast(), &mut bmi, DIB_RGB_COLORS)
            };
            DeleteDC(dc);
            if !info.hbmColor.is_null() {
                DeleteObject(info.hbmColor);
            }
            if !info.hbmMask.is_null() {
                DeleteObject(info.hbmMask);
            }
            if lines == 0 {
                return None;
            }
            // Old icons without alpha: treat every pixel as opaque.
            if pixels.chunks_exact(4).all(|p| p[3] == 0) {
                pixels.chunks_exact_mut(4).for_each(|p| p[3] = 255);
            }
            Some(pixels)
        }
    }

    fn create_icon(bgra: &[u8], size: i32) -> Option<HICON> {
        unsafe {
            let bmi = bitmap_info(size);
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let color = CreateDIBSection(std::ptr::null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if color.is_null() || bits.is_null() {
                return None;
            }
            std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits.cast::<u8>(), bgra.len());
            // Empty AND mask: the alpha channel of the color bitmap is used.
            let mask_stride = ((size + 15) / 16 * 2) as usize;
            let mask_bits = vec![0u8; mask_stride * size as usize];
            let mask = CreateBitmap(size, size, 1, 1, mask_bits.as_ptr().cast());
            let info = ICONINFO {
                fIcon: 1,
                xHotspot: 0,
                yHotspot: 0,
                hbmMask: mask,
                hbmColor: color,
            };
            let icon = CreateIconIndirect(&info);
            DeleteObject(color);
            if !mask.is_null() {
                DeleteObject(mask);
            }
            (!icon.is_null()).then_some(icon)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_colors() {
        assert_eq!(parse_hex_color("#2E86FF"), Some((0x2e, 0x86, 0xff)));
        assert_eq!(parse_hex_color(" #00ff00 "), Some((0, 255, 0)));
        assert_eq!(parse_hex_color("2E86FF"), None);
        assert_eq!(parse_hex_color("#2E86F"), None);
        assert_eq!(parse_hex_color("#GG0000"), None);
    }

    #[test]
    fn tint_keeps_transparent_and_grey_pixels() {
        let blue = (0x2e, 0x86, 0xff);
        assert_eq!(tint_pixel([200, 100, 50, 0], blue), [200, 100, 50, 0]);
        assert_eq!(tint_pixel([255, 255, 255, 255], blue), [255, 255, 255, 255]);
        assert_eq!(tint_pixel([128, 128, 128, 90], blue), [128, 128, 128, 90]);
    }

    #[test]
    fn tint_moves_colored_pixels_to_target_hue() {
        let blue = (0x2e, 0x86, 0xff);
        let claude_orange = [0xd9, 0x77, 0x57, 200];
        let [r, g, b, a] = tint_pixel(claude_orange, blue);
        assert_eq!(a, 200);
        assert!(b > r && b > g, "expected a blue pixel, got {r},{g},{b}");
    }
}
