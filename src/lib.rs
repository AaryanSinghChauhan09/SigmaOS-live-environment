//! live-environment — archiso/live-boot environment detection plus
//! backend dispatch for ISO-authoring tools.
//!
//! Reads `/proc/cmdline`, `/run/archiso/`, and `/etc/os-release` to
//! classify the running environment: live-booted media, copy-to-RAM,
//! persistence, available components, and COW backing device.
#![forbid(unsafe_code)]
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

/// Locate a backend binary on PATH or in sbin dirs.
pub fn find_backend(name: &str) -> Option<String> {
    let mut cands = vec![name.to_string()];
    for d in [
        "/usr/sbin",
        "/sbin",
        "/usr/bin",
        "/usr/local/sbin",
        "/usr/local/bin",
    ] {
        cands.push(format!("{d}/{name}"));
    }
    cands.into_iter().find(|c| PathBuf::from(c).exists())
}

/// Run backend with args.
pub fn run_backend(name: &str, args: &[OsString]) -> std::io::Result<Option<ExitStatus>> {
    match find_backend(name) {
        Some(b) => Ok(Some(Command::new(b).args(args).status()?)),
        None => Ok(None),
    }
}

// ---------- live-boot environment model ----------

/// Parsed kernel cmdline key=value pairs (flags get `"1"`).
pub fn parse_cmdline(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for tok in text.split_whitespace() {
        match tok.split_once('=') {
            Some((k, v)) => {
                map.insert(k.to_string(), v.to_string());
            }
            None => {
                map.insert(tok.to_string(), "1".to_string());
            }
        }
    }
    map
}

/// The detected live-boot environment.
#[derive(Debug, Default, Clone)]
pub struct LiveEnv {
    /// Booted from live media (archiso `boot=live`/`archisobasedir`,
    /// or generic live-boot `boot=live`/`live-media` markers).
    pub live_booted: bool,
    /// `copytoram`/`copytoram=1` — media copied to RAM at boot.
    pub copy_to_ram: bool,
    /// Persistence overlay requested (`persistence` or
    /// `persistence-label=`/`persistence-device=`).
    pub persistence: bool,
    /// `archisolabel`/`img_dev`/`img_loop` — boot device descriptors.
    pub boot_device: Option<String>,
    /// `cow_device`/`cow_spacesize` — COW backing details.
    pub cow_device: Option<String>,
    pub cow_space_size: Option<String>,
    /// ISO components listed in `/run/archiso/` or `components=`.
    pub components: Vec<String>,
    /// `toram` userspace flag seen in cmdline.
    pub toram_userspace: bool,
    /// `nopersistence` explicitly requested.
    pub no_persistence: bool,
}

fn read_to_string(p: &Path) -> Option<String> {
    std::fs::read_to_string(p).ok()
}

/// Detect the live environment from proc/sysfs state.
pub fn detect() -> LiveEnv {
    detect_from(
        read_to_string(Path::new("/proc/cmdline")).as_deref(),
        Path::new("/run/archiso"),
        read_to_string(Path::new("/etc/os-release")).as_deref(),
    )
}

/// Testable core: classify from cmdline text + archiso run dir.
pub fn detect_from(
    cmdline: Option<&str>,
    archiso_dir: &Path,
    _os_release: Option<&str>,
) -> LiveEnv {
    let mut env = LiveEnv::default();
    let kv = parse_cmdline(cmdline.unwrap_or(""));

    env.live_booted = kv.contains_key("boot")
        && matches!(
            kv.get("boot").map(String::as_str),
            Some("live") | Some("live-media")
        )
        || kv.contains_key("archisobasedir")
        || archiso_dir.is_dir();
    env.copy_to_ram = kv.contains_key("copytoram") || kv.contains_key("toram");
    env.toram_userspace = kv.contains_key("toram");
    env.persistence = kv.contains_key("persistence")
        || kv.contains_key("persistence-label")
        || kv.contains_key("persistence-device");
    env.no_persistence = kv.contains_key("nopersistence");
    env.boot_device = kv
        .get("archisolabel")
        .or_else(|| kv.get("img_dev"))
        .cloned();
    env.cow_device = kv.get("cow_device").cloned();
    env.cow_space_size = kv.get("cow_spacesize").cloned();

    // Components: archiso writes them under /run/archiso; also honor a
    // `components=a,b` cmdline list.
    if let Some(list) = kv.get("components") {
        env.components = list
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    if env.components.is_empty() {
        if let Ok(rd) = std::fs::read_dir(archiso_dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with("airootfs_") || name.contains("filesystem") {
                    // squashfs image names like airootfs.sfs / airootfs_x86_64.sfs
                    env.components.push(name);
                }
            }
        }
    }
    env.components.sort();
    env.components.dedup();
    env
}

/// Human-readable summary lines for `status` output.
pub fn summary(env: &LiveEnv) -> Vec<String> {
    let mut out = Vec::new();
    out.push(format!(
        "live_booted: {}",
        if env.live_booted { "yes" } else { "no" }
    ));
    if env.copy_to_ram {
        out.push("copy_to_ram: yes".to_string());
    }
    if env.persistence {
        out.push("persistence: yes".to_string());
    }
    if env.no_persistence {
        out.push("persistence: disabled (nopersistence)".to_string());
    }
    if let Some(d) = &env.boot_device {
        out.push(format!("boot_device: {d}"));
    }
    if let Some(d) = &env.cow_device {
        out.push(format!("cow_device: {d}"));
    }
    if !env.components.is_empty() {
        out.push(format!("components: {}", env.components.join(", ")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmdline_parses_kv_and_flags() {
        let kv = parse_cmdline("boot=live archisobasedir=arch copytoram quiet");
        assert_eq!(kv.get("boot").unwrap(), "live");
        assert_eq!(kv.get("quiet").unwrap(), "1");
        assert!(!kv.contains_key("missing"));
    }

    #[test]
    fn detect_live_boot() {
        let dir = std::env::temp_dir().join(format!("liveenv-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let env = detect_from(
            Some("boot=live archisolabel=SIGMAOS img_dev=/dev/sr0 copytoram"),
            &dir,
            None,
        );
        assert!(env.live_booted);
        assert!(env.copy_to_ram);
        assert_eq!(env.boot_device.as_deref(), Some("SIGMAOS"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn detect_installed_system() {
        let dir = std::env::temp_dir().join(format!("liveenv-none-{}", std::process::id()));
        let env = detect_from(Some("quiet splash"), &dir, None);
        assert!(!env.live_booted);
        assert!(!env.persistence);
    }

    #[test]
    fn persistence_and_components() {
        let dir = std::env::temp_dir().join(format!("liveenv-p-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("run")).ok();
        let env = detect_from(
            Some("boot=live persistence persistence-label=usb components=desktop,bluetooth"),
            &dir,
            None,
        );
        assert!(env.persistence);
        assert_eq!(env.components, vec!["bluetooth", "desktop"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
