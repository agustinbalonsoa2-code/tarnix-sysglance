pub const GLANCE: &[&str] = &[
    "     .------------.",
    "    /              \\",
    "   |    .------.    |",
    "   |   /  .--.  \\   |",
    "   |  |  | SG |  |  |",
    "   |   \\  '--'  /   |",
    "   |    '------'    |",
    "    \\              /",
    "     '------------'",
    "",
    "       SYSGLANCE",
];

pub const ORBIT: &[&str] = &[
    "        *****",
    "     **       **",
    "   **     /     **",
    "  *      /       *",
    " *    --O--       *",
    "  *    /         *",
    "   ** /        **",
    "     **       **",
    "        *****",
    "",
    "        ORBIT",
];

pub const TERMINAL: &[&str] = &[
    "   +----------------+",
    "   | o o o          |",
    "   +----------------+",
    "   |                |",
    "   |  >_            |",
    "   |                |",
    "   |   SYSGLANCE    |",
    "   |                |",
    "   +----------------+",
];

pub fn get(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "auto" => match crate::distro::family() {
            "arch" => Some(ORBIT),
            "debian" => Some(GLANCE),
            "rpm" => Some(TERMINAL),
            _ => Some(GLANCE),
        },
        "glance" => Some(GLANCE),
        "orbit" => Some(ORBIT),
        "terminal" => Some(TERMINAL),
        "none" => Some(&[]),
        _ => None,
    }
}

pub fn width(lines: &[&str]) -> usize {
    lines.iter().map(|line| line.len()).max().unwrap_or(0)
}

pub fn load_file(path: &std::path::Path) -> Result<Vec<String>, String> {
    use std::io::Read;

    let metadata = std::fs::metadata(path).map_err(|e| e.to_string())?;

    if !metadata.is_file() {
        return Err("Logo must be a regular file".into());
    }

    if metadata.len() > 4096 {
        return Err("Logo exceeds 4096 bytes".into());
    }

    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;

    let mut reader = file.take(4097);
    let mut content = String::new();

    reader
        .read_to_string(&mut content)
        .map_err(|e| e.to_string())?;

    if content.len() > 4096 {
        return Err("Logo exceeds 4096 bytes".into());
    }

    let mut lines = Vec::new();

    for line in content.lines() {
        if line.len() > 60 {
            return Err("Logo exceeds 60 columns".into());
        }

        if !line.bytes().all(|b| (32..=126).contains(&b)) {
            return Err("Logo must contain printable ASCII only".into());
        }

        lines.push(line.to_string());

        if lines.len() > 40 {
            return Err("Logo exceeds 40 rows".into());
        }
    }

    if lines.iter().all(|line| line.trim().is_empty()) {
        return Err("Logo is empty".into());
    }

    Ok(lines)
}
