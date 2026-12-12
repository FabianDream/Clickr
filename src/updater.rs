use std::path::{Path, PathBuf};

#[cfg(target_os = "windows")]
use std::ffi::c_void;
#[cfg(target_os = "windows")]
use std::ptr::{null, null_mut};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE, HWND};
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

#[cfg(target_os = "windows")]
use crate::ui::with_wide_null;

pub const GITHUB_REPO: &str = "FabianDream/Clickr";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(target_os = "windows")]
const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
#[cfg(target_os = "windows")]
const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
#[cfg(target_os = "windows")]
const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
#[cfg(target_os = "windows")]
const WINHTTP_OPTION_REDIRECT_POLICY: u32 = 88;
#[cfg(target_os = "windows")]
const WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS: u32 = 2;
#[cfg(target_os = "windows")]
const WINHTTP_QUERY_CONTENT_LENGTH: u32 = 5;
#[cfg(target_os = "windows")]
const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
#[cfg(target_os = "windows")]
const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    pub tag: String,
    pub version: String,
    pub download_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    Available(Box<UpdateInfo>),
    Downloading,
    UpToDate,
    Failed(String),
}

#[cfg(target_os = "windows")]
struct DynamicLib(HMODULE);

#[cfg(target_os = "windows")]
impl DynamicLib {
    unsafe fn load(dll_name: &str) -> Option<Self> {
        let h = with_wide_null(dll_name, |ptr| LoadLibraryW(ptr));
        if h.is_null() { None } else { Some(Self(h)) }
    }

    unsafe fn proc_addr(&self, name: &[u8]) -> Option<*const c_void> {
        GetProcAddress(self.0, name.as_ptr()).map(|f| f as *const c_void)
    }
}

#[cfg(target_os = "windows")]
impl Drop for DynamicLib {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                FreeLibrary(self.0);
            }
        }
    }
}

#[cfg(target_os = "windows")]
type FnWinHttpCloseHandle = unsafe extern "system" fn(*mut c_void) -> i32;
#[cfg(target_os = "windows")]
type FnWinHttpOpen = unsafe extern "system" fn(*const u16, u32, *const u16, *const u16, u32) -> *mut c_void;
#[cfg(target_os = "windows")]
type FnWinHttpConnect = unsafe extern "system" fn(*mut c_void, *const u16, u16, u32) -> *mut c_void;
#[cfg(target_os = "windows")]
type FnWinHttpOpenRequest = unsafe extern "system" fn(*mut c_void, *const u16, *const u16, *const u16, *const u16, *const *const u16, u32) -> *mut c_void;
#[cfg(target_os = "windows")]
type FnWinHttpSetOption = unsafe extern "system" fn(*const c_void, u32, *const c_void, u32) -> i32;
#[cfg(target_os = "windows")]
type FnWinHttpSendRequest = unsafe extern "system" fn(*mut c_void, *const u16, u32, *const c_void, u32, u32, usize) -> i32;
#[cfg(target_os = "windows")]
type FnWinHttpReceiveResponse = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
#[cfg(target_os = "windows")]
type FnWinHttpQueryHeaders = unsafe extern "system" fn(*mut c_void, u32, *const u16, *mut c_void, *mut u32, *mut u32) -> i32;
#[cfg(target_os = "windows")]
type FnWinHttpReadData = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut u32) -> i32;

#[cfg(target_os = "windows")]
struct WinHttpHandle {
    handle: *mut c_void,
    close_fn: FnWinHttpCloseHandle,
}

#[cfg(target_os = "windows")]
impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                (self.close_fn)(self.handle);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn parse_https_url(url: &str) -> Result<(&str, u16, &str), String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| "Only HTTPS URLs are supported".to_string())?;
    let (authority, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => {
            let port = p.parse::<u16>().map_err(|_| "Invalid port in URL".to_string())?;
            (h, port)
        }
        None => (authority, 443),
    };
    if host.is_empty() {
        return Err("Empty host in URL".to_string());
    }
    Ok((host, port, path))
}

