use std::{env, fs, thread};

pub fn read_file(path: &str) -> String {
    fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_string()
}

pub fn os_name() -> String {
    crate::distro::property("PRETTY_NAME").unwrap_or_else(|| "Unknown Linux".into())
}

pub fn cpu_name() -> String {
    use std::io::{BufRead, BufReader};

    if let Ok(file) = fs::File::open("/proc/cpuinfo") {
        let reader = BufReader::new(file);

        for line in reader.lines().map_while(Result::ok) {
            if let Some((key, value)) = line.split_once(':') {
                if key.trim() == "model name" {
                    return value.trim().to_string();
                }
            }
        }
    }

    "Unknown CPU".into()
}

pub fn cpu_threads() -> String {
    thread::available_parallelism()
        .map(|n| n.to_string())
        .unwrap_or_else(|_| "Unknown".into())
}

pub fn memory() -> String {
    let info = read_file("/proc/meminfo");

    let get = |key: &str| -> Option<u64> {
        info.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name == key {
                value.split_whitespace().next()?.parse().ok()
            } else {
                None
            }
        })
    };

    match (get("MemTotal"), get("MemAvailable")) {
        (Some(total), Some(available)) => {
            let used = total.saturating_sub(available);
            let percent = if total > 0 {
                used as f64 / total as f64 * 100.0
            } else {
                0.0
            };

            format!(
                "{} MiB / {} MiB ({:.1}%)",
                used / 1024,
                total / 1024,
                percent
            )
        }
        _ => "Unknown".into(),
    }
}

pub fn uptime() -> String {
    let value = read_file("/proc/uptime");

    let Some(seconds) = value
        .split_whitespace()
        .next()
        .and_then(|v| v.split('.').next())
        .and_then(|v| v.parse::<u64>().ok())
    else {
        return "Unknown".into();
    };

    format!(
        "{}d {}h {}m",
        seconds / 86400,
        (seconds % 86400) / 3600,
        (seconds % 3600) / 60
    )
}

pub fn gpu() -> String {
    let mut devices = Vec::new();

    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();

            if name
                .strip_prefix("card")
                .and_then(|v| v.parse::<u32>().ok())
                .is_none()
            {
                continue;
            }

            let path = entry.path().join("device");

            let vendor = fs::read_to_string(path.join("vendor")).unwrap_or_default();

            let device = fs::read_to_string(path.join("device")).unwrap_or_default();

            let brand = match vendor.trim() {
                "0x8086" => "Intel",
                "0x1002" => "AMD",
                "0x10de" => "NVIDIA",
                _ => "Unknown vendor",
            };

            if !device.trim().is_empty() {
                devices.push(format!("{} ({})", brand, device.trim()));
            }
        }
    }

    devices.sort();
    devices.dedup();

    if devices.is_empty() {
        "Unknown GPU".into()
    } else {
        devices.join(", ")
    }
}

pub fn model() -> String {
    let vendor = read_file("/sys/class/dmi/id/sys_vendor");
    let product = read_file("/sys/class/dmi/id/product_name");

    let model = format!("{} {}", vendor, product);
    let model = model.trim();

    if model.is_empty() {
        "Unknown".into()
    } else {
        model.to_string()
    }
}

pub fn desktop() -> String {
    env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Unknown".into())
}

pub fn session() -> String {
    env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "Unknown".into())
}

pub fn terminal() -> String {
    env::var("TERM_PROGRAM")
        .or_else(|_| env::var("TERM"))
        .unwrap_or_else(|_| "Unknown".into())
}
