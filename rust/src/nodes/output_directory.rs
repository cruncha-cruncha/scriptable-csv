use crate::{
    flow::{execution::Executable, graph::Graph, state::DataState},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::{ValidateNode, ValidationErr, ValidationErrLocation},
};
use serde::Deserialize;
use std::path::{self, Path};

#[derive(Deserialize, Debug, Clone)]
pub struct OutputDirectory {
    pub info: NodeInfo,
    pub data: OutputDirectoryData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct OutputDirectoryData {
    pub omit_empty: bool,
    pub overwrite: bool,
    pub create: bool,
    pub path: String,
}

// path is always a directory, and must be relative
// if create is true, then the directory will be created if it does not exist
// if create is false and directory does not exist, error is returned and no files written
// if overwrite is true, then files will be overwritten if they already exist
// if overwrite is false and file already exists, error is returned (but some files may already have been written)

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
    fn validate_link_logic(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // can accept any number of single-shot and/or multi-shot data links
        Ok(())
    }

    fn validate_other(&self, graph: &Graph) -> Result<(), ValidationErr> {
        let aggregator_links = graph.links_by_port(&self.must_get_link_port(0));
        if aggregator_links.is_empty() {
            // nothing to do, so no validation needed
            return Ok(());
        }

        let path = path::Path::new(&self.data.path);

        if self.data.path.is_empty() {
            return Err(ValidationErr {
                message: format!(
                    "OutputDirectory node ({}) has an empty file path",
                    self.info.id
                ),
                location: ValidationErrLocation::Node {
                    node: true,
                    node_id: self.info.id,
                },
            });
        }

        // file path must be relative
        if !path.is_relative() {
            return Err(ValidationErr {
                message: format!(
                    "OutputDirectory node {} path '{}' must be relative.",
                    self.info.id, self.data.path
                ),
                location: ValidationErrLocation::Node {
                    node: true,
                    node_id: self.info.id,
                },
            });
        }

        // more validation performed at runtime (in exec method)
        Ok(())
    }
}

impl NodeTrait for OutputDirectory {}

impl Executable for OutputDirectory {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing OutputDirectory node {}", self.info.id);
        let input_port = self.must_get_link_port(0);

        let config_path = state.get_config_path();
        let config_path = Path::new(&config_path);
        let config_path = config_path.parent().unwrap_or_else(|| Path::new("."));

        let path = config_path.join(&self.data.path);
        if self.data.create {
            std::fs::create_dir_all(&path).map_err(|e| {
                format!(
                    "OutputDirectory node {}: failed to create directory '{}': {}",
                    self.info.id, self.data.path, e
                )
            })?;
        }

        let files = state.get_all_next_csv_data(&input_port);
        for file in files.iter() {
            if self.data.omit_empty && file.rows.is_empty() {
                continue;
            }

            let file_path = path.join(&file.name);
            if !self.data.overwrite && file_path.exists() {
                return Err(format!(
                    "OutputDirectory node {}: file '{}' already exists and overwrite is false.",
                    self.info.id, file.name
                ));
            }

            file.write_to_path(&file_path).map_err(|e| {
                format!(
                    "OutputDirectory node {}: failed to write file '{}': {}",
                    self.info.id, file.name, e
                )
            })?;
        }

        if files.is_empty() && state.all_queues_closed(&input_port) {
            return Ok(true);
        }

        Ok(false)
    }
}
