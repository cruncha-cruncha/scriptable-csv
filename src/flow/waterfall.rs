use crate::{
    flow::{graph::Graph, data::Data},
};

pub struct WaterfallConfig {
    pub dry_run: bool,
}

pub struct WaterfallResult {
    pub data: Data,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

pub trait Waterfall {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult;
}

impl WaterfallResult {
    pub fn new(data: Data, warnings: Vec<String>, errors: Vec<String>) -> Self {
        WaterfallResult { data, warnings, errors }
    }

    pub fn empty() -> Self {
        WaterfallResult {
            data: Data::new(),
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }

    pub fn with_error(msg: &str) -> Self {
        WaterfallResult {
            data: Data::new(),
            warnings: Vec::new(),
            errors: vec![String::from(msg)],
        }
    }
}