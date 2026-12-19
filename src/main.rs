mod config;
mod distro;
mod logo;
mod system;

use std::env;
use std::fmt::Write as FmtWrite;
use std::io::Write as IoWrite;
use std::io::{self, IsTerminal};
use std::time::Instant;

fn clean(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_control()).collect()
}

fn main() {
    let started = Instant::now();
    let mut benchmark = false;
    let args: Vec<String> = env::args().collect();

    let settings = match config::load() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Config error: {}", clean(&error));
            std::process::exit(1);
        }
    };

    let mut logo_name = settings.logo;
    let mut logo_file = settings.logo_file;
    let mut theme_name = settings.theme;

    let mut use_color =
        settings.color && io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();

    let mut i = 1;

    while i < args.len() {
        match args[i].as_str() {
            "--version" => {
                println!("SysGlance {}", env!("CARGO_PKG_VERSION"));
                return;
            }

            "--help" => {
                println!("SysGlance - System Overview");
                println!("Usage: sysglance [OPTIONS]");
                println!("  --version   Show version");
                println!("  --no-color  Disable colors");
                println!("  --no-logo   Disable logo");
                println!("  --logo NAME Select logo");
                println!("              auto, glance, orbit, terminal, none");
                println!("  --logo-file PATH Load custom ASCII logo");
                println!("  --theme NAME Select theme");
                println!("  --benchmark Measure execution time");
                println!("  --help      Show help");
                return;
            }

            "--benchmark" => benchmark = true,
            "--no-color" => use_color = false,
            "--no-logo" => {
                logo_name = "none".into();
                logo_file = None;
            }

            "--theme" => {
                i += 1;

                if let Some(value) = args.get(i) {
                    theme_name = value.clone();
                } else {
                    eprintln!("Error: missing theme name");
                    std::process::exit(2);
                }
            }

            "--logo-file" => {
                i += 1;

                if let Some(value) = args.get(i) {
                    logo_file = Some(std::path::PathBuf::from(value));
                } else {
                    eprintln!("Error: missing logo file");
                    std::process::exit(2);
                }
            }

            "--logo" => {
                logo_file = None;
                i += 1;

                if let Some(value) = args.get(i) {
                    logo_name = value.clone();
                } else {
                    eprintln!("Error: missing logo name");
                    std::process::exit(2);
                }
            }

            value => {
                eprintln!("Unknown option: {}", clean(value));
                std::process::exit(2);
            }
        }

        i += 1;
    }

    let owned_logo;

    let art: Vec<&str> = if let Some(path) = logo_file {
        owned_logo = match logo::load_file(&path) {
            Ok(lines) => lines,
            Err(error) => {
                eprintln!("Logo error: {}", clean(&error));
                std::process::exit(1);
            }
        };

        owned_logo.iter().map(String::as_str).collect()
    } else {
        match logo::get(&logo_name) {
            Some(lines) => lines.to_vec(),
            None => {
                eprintln!("Unknown logo: {}", clean(&logo_name));
                std::process::exit(2);
            }
        }
    };

    let Some(theme_color) = config::theme_code(&theme_name) else {
        eprintln!("Unknown theme: {}", clean(&theme_name));
        std::process::exit(2);
    };

    let green = if use_color { theme_color } else { "" };
    let reset = if use_color { "\x1b[0m" } else { "" };

    let user = env::var("USER").unwrap_or_else(|_| "unknown".into());

    let host = system::read_file("/proc/sys/kernel/hostname");

    let fields = [
        ("OS", system::os_name()),
        (
            "Distribution ID",
            distro::property("ID").unwrap_or_else(|| "unknown".into()),
        ),
        ("Host", system::model()),
        ("Kernel", system::read_file("/proc/sys/kernel/osrelease")),
        ("Uptime", system::uptime()),
        ("Packages", distro::packages()),
        ("CPU", system::cpu_name()),
        ("Threads", system::cpu_threads()),
        ("GPU", system::gpu()),
        ("Memory", system::memory()),
        ("Architecture", env::consts::ARCH.into()),
        ("Desktop", system::desktop()),
        ("Session", system::session()),
        ("Terminal", system::terminal()),
        (
            "Shell",
            env::var("SHELL").unwrap_or_else(|_| "Unknown".into()),
        ),
    ];

    let mut info = Vec::new();

    info.push(format!("{green}{}@{}{reset}", clean(&user), clean(&host)));

    info.push("──────────────────────────".to_string());

    for (label, value) in fields {
        info.push(format!("{green}{label:<14}{reset} {}", clean(&value)));
    }

    info.push(String::new());

    info.push(format!("SysGlance {}", env!("CARGO_PKG_VERSION")));

    let logo_width = logo::width(&art);
    let rows = art.len().max(info.len());

    let mut output = String::with_capacity(4096);
    output.push('\n');

    for row in 0..rows {
        let drawing = art.get(row).copied().unwrap_or("");
        let details = info.get(row).map(String::as_str).unwrap_or("");

        if art.is_empty() {
            writeln!(output, "{details}").unwrap();
        } else {
            writeln!(
                output,
                "{green}{drawing:<width$}{reset}   {details}",
                width = logo_width
            )
            .unwrap();
        }
    }

    output.push('\n');

    if let Err(error) = io::stdout().lock().write_all(output.as_bytes()) {
        if error.kind() != io::ErrorKind::BrokenPipe {
            eprintln!("Output error: {}", error);
            std::process::exit(1);
        }
        return;
    }

    if benchmark {
        eprintln!(
            "[ SysGlance ] Execution: {:.3} ms",
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
}
