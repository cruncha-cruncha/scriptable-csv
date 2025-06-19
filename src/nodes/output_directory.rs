use crate::{
    flow::{
        data::Data,
        graph::Graph,
        waterfall::{Waterfall, WaterfallConfig, WaterfallResponse, WaterfallResult},
    },
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
};
use log::info;
use serde::Deserialize;
use std::path;

#[derive(Deserialize, Debug, Clone)]
pub struct OutputDirectory {
    pub info: NodeInfo,
    pub data: OutputDirectoryData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct OutputDirectoryData {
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
    fn validate_link_logic(&self, _graph: &Graph) -> Result<(), Vec<String>> {
        Ok(())
    }

    fn validate_other(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let aggregator_links = graph.links_by_port(&self.must_get_link_port(0));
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

        if !self.data.create && !path.is_dir() {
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
    fn exec_waterfall(
        &self,
        _config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        info!("Executing OutputDirectory node: {}", self.info.id);

        // get incoming data link
        let incoming_data_link = match graph
            .links_by_port(&self.must_get_link_port(0))
            .first()
            .map(|x| *x)
        {
            Some(link) => link,
            None => {
                return Ok(WaterfallResponse::empty());
            }
        };

        // get data from the incoming data link upstream link port
        let incoming_data = input_data.get_iter(&incoming_data_link.start);

        // define path
        let path = path::Path::new(&self.data.path);

        // create directory if it does not exist
        if !path.exists() {
            if self.data.create {
                match std::fs::create_dir_all(path) {
                    Ok(_) => {
                        // directory created successfully
                    }
                    Err(e) => {
                        anyhow::bail!(
                            "Failed to create output directory '{}': {}",
                            self.data.path,
                            e
                        );
                    }
                }
            } else {
                anyhow::bail!(
                    "Output directory '{}' does not exist and create is false.",
                    self.data.path
                );
            }
        }

        for file in incoming_data {
            let file_path = path.join(file.name());
            if file_path.exists() && !self.data.overwrite {
                anyhow::bail!(
                    "File '{}' already exists and overwrite is false.",
                    file_path.display()
                );
            }

            // parse file path to a string
            let file_path = match file_path.to_str() {
                Some(path_str) => path_str,
                None => {
                    anyhow::bail!(
                        "Invalid file path '{}': contains invalid UTF-8 characters.",
                        file_path.display()
                    );
                }
            };

            // write the file to the output directory
            match file.write_to_path(file_path) {
                Ok(_) => {}
                Err(e) => {
                    anyhow::bail!("Failed to write file '{}': {}", file_path, e);
                }
            }
        }

        Ok(WaterfallResponse::empty())
    }
}

impl NodeTrait for OutputDirectory {}
