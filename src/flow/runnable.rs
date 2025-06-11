use crate::{
    flow::{graph::Graph, data::Data},
    setup::Config::Config,
};

pub struct RunnableResult {
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

pub trait Runnable {
    fn exec(
        &self,
        config: &Config,
        input_data: &mut Data,
        graph: &Graph,
    ) -> RunnableResult;
}

impl RunnableResult {
    pub fn new(warnings: Vec<String>, errors: Vec<String>) -> Self {
        RunnableResult { warnings, errors }
    }

    pub fn empty() -> Self {
        RunnableResult {
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }

    pub fn with_error(msg: &str) -> Self {
        RunnableResult {
            warnings: Vec::new(),
            errors: vec![String::from(msg)],
        }
    }
}