/// Download contents of a URL over HTTPS using dynamically loaded native WinHTTP,
/// then unload `winhttp.dll` so network/TLS pages do not stay resident in RAM.
#[cfg(target_os = "windows")]
pub fn http_get(url: &str) -> Result<Vec<u8>, String> {
    let (host, port, path) = parse_https_url(url)?;

    unsafe {
        let lib = DynamicLib::load("winhttp.dll")
            .ok_or_else(|| "Failed to load Windows HTTP subsystem (winhttp.dll)".to_string())?;

        macro_rules! load_fn {
            ($name:literal, $ty:ty) => {{
                let ptr = lib
                    .proc_addr($name)
                    .ok_or_else(|| "Missing WinHTTP entry point".to_string())?;
                std::mem::transmute::<*const c_void, $ty>(ptr)
            }};
        }

        let p_open = load_fn!(b"WinHttpOpen\0", FnWinHttpOpen);
        let p_connect = load_fn!(b"WinHttpConnect\0", FnWinHttpConnect);
        let p_open_request = load_fn!(b"WinHttpOpenRequest\0", FnWinHttpOpenRequest);
        let p_set_option = load_fn!(b"WinHttpSetOption\0", FnWinHttpSetOption);
        let p_send_request = load_fn!(b"WinHttpSendRequest\0", FnWinHttpSendRequest);
        let p_receive_response = load_fn!(b"WinHttpReceiveResponse\0", FnWinHttpReceiveResponse);
        let p_query_headers = load_fn!(b"WinHttpQueryHeaders\0", FnWinHttpQueryHeaders);
        let p_read_data = load_fn!(b"WinHttpReadData\0", FnWinHttpReadData);
        let p_close = load_fn!(b"WinHttpCloseHandle\0", FnWinHttpCloseHandle);

        let h_session = with_wide_null("Clickr-AutoUpdater", |ua| {
            let h = p_open(ua, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0);
            if h.is_null() {
                p_open(ua, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, null(), null(), 0)
            } else {
                h
            }
        });
        if h_session.is_null() {
            return Err("Failed to initialize Windows HTTP session".to_string());
        }
        let _session_guard = WinHttpHandle { handle: h_session, close_fn: p_close };

        let h_connect = with_wide_null(host, |host_w| p_connect(h_session, host_w, port, 0));
        if h_connect.is_null() {
            return Err("Failed to establish connection to GitHub".to_string());
        }
        let _connect_guard = WinHttpHandle { handle: h_connect, close_fn: p_close };

        let h_request = with_wide_null("GET", |verb_w| {
            with_wide_null(path, |path_w| {
                p_open_request(
                    h_connect,
                    verb_w,
                    path_w,
                    null(),
                    null(),
                    null(),
                    WINHTTP_FLAG_SECURE,
                )
            })
        });
        if h_request.is_null() {
            return Err("Failed to create HTTP request".to_string());
        }
        let _request_guard = WinHttpHandle { handle: h_request, close_fn: p_close };

        // Allow cross-domain HTTPS redirects (github.com -> objects.githubusercontent.com)
        let redirect_policy = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        p_set_option(
            h_request,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &redirect_policy as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );

        let sent = with_wide_null("Accept: */*\r\n", |hdr_w| {
            p_send_request(h_request, hdr_w, u32::MAX, null(), 0, 0, 0)
        });
        if sent == 0 || p_receive_response(h_request, null_mut()) == 0 {
            return Err("Failed to communicate with GitHub".to_string());
        }

        let mut status_code: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        let mut index = 0u32;
        let query_res = p_query_headers(
            h_request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status_code as *mut u32 as *mut c_void,
            &mut status_len,
            &mut index,
        );
        if query_res != 0 && status_code != 200 {
            return Err(format!("GitHub returned HTTP status {}", status_code));
        }

        // Pre-allocate response buffer when Content-Length is available (avoids repeated Vec growth)
        let mut content_len: u32 = 0;
        let mut content_len_size = std::mem::size_of::<u32>() as u32;
        let mut len_index = 0u32;
        let has_len = p_query_headers(
            h_request,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut content_len as *mut u32 as *mut c_void,
            &mut content_len_size,
            &mut len_index,
        ) != 0;
        let initial_cap = if has_len {
            (content_len as usize).min(64 * 1024 * 1024)
        } else {
            0
        };

        let mut response = Vec::with_capacity(initial_cap);
        let mut buffer = [0u8; 16384];
        let mut bytes_read: u32 = 0;

        loop {
            let ok = p_read_data(
                h_request,
                buffer.as_mut_ptr() as *mut c_void,
                buffer.len() as u32,
                &mut bytes_read,
            );
            if ok == 0 {
                return Err("Failed while reading response from GitHub".to_string());
            }
            if bytes_read == 0 {
                break;
            }
            response.extend_from_slice(&buffer[..bytes_read as usize]);
        }

        Ok(response)
    }
}

/// Download contents of a URL over HTTPS on macOS/Linux using system `curl`,
/// avoiding any resident TLS/HTTP libraries in Clickr's own memory space.
#[cfg(not(target_os = "windows"))]
pub fn http_get(url: &str) -> Result<Vec<u8>, String> {
    if !url.starts_with("https://") {
        return Err("Only HTTPS URLs are supported".to_string());
    }
    #[cfg(target_os = "macos")]
    let curl_cmd = "/usr/bin/curl";
    #[cfg(not(target_os = "macos"))]
    let curl_cmd = "curl";

    let output = std::process::Command::new(curl_cmd)
        .args(["-fsSL", "--max-time", "30", "-A", "Clickr-AutoUpdater", url])
        .output()
        .map_err(|e| format!("Failed to invoke curl: {}", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = stderr.trim();
        if msg.is_empty() {
            return Err(format!("HTTP request failed ({})", output.status));
        }
        return Err(msg.to_string());
    }
    Ok(output.stdout)
}

/// Extract string value for a given key in flat/nested JSON without pulling in heavy parser crates.
pub fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let bytes = json.as_bytes();
    let key_bytes = key.as_bytes();
    let mut search_idx = 0;

    while let Some(rel_quote) = json[search_idx..].find('"') {
        let quote_start = search_idx + rel_quote;
        let key_start = quote_start + 1;
        let key_end = key_start + key_bytes.len();
        if key_end < bytes.len()
            && &bytes[key_start..key_end] == key_bytes
            && bytes[key_end] == b'"'
        {
            let after_key = key_end + 1;
            let trimmed_key_after = json[after_key..].trim_start();
            if let Some(after_colon) = trimmed_key_after.strip_prefix(':') {
                let trimmed = after_colon.trim_start();
                if let Some(str_content) = trimmed.strip_prefix('"') {
                    let mut result = String::new();
                    let mut escaped = false;
                    for c in str_content.chars() {
                        if escaped {
                            match c {
                                'n' => result.push('\n'),
                                'r' => result.push('\r'),
                                't' => result.push('\t'),
                                '\\' => result.push('\\'),
                                '"' => result.push('"'),
                                '/' => result.push('/'),
                                _ => {
                                    result.push('\\');
                                    result.push(c);
                                }
                            }
                            escaped = false;
                        } else if c == '\\' {
                            escaped = true;
                        } else if c == '"' {
                            return Some(result);
                        } else {
                            result.push(c);
                        }
                    }
                }
            }
        }
        search_idx = key_start;
    }
    None
}

