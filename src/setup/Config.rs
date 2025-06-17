use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Config {
    pub title: String,
    pub exec: ExecutionStratgey,
    pub root_path: String,
    pub error_level: ErrorLevel,
    pub dry_run: bool,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStratgey {
    Waterfall,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ErrorLevel {
    Info,
    Warn,
    Fail,
}

pub fn from_value(v: &serde_json::Value) -> Result<Config, String> {
    let config = v.get("config").ok_or("Config not found")?;

    let typed_config: Config = serde_json::from_value(config.clone()).map_err(|e| e.to_string())?;

    Ok(typed_config)
}
