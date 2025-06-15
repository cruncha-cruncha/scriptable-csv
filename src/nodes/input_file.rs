use crate::{
    flow::{
        data::{CSVData, Data},
        graph::Graph,
        waterfall::{Waterfall, WaterfallConfig, WaterfallResult},
    },
    links::{
        link::{ContentDataType, LinkPort},
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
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

    fn validate_other(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let spawn_links = graph.links_by_port(&LinkPort::new(self.info.id, 0));
        if spawn_links.is_empty() {
            // nothing to do, so no validation needed
            return Ok(());
        }

        let mut errors: Vec<String> = Vec::new();
        let path = Path::new(&self.data.path);

        if self.data.path.is_empty() {
            errors.push(format!(
                "InputFile node ({}) has an empty file path",
                self.info.id
            ));
            return Err(errors);
        }

        // file_path must be relative
        if !path.is_relative() {
            errors.push(format!(
                "InputFile node ({}) file path '{}' must be relative",
                self.info.id, self.data.path
            ));
        }

        // if multi_shot, then file_path must be a directory
        if self.data.multi_shot && !path.is_dir() {
            errors.push(format!(
                "InputFile node ({}) is multi-shot, but it's file path '{}' is not a directory",
                self.info.id, self.data.path
            ));
        }

        // if not multi_shot, then file_path must be a file
        if !self.data.multi_shot && !path.is_file() {
            errors.push(format!(
                "InputFile node ({}) is not multi-shot, but it's file path '{}' is not a file",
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

impl Waterfall for InputFile {
    fn exec_waterfall(
        &self,
        _config: &WaterfallConfig,
        _input_data: &Data,
        _graph: &Graph,
    ) -> WaterfallResult {
        let link_port_out = LinkPort::new(self.info.id, 0);
        let mut output_data = Data::new();
        let path = Path::new(&self.data.path);

        // TODO: support config.dry_run (read headers only, no rows)

        if self.data.multi_shot {
            let entries = match path.read_dir() {
                Ok(entries) => entries,
                Err(e) => {
                    return WaterfallResult::with_error(&format!(
                        "Failed to read directory: {}: {}",
                        path.display(),
                        e
                    ))
                }
            };

            for entry in entries {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(e) => {
                        return WaterfallResult::with_error(&format!(
                            "Failed to read directory entry: {}: {}",
                            path.display(),
                            e
                        ))
                    }
                };

                let entry_path = entry.path();
                if entry_path.is_file() && entry_path.extension().map_or(false, |ext| ext == "csv")
                {
                    let path_str = entry_path.to_str().unwrap_or("");
                    match CSVData::from_path(path_str) {
                        Ok(data) => output_data.add_file(&link_port_out, data),
                        Err(e) => {
                            return WaterfallResult::with_error(&format!(
                                "Failed to read CSV file '{}': {}",
                                path_str, e
                            ));
                        }
                    }
                }
            }
        } else {
            if path.is_file() && path.extension().map_or(false, |ext| ext == "csv") {
                let path_str = path.to_str().unwrap_or("");
                match CSVData::from_path(path_str) {
                    Ok(data) => output_data.add_file(&link_port_out, data),
                    Err(e) => {
                        return WaterfallResult::with_error(&format!(
                            "Failed to read CSV file '{}': {}",
                            path_str, e
                        ));
                    }
                }
            }
        }

        WaterfallResult {
            data: output_data,
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }
}

impl NodeTrait for InputFile {}