fn find_ascii_case_insensitive(haystack: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    if needle.is_empty() || start + needle.len() > haystack.len() {
        return None;
    }
    haystack[start..]
        .windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle))
        .map(|rel| start + rel)
}

#[inline]
fn floor_char_boundary(s: &str, mut idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

#[inline]
fn ceil_char_boundary(s: &str, mut idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    while idx < s.len() && !s.is_char_boundary(idx) {
        idx += 1;
    }
    idx
}

/// Find the browser download URL for an asset matching target_name.
pub fn extract_asset_url(json: &str, target_name: &str) -> Option<String> {
    let needle_bytes = target_name.as_bytes();
    let mut scan = 0;

    // 1. Prefer an HTTPS `browser_download_url` whose URL directly contains the target asset name/extension.
    while let Some(rel) = json[scan..].find("browser_download_url") {
        let key_pos = scan + rel;
        let window_start = floor_char_boundary(json, key_pos.saturating_sub(1));
        let window_end = ceil_char_boundary(json, std::cmp::min(json.len(), key_pos + 512));
        if let Some(url) = extract_json_string(&json[window_start..window_end], "browser_download_url") {
            if url.starts_with("https://")
                && find_ascii_case_insensitive(url.as_bytes(), needle_bytes, 0).is_some()
            {
                return Some(url);
            }
        }
        scan = key_pos + "browser_download_url".len();
    }

    // 2. Fallback: find `target_name` and search forward within the same asset object before `browser_download_url`.
    let hay = json.as_bytes();
    let mut search_idx = 0;
    while let Some(abs_pos) = find_ascii_case_insensitive(hay, needle_bytes, search_idx) {
        let window_start = floor_char_boundary(json, abs_pos);
        let window_end = ceil_char_boundary(json, std::cmp::min(json.len(), abs_pos + 1500));
        let window = &json[window_start..window_end];
        if let Some(url) = extract_json_string(window, "browser_download_url") {
            if url.starts_with("https://") {
                return Some(url);
            }
        }
        search_idx = abs_pos + needle_bytes.len();
    }
    None
}

/// Parse release metadata for a specific platform asset name (with fallback extension).
pub fn parse_release_json_for_asset(json: &str, primary: &str, fallback: &str) -> Option<UpdateInfo> {
    let tag = extract_json_string(json, "tag_name")?;
    let version = tag.trim_start_matches(|c| c == 'v' || c == 'V').to_string();
    let download_url = extract_asset_url(json, primary)
        .or_else(|| extract_asset_url(json, fallback))?;

    Some(UpdateInfo {
        tag,
        version,
        download_url,
    })
}

/// Parse release metadata from GitHub API response for the current platform.
pub fn parse_release_json(json: &str) -> Option<UpdateInfo> {
    #[cfg(target_os = "macos")]
    {
        parse_release_json_for_asset(json, "Clickr.macos.zip", ".zip")
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        parse_release_json_for_asset(json, "Clickr.linux-x86_64", "linux")
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        parse_release_json_for_asset(json, "Clickr.linux-aarch64", "linux")
    }
    #[cfg(all(target_os = "linux", not(any(target_arch = "x86_64", target_arch = "aarch64"))))]
    {
        parse_release_json_for_asset(json, "Clickr.linux", "linux")
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        parse_release_json_for_asset(json, "Clickr.exe", ".exe")
    }
}

/// Parse version string into (major, minor, patch) components.
pub fn parse_version(tag: &str) -> Option<(u64, u64, u64)> {
    let tag = tag.trim().trim_start_matches(|c| c == 'v' || c == 'V');
    let mut parts = tag.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

/// Compare two versions semantically. Returns true if remote is strictly newer than current.
pub fn is_newer_version(remote_tag: &str, current_tag: &str) -> bool {
    match (parse_version(remote_tag), parse_version(current_tag)) {
        (Some(remote), Some(current)) => remote > current,
        _ => false,
    }
}

/// Check GitHub releases for the latest version.
pub fn check_for_updates() -> Result<Option<UpdateInfo>, String> {
    let url = format!("https://api.github.com/repos/{}/releases/latest", GITHUB_REPO);
    let bytes = http_get(&url)?;
    let json = String::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8 response: {}", e))?;

    let info = parse_release_json(&json)
        .ok_or_else(|| "Failed to parse release information from GitHub".to_string())?;

    if is_newer_version(&info.tag, CURRENT_VERSION) {
        Ok(Some(info))
    } else {
        Ok(None)
    }
}

/// Detect whether an executable path resides inside a macOS `.app/Contents/MacOS/<bin>` bundle.
pub fn enclosing_app_bundle(exe: &Path) -> Option<PathBuf> {
    let macos_dir = exe.parent()?;
    if macos_dir.file_name()? != "MacOS" {
        return None;
    }
    let contents_dir = macos_dir.parent()?;
    if contents_dir.file_name()? != "Contents" {
        return None;
    }
    let bundle_dir = contents_dir.parent()?;
    if bundle_dir.extension()? == "app" {
        Some(bundle_dir.to_path_buf())
    } else {
        None
    }
}

/// Verify that a byte slice begins with a valid 64-bit or universal (fat) Mach-O header magic.
pub fn is_valid_macho(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }
    let magic = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    matches!(
        magic,
        0xFEED_FACF // MH_MAGIC_64 (big-endian)
            | 0xCFFA_EDFE // MH_CIGAM_64 (little-endian x86_64/arm64)
            | 0xCAFE_BABE // FAT_MAGIC (universal)
            | 0xBEBA_FECA // FAT_CIGAM
            | 0xCAFE_BABF // FAT_MAGIC_64
            | 0xBFBA_FECA // FAT_CIGAM_64
    )
}

/// Verify that a byte slice begins with a valid ELF executable header (`\x7fELF`).
pub fn is_valid_elf(bytes: &[u8]) -> bool {
    bytes.get(0..4) == Some(b"\x7fELF")
}

fn old_exe_path(current_exe: &Path) -> PathBuf {
    let mut os = current_exe.as_os_str().to_os_string();
    os.push(".old");
    PathBuf::from(os)
}

/// Download latest release binary, staging next to the running executable when writable
/// (for an atomic same-volume swap) or falling back to the system temp directory.
#[cfg(target_os = "windows")]
pub fn download_update(url: &str) -> Result<PathBuf, String> {
    let bytes = http_get(url)?;
    if bytes.len() < 50_000 || bytes.get(0..2) != Some(b"MZ") {
        return Err("Downloaded binary appears invalid or incomplete".to_string());
    }

    if let Ok(current_exe) = std::env::current_exe() {
        if let Some(dir) = current_exe.parent() {
            let staged = dir.join(".clickr_update.tmp");
            if std::fs::write(&staged, &bytes).is_ok() {
                return Ok(staged);
            }
        }
    }

    let temp_file = std::env::temp_dir().join("clickr_update.exe");
    std::fs::write(&temp_file, &bytes)
        .map_err(|e| format!("Failed to write update binary to temporary storage: {}", e))?;

    Ok(temp_file)
}

/// Replace a target executable path in-place with `new_binary_path`, backing up to `<exe>.old`.
#[cfg(target_os = "windows")]
fn replace_exe_in_place(current_exe: &Path, new_binary_path: &Path) -> Result<(), String> {
    let old_exe = old_exe_path(current_exe);

    // Remove any leftover .old file from an earlier update
    let _ = std::fs::remove_file(&old_exe);

    // Windows allows renaming an active, running executable in-place
    std::fs::rename(current_exe, &old_exe)
        .map_err(|e| format!("Failed to move running executable to backup: {}", e))?;

    // Move or copy the new binary into the exact same path
    if std::fs::rename(new_binary_path, current_exe).is_err() {
        // Fallback for cross-device moves (e.g. Temp on C:, Clickr on D:)
        if let Err(copy_err) = std::fs::copy(new_binary_path, current_exe) {
            // Restore original executable if copy failed
            let _ = std::fs::rename(&old_exe, current_exe);
            return Err(format!("Failed to install new executable: {}", copy_err));
        }
        let _ = std::fs::remove_file(new_binary_path);
    }

    Ok(())
}

/// Perform in-place binary swap on Windows and relaunch the exact updated executable.
#[cfg(target_os = "windows")]
pub fn apply_update(new_binary_path: &Path) -> Result<(), String> {
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Failed to locate current executable path: {}", e))?;

    if let Err(e) = replace_exe_in_place(&current_exe, new_binary_path) {
        let _ = std::fs::remove_file(new_binary_path);
        return Err(e);
    }

    // Launch the newly replaced executable at the exact same path
    let mut cmd = std::process::Command::new(&current_exe);
    if let Some(dir) = current_exe.parent() {
        cmd.current_dir(dir);
    }
    let launched = cmd.spawn();
    if launched.is_err() {
        unsafe {
            type FnShellExecuteW = unsafe extern "system" fn(
                HWND, *const u16, *const u16, *const u16, *const u16, i32,
            ) -> isize;
            let shell_lib = DynamicLib::load("shell32.dll");
            let proc = shell_lib
                .as_ref()
                .and_then(|lib| lib.proc_addr(b"ShellExecuteW\0"));
            let res = if let Some(ptr) = proc {
                let shell_exec: FnShellExecuteW = std::mem::transmute(ptr);
                with_wide_null(&current_exe.to_string_lossy(), |exe_wide| {
                    with_wide_null("open", |op_wide| {
                        shell_exec(
                            std::ptr::null_mut(),
                            op_wide,
                            exe_wide,
                            std::ptr::null(),
                            std::ptr::null(),
                            SW_SHOWNORMAL,
                        )
                    })
                })
            } else {
                0
            };
            if res as usize <= 32 {
                return Err("Failed to restart Clickr after update".to_string());
            }
        }
    }

    Ok(())
}

/// Remove any leftover `.old` backup file from a previous update.
/// Retries briefly if the previous process is still releasing its file lock during relaunch.
#[cfg(target_os = "windows")]
pub fn cleanup_old_version() {
    if let Ok(current_exe) = std::env::current_exe() {
        let old_exe = old_exe_path(&current_exe);
        if old_exe.exists() {
            for attempt in 0..6 {
                if std::fs::remove_file(&old_exe).is_ok() || !old_exe.exists() {
                    break;
                }
                if attempt < 5 {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
        }
    }
}

/// Download latest macOS `.zip` release archive to temporary storage.
#[cfg(target_os = "macos")]
pub fn download_update(url: &str) -> Result<PathBuf, String> {
    let bytes = http_get(url)?;
    if bytes.len() < 30_000 || bytes.get(0..4) != Some(b"PK\x03\x04") {
        return Err("Downloaded macOS update archive appears invalid or incomplete".to_string());
    }
    let temp_zip = std::env::temp_dir().join("clickr_update.zip");
    std::fs::write(&temp_zip, &bytes)
        .map_err(|e| format!("Failed to write update archive to temporary storage: {}", e))?;
    Ok(temp_zip)
}

#[cfg(target_os = "macos")]
fn find_app_in_dir(dir: &Path) -> Option<PathBuf> {
    let direct = dir.join("Clickr.app");
    if direct.is_dir() {
        return Some(direct);
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.extension().and_then(|s| s.to_str()) == Some("app") {
                return Some(p);
            }
        }
    }
    None
}

/// Extract downloaded macOS update archive, verify Mach-O binary, swap `.app` bundle
/// (or standalone binary), and relaunch Clickr.
#[cfg(target_os = "macos")]
pub fn apply_update(zip_path: &Path) -> Result<(), String> {
    let stage_dir = std::env::temp_dir().join("clickr_update_stage");
    let _ = std::fs::remove_dir_all(&stage_dir);
    std::fs::create_dir_all(&stage_dir)
        .map_err(|e| format!("Failed to create update staging directory: {}", e))?;

    let extract_status = std::process::Command::new("/usr/bin/ditto")
        .arg("-x")
        .arg("-k")
        .arg(zip_path)
        .arg(&stage_dir)
        .status()
        .map_err(|e| format!("Failed to launch ditto for extraction: {}", e))?;

    if !extract_status.success() {
        let _ = std::fs::remove_dir_all(&stage_dir);
        let _ = std::fs::remove_file(zip_path);
        return Err("Failed to extract macOS update archive".to_string());
    }

    let staged_app = find_app_in_dir(&stage_dir).ok_or_else(|| {
        let _ = std::fs::remove_dir_all(&stage_dir);
        let _ = std::fs::remove_file(zip_path);
        "Update archive did not contain Clickr.app".to_string()
    })?;

    let staged_bin = staged_app.join("Contents").join("MacOS").join("Clickr");
    let bin_bytes = std::fs::read(&staged_bin).map_err(|e| {
        let _ = std::fs::remove_dir_all(&stage_dir);
        let _ = std::fs::remove_file(zip_path);
        format!("Failed to read extracted binary: {}", e)
    })?;

    if bin_bytes.len() < 30_000 || !is_valid_macho(&bin_bytes) {
        let _ = std::fs::remove_dir_all(&stage_dir);
        let _ = std::fs::remove_file(zip_path);
        return Err("Extracted macOS binary is invalid".to_string());
    }

    let current_exe = std::env::current_exe().map_err(|e| {
        let _ = std::fs::remove_dir_all(&stage_dir);
        let _ = std::fs::remove_file(zip_path);
        format!("Failed to locate current executable path: {}", e)
    })?;

    if let Some(current_bundle) = enclosing_app_bundle(&current_exe) {
        let old_bundle = old_exe_path(&current_bundle);
        let _ = std::fs::remove_dir_all(&old_bundle);

        std::fs::rename(&current_bundle, &old_bundle).map_err(|e| {
            let _ = std::fs::remove_dir_all(&stage_dir);
            let _ = std::fs::remove_file(zip_path);
            format!("Failed to move running app bundle to backup: {}", e)
        })?;

        if std::fs::rename(&staged_app, &current_bundle).is_err() {
            let copy_status = std::process::Command::new("/usr/bin/ditto")
                .arg(&staged_app)
                .arg(&current_bundle)
                .status();
            let copied = copy_status.map(|s| s.success()).unwrap_or(false);
            if !copied {
                let _ = std::fs::rename(&old_bundle, &current_bundle);
                let _ = std::fs::remove_dir_all(&stage_dir);
                let _ = std::fs::remove_file(zip_path);
                return Err("Failed to install updated Clickr.app".to_string());
            }
        }

        let _ = std::fs::remove_dir_all(&stage_dir);
        let _ = std::fs::remove_file(zip_path);

        // Ad-hoc signed builds get a new cdhash on every update, leaving a dead
        // "enabled" Accessibility entry in TCC. Reset it before relaunch so macOS
        // prompts cleanly for the new binary.
        if let Ok(sig) = std::process::Command::new("/usr/bin/codesign")
            .arg("-dv")
            .arg(&current_bundle)
            .output()
        {
            let stderr = String::from_utf8_lossy(&sig.stderr);
            if stderr.contains("Signature=adhoc") {
                let _ = std::process::Command::new("/usr/bin/tccutil")
                    .args(["reset", "Accessibility", "com.fabiandream.clickr"])
                    .status();
            }
        }

        let open_status = std::process::Command::new("/usr/bin/open")
            .arg("-n")
            .arg(&current_bundle)
            .status()
            .map_err(|e| format!("Failed to relaunch Clickr.app: {}", e))?;
        if !open_status.success() {
            return Err("Failed to restart Clickr.app after update".to_string());
        }
    } else {
        use std::os::unix::fs::PermissionsExt;
        let old_exe = old_exe_path(&current_exe);
        let _ = std::fs::remove_file(&old_exe);

        std::fs::rename(&current_exe, &old_exe).map_err(|e| {
            let _ = std::fs::remove_dir_all(&stage_dir);
            let _ = std::fs::remove_file(zip_path);
            format!("Failed to move running binary to backup: {}", e)
        })?;

        if std::fs::rename(&staged_bin, &current_exe).is_err() {
            if let Err(copy_err) = std::fs::copy(&staged_bin, &current_exe) {
                let _ = std::fs::rename(&old_exe, &current_exe);
                let _ = std::fs::remove_dir_all(&stage_dir);
                let _ = std::fs::remove_file(zip_path);
                return Err(format!("Failed to install new binary: {}", copy_err));
            }
        }
        if let Ok(meta) = std::fs::metadata(&current_exe) {
            let mut perms = meta.permissions();
            perms.set_mode(0o755);
            let _ = std::fs::set_permissions(&current_exe, perms);
        }

        let _ = std::fs::remove_dir_all(&stage_dir);
        let _ = std::fs::remove_file(zip_path);

        let mut cmd = std::process::Command::new(&current_exe);
        if let Some(dir) = current_exe.parent() {
            cmd.current_dir(dir);
        }
        cmd.spawn()
            .map_err(|e| format!("Failed to restart Clickr after update: {}", e))?;
    }

    Ok(())
}

/// Remove any leftover `.old` bundle or binary backup from a previous update.
#[cfg(target_os = "macos")]
pub fn cleanup_old_version() {
    if let Ok(current_exe) = std::env::current_exe() {
        if let Some(bundle) = enclosing_app_bundle(&current_exe) {
            let old_bundle = old_exe_path(&bundle);
            if old_bundle.exists() {
                let _ = std::fs::remove_dir_all(&old_bundle);
            }
        }
        let old_exe = old_exe_path(&current_exe);
        if old_exe.exists() {
            let _ = std::fs::remove_file(&old_exe);
        }
    }
}

#[cfg(target_os = "linux")]
pub fn download_update(url: &str) -> Result<PathBuf, String> {
    let bytes = http_get(url)?;
    if bytes.len() < 50_000 || !is_valid_elf(&bytes) {
        return Err("Downloaded Linux binary appears invalid or incomplete".to_string());
    }

    if let Ok(current_exe) = std::env::current_exe() {
        if let Some(dir) = current_exe.parent() {
            let staged = dir.join(".clickr_update.tmp");
            if std::fs::write(&staged, &bytes).is_ok() {
                return Ok(staged);
            }
        }
    }

    let temp_file = std::env::temp_dir().join("clickr_update_linux");
    std::fs::write(&temp_file, &bytes)
        .map_err(|e| format!("Failed to write update binary to temporary storage: {}", e))?;
    Ok(temp_file)
}

#[cfg(target_os = "linux")]
pub fn apply_update(new_binary_path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;

    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Failed to locate current executable path: {}", e))?;
    let old_exe = old_exe_path(&current_exe);
    let _ = std::fs::remove_file(&old_exe);

    std::fs::rename(&current_exe, &old_exe).map_err(|e| {
        let _ = std::fs::remove_file(new_binary_path);
        format!("Failed to move running binary to backup: {}", e)
    })?;

    if std::fs::rename(new_binary_path, &current_exe).is_err() {
        if let Err(copy_err) = std::fs::copy(new_binary_path, &current_exe) {
            let _ = std::fs::rename(&old_exe, &current_exe);
            let _ = std::fs::remove_file(new_binary_path);
            return Err(format!("Failed to install new binary: {}", copy_err));
        }
        let _ = std::fs::remove_file(new_binary_path);
    }

    if let Ok(meta) = std::fs::metadata(&current_exe) {
        let mut perms = meta.permissions();
        perms.set_mode(0o755);
        let _ = std::fs::set_permissions(&current_exe, perms);
    }

    let mut cmd = std::process::Command::new(&current_exe);
    if let Some(dir) = current_exe.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn()
        .map_err(|e| format!("Failed to restart Clickr after update: {}", e))?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn cleanup_old_version() {
    if let Ok(current_exe) = std::env::current_exe() {
        let old_exe = old_exe_path(&current_exe);
        if old_exe.exists() {
            let _ = std::fs::remove_file(&old_exe);
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub fn cleanup_old_version() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_version() {
        assert_eq!(parse_version("v1.1.4"), Some((1, 1, 4)));
        assert_eq!(parse_version("1.1.4"), Some((1, 1, 4)));
        assert_eq!(parse_version("v0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_version("v2.0"), Some((2, 0, 0)));
    }

    #[test]
    fn test_is_newer_version() {
        assert!(is_newer_version("v1.1.4", "v0.1.0"));
        assert!(is_newer_version("v1.2.0", "v1.1.4"));
        assert!(is_newer_version("1.1.5", "1.1.4"));
        assert!(!is_newer_version("v1.1.4", "v1.1.4"));
        assert!(!is_newer_version("v1.1.3", "v1.1.4"));
        assert!(!is_newer_version("v0.1.0", "v1.1.4"));
    }

    #[test]
    fn test_extract_json_string() {
        let json = r#"{"name": "test", "tag_name": "v1.2.3", "body": "Release line 1\nLine 2"}"#;
        assert_eq!(extract_json_string(json, "name").as_deref(), Some("test"));
        assert_eq!(extract_json_string(json, "tag_name").as_deref(), Some("v1.2.3"));
        assert_eq!(extract_json_string(json, "body").as_deref(), Some("Release line 1\nLine 2"));
    }

    #[test]
    fn test_extract_asset_url() {
        let json = r#"{"assets":[{"name":"Clickr.exe","browser_download_url":"https://github.com/FabianDream/Clickr/releases/download/v1.1.4/Clickr.exe"}]}"#;
        let url = extract_asset_url(json, "Clickr.exe");
        assert_eq!(
            url.as_deref(),
            Some("https://github.com/FabianDream/Clickr/releases/download/v1.1.4/Clickr.exe")
        );
    }

    #[test]
    fn test_extract_asset_url_multibyte_utf8_boundary() {
        // Place 4-byte emoji characters right across the 1500-byte window boundary to ensure no UTF-8 panic
        let emojis = "🚀".repeat(500);
        let json = format!(
            r#"{{"body":"{}","assets":[{{"name":"clickr.exe","browser_download_url":"https://github.com/FabianDream/Clickr/releases/download/v1.1.6/Clickr.exe"}}]}}"#,
            emojis
        );
        let url = extract_asset_url(&json, "Clickr.exe");
        assert_eq!(
            url.as_deref(),
            Some("https://github.com/FabianDream/Clickr/releases/download/v1.1.6/Clickr.exe")
        );
    }

    #[test]
    fn test_cleanup_old_version() {
        // Should not panic even if no old version exists
        cleanup_old_version();
    }

    #[test]
    fn test_parse_release_json_windows_and_macos() {
        let json = r#"{
            "tag_name": "v1.5.1",
            "assets": [
                {"name": "Clickr.exe", "browser_download_url": "https://github.com/FabianDream/Clickr/releases/download/v1.5.1/Clickr.exe"},
                {"name": "Clickr.macos.dmg", "browser_download_url": "https://github.com/FabianDream/Clickr/releases/download/v1.5.1/Clickr.macos.dmg"},
                {"name": "Clickr.macos.zip", "browser_download_url": "https://github.com/FabianDream/Clickr/releases/download/v1.5.1/Clickr.macos.zip"}
            ]
        }"#;
        let win = parse_release_json_for_asset(json, "Clickr.exe", ".exe").unwrap();
        assert_eq!(win.tag, "v1.5.1");
        assert_eq!(win.version, "1.5.1");
        assert!(win.download_url.ends_with("Clickr.exe"));

        let mac = parse_release_json_for_asset(json, "Clickr.macos.zip", ".zip").unwrap();
        assert_eq!(mac.tag, "v1.5.1");
        assert_eq!(mac.version, "1.5.1");
        assert!(mac.download_url.ends_with("Clickr.macos.zip"));

        // Verify fallback matching still finds .zip when exact name differs
        let mac_fallback = parse_release_json_for_asset(json, "Missing.zip", ".zip").unwrap();
        assert!(mac_fallback.download_url.ends_with("Clickr.macos.zip"));
    }

    #[test]
    fn test_parse_release_json_linux() {
        let json = r#"{
            "tag_name": "v1.5.1",
            "assets": [
                {"name": "Clickr.exe", "browser_download_url": "https://github.com/FabianDream/Clickr/releases/download/v1.5.1/Clickr.exe"},
                {"name": "Clickr.linux-x86_64", "browser_download_url": "https://github.com/FabianDream/Clickr/releases/download/v1.5.1/Clickr.linux-x86_64"},
                {"name": "Clickr.macos.dmg", "browser_download_url": "https://github.com/FabianDream/Clickr/releases/download/v1.5.1/Clickr.macos.dmg"},
                {"name": "Clickr.macos.zip", "browser_download_url": "https://github.com/FabianDream/Clickr/releases/download/v1.5.1/Clickr.macos.zip"}
            ]
        }"#;
        let lin = parse_release_json_for_asset(json, "Clickr.linux-x86_64", "linux").unwrap();
        assert_eq!(lin.tag, "v1.5.1");
        assert_eq!(lin.version, "1.5.1");
        assert!(lin.download_url.ends_with("Clickr.linux-x86_64"));

        let lin_fallback = parse_release_json_for_asset(json, "Clickr.linux-unknown", "linux").unwrap();
        assert!(lin_fallback.download_url.ends_with("Clickr.linux-x86_64"));
    }

    #[test]
    fn test_legacy_v1_1_7_updater_matches_windows_exe_first() {
        // Replicate the exact v1.0.0..v1.1.7 extract_asset_url logic, which sliced
        // [abs_pos - 1500 .. abs_pos + 1500] and picked the first `browser_download_url`.
        fn legacy_extract_asset_url(json: &str, target_name: &str) -> Option<String> {
            let lower_json = json.to_ascii_lowercase();
            let lower_target = target_name.to_ascii_lowercase();
            let mut search_idx = 0;
            while let Some(pos) = lower_json[search_idx..].find(&lower_target) {
                let abs_pos = search_idx + pos;
                let window_start = floor_char_boundary(json, abs_pos.saturating_sub(1500));
                let window_end = ceil_char_boundary(json, std::cmp::min(json.len(), abs_pos + 1500));
                let window = &json[window_start..window_end];
                if let Some(url) = extract_json_string(window, "browser_download_url") {
                    if url.starts_with("https://") {
                        return Some(url);
                    }
                }
                search_idx = abs_pos + lower_target.len();
            }
            None
        }

        // Realistic ~1400-byte GitHub asset metadata padding between `name` and `browser_download_url`
        let uploader_meta = format!(
            r#""label":"","uploader":{{"login":"github-actions[bot]","padding":"{}"}}"#,
            "x".repeat(1320)
        );
        let asset_obj = |name: &str| -> String {
            format!(
                r#"{{"name":"{name}",{meta},"browser_download_url":"https://github.com/FabianDream/Clickr/releases/download/v1.5.1/{name}"}}"#,
                name = name,
                meta = uploader_meta
            )
        };

        // GitHub sorts release assets alphabetically: Clickr.exe < Clickr.linux-x86_64 < Clickr.macos.dmg < Clickr.macos.zip
        let json = format!(
            r#"{{"tag_name":"v1.5.1","assets":[{},{},{},{}],"body":"Release notes"}}"#,
            asset_obj("Clickr.exe"),
            asset_obj("Clickr.linux-x86_64"),
            asset_obj("Clickr.macos.dmg"),
            asset_obj("Clickr.macos.zip"),
        );

        let url = legacy_extract_asset_url(&json, "Clickr.exe").unwrap();
        assert_eq!(
            url,
            "https://github.com/FabianDream/Clickr/releases/download/v1.5.1/Clickr.exe"
        );
    }

    #[test]
    fn test_is_valid_elf() {
        assert!(is_valid_elf(b"\x7fELF\x02\x01\x01\x00"));
        assert!(!is_valid_elf(b"MZ\x90\x00"));
        assert!(!is_valid_elf(&[0x7f, b'E']));
    }

    #[test]
    fn test_enclosing_app_bundle() {
        let app_exe = Path::new("/Applications/Clickr.app/Contents/MacOS/Clickr");
        assert_eq!(
            enclosing_app_bundle(app_exe).as_deref(),
            Some(Path::new("/Applications/Clickr.app"))
        );
        assert!(enclosing_app_bundle(Path::new("/usr/local/bin/clickr")).is_none());
    }

    #[test]
    fn test_is_valid_macho() {
        assert!(is_valid_macho(&[0xCF, 0xFA, 0xED, 0xFE, 0, 0])); // little-endian 64-bit Mach-O
        assert!(is_valid_macho(&[0xCA, 0xFE, 0xBA, 0xBE, 0, 0])); // universal fat binary
        assert!(!is_valid_macho(b"MZ\x90\x00"));
        assert!(!is_valid_macho(&[1, 2]));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn test_replace_exe_in_place_custom_path_and_name() {
        let test_dir = std::env::temp_dir().join("clickr_updater_replace_test");
        let _ = std::fs::remove_dir_all(&test_dir);
        std::fs::create_dir_all(&test_dir).unwrap();

        let custom_exe = test_dir.join("MyCustomClickr.exe");
        let staged = test_dir.join(".clickr_update.tmp");
        std::fs::write(&custom_exe, b"OLD_BINARY").unwrap();
        std::fs::write(&staged, b"NEW_BINARY").unwrap();

        replace_exe_in_place(&custom_exe, &staged).unwrap();

        assert_eq!(std::fs::read(&custom_exe).unwrap(), b"NEW_BINARY");
        assert_eq!(std::fs::read(old_exe_path(&custom_exe)).unwrap(), b"OLD_BINARY");
        assert!(!staged.exists());

        let _ = std::fs::remove_dir_all(&test_dir);
    }

    #[test]
    #[ignore = "Requires live network access and depends on latest remote GitHub release"]
    fn test_live_check_for_updates() {
        let update = check_for_updates().expect("GitHub update check query failed");
        assert!(update.is_none(), "Expected no update because local version is newer than remote");
    }
}
