use std::path::PathBuf;
use std::{env, fs};

pub struct Config {
    pub logo: String,
    pub logo_file: Option<PathBuf>,
    pub theme: String,
    pub color: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            logo: "glance".into(),
            logo_file: None,
            theme: "green".into(),
            color: true,
        }
    }
}

pub fn config_path() -> Option<PathBuf> {
    let directory = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .map(|path| path.join(".config"))
        })?;

    Some(directory.join("sysglance/config.conf"))
}

pub fn theme_code(name: &str) -> Option<&'static str> {
    match name {
        "green" => Some("\x1b[92m"),
        "blue" => Some("\x1b[94m"),
        "cyan" => Some("\x1b[96m"),
        "purple" => Some("\x1b[95m"),
        "amber" => Some("\x1b[93m"),
        "red" => Some("\x1b[91m"),
        "white" => Some("\x1b[97m"),
        _ => None,
    }
}

pub fn load() -> Result<Config, String> {
    let mut config = Config::default();

    let Some(path) = config_path() else {
        return Ok(config);
    };

    let content = match fs::read_to_string(&path) {
        Ok(value) => value,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(config);
        }
        Err(error) => return Err(error.to_string()),
    };

    for (index, line) in content.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("Invalid line: {}", index + 1));
        };

        let key = key.trim();
        let value = value.trim();

        match key {
            "logo" => config.logo = value.to_string(),

            "logo_file" => {
                if value.is_empty() {
                    config.logo_file = None;
                } else {
                    let file = PathBuf::from(value);

                    config.logo_file = Some(if file.is_absolute() {
                        file
                    } else {
                        path.parent()
                            .unwrap_or(std::path::Path::new("."))
                            .join(file)
                    });
                }
            }

            "theme" => {
                if theme_code(value).is_none() {
                    return Err(format!("Invalid theme on line {}", index + 1));
                }

                config.theme = value.to_string();
            }

            "color" => {
                config.color = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(format!("Invalid color setting on line {}", index + 1)),
                };
            }

            _ => return Err(format!("Unknown setting on line {}", index + 1)),
        }
    }

    Ok(config)
}
