use crate::{
    flow::{csv_data::CsvData, execution::Executable, graph::Graph, state::DataState},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::{ValidateNode, ValidationErr, ValidationErrLocation},
};
use serde::Deserialize;
use std::{fs, path::Path};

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

// if multi_shot is false, then path must specify a single csv file
// if multi_shot is true, then path must specify a directory, and all csv files in that directory will be fed through the flow
// the path is always relative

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
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        let spawn_links = graph.links_by_port(&self.must_get_link_port(0));

        // if multi_shot, then all spawn links must be multi-shot
        // if not multi_shot, then all spawn links must be single-shot
        for link in spawn_links {
            if link.content.multi_shot != self.data.multi_shot {
                if self.data.multi_shot {
                    return Err(ValidationErr {
                        message: format!(
                            "Node {} ({:?}) is multi-shot, but some outgoing links are not.",
                            self.info.id, self.info.genus,
                        ),
                        location: ValidationErrLocation::Node {
                            node: true,
                            node_id: self.info.id,
                        },
                    });
                } else {
                    return Err(ValidationErr {
                        message: format!(
                        "Node {} ({:?}) is single-shot, but some outgoing links are multi-shot.",
                        self.info.id,
                        self.info.genus,
                    ),
                        location: ValidationErrLocation::Node {
                            node: true,
                            node_id: self.info.id,
                        },
                    });
                }
            }
        }

        Ok(())
    }

    fn validate_other(&self, graph: &Graph) -> Result<(), ValidationErr> {
        let spawn_links = graph.links_by_port(&self.must_get_link_port(0));
        if spawn_links.is_empty() {
            // nothing to do, so no validation needed
            return Ok(());
        }

        if self.data.path.is_empty() {
            return Err(ValidationErr {
                message: format!("InputFile node ({}) has an empty file path", self.info.id),
                location: ValidationErrLocation::Node {
                    node: true,
                    node_id: self.info.id,
                },
            });
        }

        let path: &Path = Path::new(&self.data.path);

        // file_path must be relative
        if !path.is_relative() {
            return Err(ValidationErr {
                message: format!(
                    "InputFile node ({}) file path '{}' must be relative",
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

impl NodeTrait for InputFile {}

impl Executable for InputFile {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing InputFile node {}", self.info.id);
        let output_port = self.must_get_link_port(0);
        if !state.has_link(&output_port) {
            // nothing more to do
            return Ok(true);
        }

        let config_path = state.get_config_path();
        let config_path = Path::new(&config_path);
        let config_path = config_path.parent().unwrap_or_else(|| Path::new("."));

        let path = config_path.join(&self.data.path);
        if !self.data.multi_shot {
            let file = match CsvData::read_from_path(&path) {
                Ok(file) => file,
                Err(e) => return Err(format!("Failed to read file '{:?}': {}", path, e)),
            };

            state.add_csv_data(&output_port, file);
            state.close_queue(&output_port);
            return Ok(true);
        }

        let already_read = state.get_known_file_names(&self.must_get_link_port(0));

        let paths = match fs::read_dir(&path) {
            Ok(paths) => paths,
            Err(e) => return Err(format!("Failed to read directory '{:?}': {}", path, e)),
        };

        for dir_entry in paths {
            if dir_entry.is_err() {
                return Err(format!(
                    "Failed to read directory '{}': {}",
                    self.data.path,
                    dir_entry.unwrap_err()
                ));
            }
            let path = dir_entry.unwrap().path();

            if !path.is_file() {
                continue; // skip non-file entries
            } else if !path.extension().map_or(false, |ext| ext == "csv") {
                continue; // skip non-CSV files
            }

            let file_name = CsvData::file_name_from_path(&path)?;
            if already_read.map_or(false, |names| names.contains(&file_name)) {
                // already read this file, skip it
                continue;
            }

            let file = match CsvData::read_from_path(&path) {
                Ok(file) => file,
                Err(e) => return Err(format!("Failed to read file '{:?}': {}", path, e)),
            };

            state.add_csv_data(&output_port, file);
            return Ok(false);
        }

        state.close_queue(&output_port);
        Ok(true)
    }
}
