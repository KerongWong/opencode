//! Directory identity for the workspace registry (REG-02).
//!
//! A registry row is keyed by the normalized local directory string, never by project or
//! repository identity. Normalization is deliberately syntactic: no filesystem lookups, symlink
//! resolution, Windows 8.3 expansion, or case folding (POSIX paths stay case-sensitive). Because
//! normalization is syntactic, symlink aliases, Windows 8.3 short names, and case-insensitive
//! filesystem aliases may produce two separate rows; they are documented known limitations and are
//! not silently merged (REG-02).

/// Directory-normalization platform rules.
///
/// REG-02 identity is platform dependent, so the platform must describe the active server/host
/// filesystem rather than the client build target. Hosts are expected to supply the active
/// platform through `WorkspaceRegistryHost::host_platform`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HostPlatform {
    Win32,
    Darwin,
    Linux,
}

impl HostPlatform {
    /// Compile-target fallback used by the desktop host adapter while no per-server platform
    /// source is wired.
    ///
    /// Known Phase 1 limitation (open follow-up for later host wiring): a `wasm32` browser build
    /// falls back to `Linux`, and a native client talking to a remote server on another OS uses
    /// the client target. That can reject or misclassify remote directories until the host
    /// provides the active server's platform (server-reported capability or explicit
    /// configuration) instead of calling this function.
    pub fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Win32
        } else if cfg!(target_os = "macos") {
            Self::Darwin
        } else {
            Self::Linux
        }
    }
}

/// Normalizes a directory spelling for display and persistence. Invalid input never invents a
/// root: an empty or whitespace-only string normalizes to the empty string. `trim` is used only
/// for that emptiness check; whitespace inside a non-empty path is significant (POSIX permits
/// leading/trailing spaces in directory names) and must never be stripped from the identity.
pub fn normalize_directory(raw: &str, platform: HostPlatform) -> String {
    if raw.trim().is_empty() || raw.contains('\0') {
        return String::new();
    }
    match platform {
        HostPlatform::Win32 => normalize_win32(raw),
        HostPlatform::Darwin | HostPlatform::Linux => normalize_posix(raw),
    }
}

/// The stable identity of a registry row. It is the normalized directory string; server spelling
/// adoption may change an entry's stored `directory` but never this key.
pub fn directory_key(raw: &str, platform: HostPlatform) -> String {
    normalize_directory(raw, platform)
}

/// Whether `raw` names an absolute directory the registry may store. Relative paths, empty or
/// whitespace-only strings, and malformed roots are silently rejected by callers.
pub fn registrable(raw: &str, platform: HostPlatform) -> bool {
    if raw.trim().is_empty() || raw.contains('\0') {
        return false;
    }
    match platform {
        HostPlatform::Win32 => {
            let folded = raw.replace('\\', "/");
            let bytes = folded.as_bytes();
            let drive_absolute = bytes.len() >= 2
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && (bytes.len() == 2 || bytes[2] == b'/');
            if drive_absolute {
                return true;
            }
            let Some(rest) = folded.strip_prefix("//") else {
                return false;
            };
            let mut parts = rest.split('/').filter(|part| !part.is_empty());
            let Some(server) = parts.next() else {
                return false;
            };
            let Some(share) = parts.next() else {
                return false;
            };
            // Win32 device/extended namespaces (`\\?\...`, `\\.\...`) and pseudo UNCs with a
            // drive or stream in place of a server/share are malformed roots, not shares.
            let malformed = matches!(server, "?" | ".") || server.contains(':')
                || matches!(share, "?" | ".") || share.contains(':');
            !malformed
        }
        HostPlatform::Darwin | HostPlatform::Linux => raw.starts_with('/'),
    }
}

/// Stable non-empty default title for a normalized directory: its last segment, a Windows drive
/// root (`C:`), a POSIX root (`/`), or a UNC share's last segment.
pub fn default_title(directory: &str) -> String {
    if directory.trim().is_empty() {
        return String::new();
    }
    if directory.starts_with("//") {
        return directory
            .trim_start_matches('/')
            .split('/')
            .rfind(|part| !part.is_empty())
            .map_or_else(|| "/".to_owned(), str::to_owned);
    }
    let bytes = directory.as_bytes();
    if bytes.len() >= 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes.len() == 2 || (bytes.len() == 3 && bytes[2] == b'/'))
    {
        return directory[..2].to_owned();
    }
    if directory == "/" {
        return "/".to_owned();
    }
    directory
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|part| !part.is_empty())
        .unwrap_or(directory)
        .to_owned()
}

fn normalize_posix(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut previous_slash = false;
    for ch in input.chars() {
        if ch == '/' {
            if !previous_slash {
                out.push('/');
            }
            previous_slash = true;
        } else {
            out.push(ch);
            previous_slash = false;
        }
    }
    if out.len() > 1 {
        while out.len() > 1 && out.ends_with('/') {
            out.pop();
        }
        if out == "//" {
            out.truncate(1);
        }
    }
    out
}

fn normalize_win32(input: &str) -> String {
    let folded: String = input.chars().map(|ch| if ch == '\\' { '/' } else { ch }).collect();
    let unc = folded.starts_with("//");
    let core_input = if unc {
        folded.trim_start_matches('/')
    } else {
        folded.as_str()
    };
    let core = collapse_slashes(core_input);
    let mut out = if unc { format!("//{core}") } else { core };
    if !unc {
        let bytes = out.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            let upper = (bytes[0] as char).to_ascii_uppercase();
            out.replace_range(0..1, &upper.to_string());
        }
    }
    if unc {
        while out.len() > 2 && out.ends_with('/') {
            out.pop();
        }
        return out;
    }
    if out.len() > 1 && out.ends_with('/') {
        let is_drive_root = out.len() == 3
            && out.as_bytes()[0].is_ascii_alphabetic()
            && out.as_bytes()[1] == b':'
            && out.as_bytes()[2] == b'/';
        if !is_drive_root {
            while out.len() > 1 && out.ends_with('/') {
                out.pop();
            }
        }
    }
    let bytes = out.as_bytes();
    if bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        out.push('/');
    }
    out
}

fn collapse_slashes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut previous_slash = false;
    for ch in input.chars() {
        if ch == '/' {
            if !previous_slash {
                out.push('/');
            }
            previous_slash = true;
        } else {
            out.push(ch);
            previous_slash = false;
        }
    }
    out
}
