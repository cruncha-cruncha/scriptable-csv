use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Config {
    title: String,
    root_path: String,
    error_level: ErrorLevel,
    dry_run: bool,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ErrorLevel {
    Info,
    Warn,
    Fail,
}

impl Config {
    pub fn new(title: String, root_path: String, error_level: ErrorLevel, dry_run: bool) -> Self {
        Config {
            title,
            root_path,
            error_level,
            dry_run,
        }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn root_path(&self) -> &str {
        &self.root_path
    }

    pub fn error_level(&self) -> ErrorLevel {
        self.error_level
    }

    pub fn dry_run(&self) -> bool {
        self.dry_run
    }
}

pub fn from_values(v: &serde_json::Value) -> Result<Config, String> {
    let config = v.get("config").ok_or("Config not found")?;

    let typed_config: Config = serde_json::from_value(config.clone()).map_err(|e| e.to_string())?;

    Ok(typed_config)
}
