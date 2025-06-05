use std::collections::HashMap;

use crate::setup::{Config::ErrorLevel, Link::Link, Node::NodeInfo};

use super::{context::ContextBuilder, data::Data};

pub struct ExecParams<'a> {
    pub error_level: ErrorLevel,
    pub info: &'a NodeInfo,
    pub links: &'a [Link],
    pub context: &'a mut ContextBuilder,
    pub inputs: &'a HashMap<String, &'a Data>
}

pub struct ExecSuccess {
    pub data: HashMap<String, Data>,
    pub warnings: Vec<Warning>,
}

pub struct Warning {
    pub node_id: u32,
    pub message: String,
}

pub struct ExecFailure {
    pub node_id: u32,
    pub message: String,
}

pub trait Execute {
    fn dry_run(&self, params: ExecParams) -> Result<ExecSuccess, ExecFailure>;
    fn execute(&self, params: ExecParams) -> Result<ExecSuccess, ExecFailure>;
}