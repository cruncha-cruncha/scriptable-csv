use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    },
    links::{
        link::{ContentDataType, LinkPort},
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::{config::Config, validate::ValidateNode},
};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Debug, Clone)]
pub struct InputFile {
    pub info: NodeInfo,
    pub data: InputFileData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct InputFileData {
    pub multi_shot: bool,
    pub path: String,
}

// if multi_shot is false, then file_path must specify a single csv file
// if multi_shot is true, then file_path must specify a directory, and all csv files in that directory will be fed through the flow, one at a time
// the file_path is always relative to some global directory

impl HasInfo for InputFile {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for InputFile {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![PortDescription::new(
            self.info.id,
            0,
            PortType::Spawn,
            ContentDataType::Data,
        )]
    }
}

impl ValidateNode for InputFile {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let spawn_links = graph.links_by_port(&LinkPort::new(self.info.id, 0));

        // if multi_shot, then all spawn links must be multi-shot
        for link in spawn_links {
            if link.content.multi_shot != self.data.multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has output data that with multi-shot {}, but node is multi-shot {}.",
                    self.info.id,
                    self.info.genus,
                    link.content.multi_shot,
                    self.data.multi_shot
                ));
                break;
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let path = Path::new(&self.data.path);

        if self.data.path.is_empty() {
            // catch it at runtime
            return Ok(())
        }

        // file_path must be relative
        if !path.is_relative() {
            errors.push(format!(
                "InputFile: File path '{}' is not relative",
                self.data.path
            ));
        }

        // if multi_shot, then file_path must be a directory
        if self.data.multi_shot && !path.is_dir() {
            errors.push(format!(
                "InputFile: Multi-shot is true, but file path '{}' does not point to a directory",
                self.data.path
            ));
        }

        // if not multi_shot, then file_path must be a file
        if !self.data.multi_shot && !path.is_file() {
            errors.push(format!(
                "InputFile: Multi-shot is false, but file path '{}' does not point to a file",
                self.data.path
            ));
        }

        // more validation performed at runtime (in exec method)
        Ok(())
    }
}

impl Runnable for InputFile {
    fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
        unimplemented!()
    }
}

impl NodeTrait for InputFile {}
