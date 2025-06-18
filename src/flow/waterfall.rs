use crate::{
    flow::{graph::Graph, data::Data},
};

pub struct WaterfallConfig {}

impl WaterfallConfig {
    pub fn new() -> Self {
        WaterfallConfig {  }
    }
}

pub type WaterfallResult = Result<WaterfallResponse, anyhow::Error>;

pub struct WaterfallResponse {
    pub data: Data,
}

pub trait Waterfall {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult;
}

impl WaterfallResponse {
    pub fn new(data: Data) -> Self {
        WaterfallResponse { data }
    }

    pub fn empty() -> Self {
        WaterfallResponse {
            data: Data::new(),
        }
    }
}