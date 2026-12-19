use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

pub fn release() -> &'static str {
    static CACHE: OnceLock<String> = OnceLock::new();

    CACHE
        .get_or_init(|| {
            fs::read_to_string("/etc/os-release")
                .or_else(|_| fs::read_to_string("/usr/lib/os-release"))
                .unwrap_or_default()
        })
        .as_str()
}

pub fn property(key: &str) -> Option<String> {
    release().lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;

        if name == key {
            Some(value.trim().trim_matches('"').to_string())
        } else {
            None
        }
    })
}

pub fn family() -> &'static str {
    let id = property("ID").unwrap_or_default();
    let like = property("ID_LIKE").unwrap_or_default();

    let names = format!("{} {}", id, like).to_lowercase();

    for name in names.split_whitespace() {
        match name {
            "arch" | "manjaro" | "endeavouros" | "tarnix" => {
                return "arch";
            }
            "debian" | "ubuntu" | "linuxmint" | "pop" => {
                return "debian";
            }
            "fedora" | "rhel" | "centos" | "rocky" | "almalinux" => {
                return "rpm";
            }
            "suse" | "opensuse" | "opensuse-tumbleweed" | "opensuse-leap" => {
                return "rpm";
            }
            "alpine" => return "alpine",
            "void" => return "void",
            "gentoo" => return "gentoo",
            _ => {}
        }
    }

    "unknown"
}

fn pacman() -> Option<usize> {
    let entries = fs::read_dir("/var/lib/pacman/local").ok()?;

    Some(
        entries
            .flatten()
            .filter(|e| e.path().join("desc").is_file())
            .count(),
    )
}

fn dpkg() -> Option<usize> {
    let data = fs::read_to_string("/var/lib/dpkg/status").ok()?;

    Some(
        data.lines()
            .filter(|line| {
                line.strip_prefix("Status:")
                    .map(|v| v.trim().ends_with(" ok installed"))
                    .unwrap_or(false)
            })
            .count(),
    )
}

fn apk() -> Option<usize> {
    let data = fs::read_to_string("/lib/apk/db/installed").ok()?;

    Some(data.lines().filter(|line| line.starts_with("P:")).count())
}

fn rpm() -> Option<usize> {
    let output = Command::new("rpm").arg("-qa").output().ok()?;

    if !output.status.success() {
        return None;
    }

    Some(
        output
            .stdout
            .split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
            .count(),
    )
}

fn xbps() -> Option<usize> {
    let output = Command::new("xbps-query").arg("-l").output().ok()?;

    if !output.status.success() {
        return None;
    }

    Some(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|line| line.starts_with("ii "))
            .count(),
    )
}

fn gentoo() -> Option<usize> {
    let categories = fs::read_dir("/var/db/pkg").ok()?;
    let mut count = 0;

    for category in categories.flatten() {
        if let Ok(packages) = fs::read_dir(category.path()) {
            count += packages
                .flatten()
                .filter(|pkg| pkg.path().join("CONTENTS").is_file())
                .count();
        }
    }

    Some(count)
}

pub fn packages() -> String {
    let (count, manager) = match family() {
        "arch" => (pacman(), "pacman"),
        "debian" => (dpkg(), "dpkg"),
        "rpm" => (rpm(), "rpm"),
        "alpine" => (apk(), "apk"),
        "void" => (xbps(), "xbps"),
        "gentoo" => (gentoo(), "portage"),

        _ => {
            if Path::new("/var/lib/pacman/local").is_dir() {
                (pacman(), "pacman")
            } else if Path::new("/var/lib/dpkg/status").is_file() {
                (dpkg(), "dpkg")
            } else if Path::new("/lib/apk/db/installed").is_file() {
                (apk(), "apk")
            } else {
                (None, "unknown")
            }
        }
    };

    match count {
        Some(value) => format!("{} ({})", value, manager),
        None => "Unavailable".into(),
    }
}
