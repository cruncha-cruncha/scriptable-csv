use core::error;
use std::path;

use crate::{
    flow::{
        data::Data,
        graph::Graph,
        waterfall::{Waterfall, WaterfallConfig, WaterfallResult},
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
pub struct OutputDirectory {
    pub info: NodeInfo,
    pub data: OutputDirectoryData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct OutputDirectoryData {
    pub create_if_not_exists: bool,
    pub path: String,
}

// file_path = the full file path, including name and extension
// is always relative to some global directory
// note that for multi-shot, will overwrite existing files
// to get the original file path of the current csv, use f("file_path")

impl HasInfo for OutputDirectory {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for OutputDirectory {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![PortDescription::new(
            self.info.id,
            0,
            PortType::Aggregator,
            ContentDataType::Data,
        )]
    }
}

impl ValidateNode for OutputDirectory {
    fn validate_link_logic(&self, _graph: &Graph) -> Result<(), Vec<String>> {
        Ok(())
    }

    fn validate_other(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let aggregator_links = graph.links_by_port(&LinkPort::new(self.info.id, 0));
        if aggregator_links.is_empty() {
            // nothing to do, so no validation needed
            return Ok(());
        }

        let mut errors: Vec<String> = Vec::new();
        let path = path::Path::new(&self.data.path);

        if self.data.path.is_empty() {
            errors.push(format!(
                "OutputDirectory node ({}) has an empty file path",
                self.info.id
            ));
            return Err(errors);
        }

        // file path must be relative
        if !path.is_relative() {
            errors.push(format!(
                "OutputDirectory node {} path '{}' must be relative.",
                self.info.id, self.data.path
            ));
        }

        if !self.data.create_if_not_exists && !path.is_dir() {
            errors.push(format!(
                "OutputDirectory node {} path '{}' must be a directory.",
                self.info.id, self.data.path
            ));
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        // more validation performed at runtime (in exec method)
        Ok(())
    }
}

impl Waterfall for OutputDirectory {
    fn exec_waterfall(&self, config: &WaterfallConfig, input_data: &Data, graph: &Graph) -> WaterfallResult {
        // may have to call std::fs::create_dir_all("/some/dir")?; if self.data.create_if_not_exists
        unimplemented!()
    }
}

impl NodeTrait for OutputDirectory {}
