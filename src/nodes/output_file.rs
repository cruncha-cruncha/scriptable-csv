use std::path;

use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    },
    links::{
        link::{ContentDataType, Link, LinkPort},
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::{config::Config, validate::ValidateNode},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct OutputFile {
    pub info: NodeInfo,
    pub data: OutputFileData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct OutputFileData {
    pub path: String,
}

// file_path = the full file path, including name and extension
// is always relative to some global directory
// note that for multi-shot, will overwrite existing files
// to get the original file path of the current csv, use f("file_path")

impl HasInfo for OutputFile {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for OutputFile {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![PortDescription::new(
            self.info.id,
            0,
            PortType::Terminus,
            ContentDataType::Data,
        )]
    }
}

impl ValidateNode for OutputFile {
    fn validate_link_logic(&self, _graph: &Graph) -> Result<(), Vec<String>> {
        Ok(())
    }

    fn validate_other(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let path = path::Path::new(&self.data.path);
        let terminus_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 0))
            .first()
            .map(|x| *x);

        if self.data.path.is_empty() {
            // catch it at runtime
            return Ok(());
        }

        // file path must be relative
        if !path.is_relative() {
            errors.push(format!(
                "Node {} ({:?}) path '{}' must be relative.",
                self.info.id, self.info.genus, self.data.path
            ));
        }

        // if input link exists and is multi-shot, then output must be a dir
        // if input link exists and is not multi-shot, then output must be a file
        if terminus_link.is_some() {
            let is_multi_shot = terminus_link.map_or(false, |link| link.content.multi_shot);
            if is_multi_shot && !path.is_dir() {
                errors.push(format!(
                    "Node {} ({:?}) path '{}' must be a directory for multi-shot output.",
                    self.info.id, self.info.genus, self.data.path
                ));
            } else if !is_multi_shot && !path.is_file() {
                errors.push(format!(
                    "Node {} ({:?}) path '{}' must be a file for single-shot output.",
                    self.info.id, self.info.genus, self.data.path
                ));
            }
        }

        // more validation performed at runtime (in exec method)
        Ok(())
    }
}

impl Runnable for OutputFile {
    fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
        unimplemented!()
    }
}

impl NodeTrait for OutputFile {}
