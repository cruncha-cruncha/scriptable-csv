use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Config {
    pub title: String,
    pub root_path: String,
    pub error_level: ErrorLevel,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ErrorLevel {
    Info,
    Warn,
    Error,
}
