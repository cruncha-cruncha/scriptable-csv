use crate::{
    flow::{graph::Graph, data::Data},
    setup::config::Config,
};

pub struct RunnableResult {
    pub data: Data,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

pub trait Runnable {
    fn exec(
        &self,
        config: &Config,
        input_data: &Data,
        graph: &Graph,
    ) -> RunnableResult;
}

impl RunnableResult {
    pub fn new(data: Data, warnings: Vec<String>, errors: Vec<String>) -> Self {
        RunnableResult { data, warnings, errors }
    }

    pub fn empty() -> Self {
        RunnableResult {
            data: Data::new(),
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }

    pub fn with_error(msg: &str) -> Self {
        RunnableResult {
            data: Data::new(),
            warnings: Vec::new(),
            errors: vec![String::from(msg)],
        }
    }
}