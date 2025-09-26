use serde::Deserialize;

// is currently unused, but could be used in future

#[allow(dead_code)]
#[derive(Deserialize, Clone, Debug)]
pub struct Config {}

impl Config {
    pub fn default() -> Self {
        Config {}
    }
}

pub fn from_value(v: &serde_json::Value) -> Result<Config, String> {
    let config = v.get("config").ok_or("Config not found")?;

    let typed_config: Config = serde_json::from_value(config.clone()).map_err(|e| e.to_string())?;

    Ok(typed_config)
}
