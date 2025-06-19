use crate::{
    flow::{
        code_block::{create_code_block, CanCreateCodeBlock, HasScriptFn},
        data::{CSVData, Data},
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
use std::collections::HashSet;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnRename {
    pub info: NodeInfo,
    pub data: ColumnRenameData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnRenameData {
    pub code: String,
}

// code is expected to be a function column(name) => { ... return name; }
// and all column names are passed in one-by-one
// if nothing returned, then the column name is unchanged

impl HasInfo for ColumnRename {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasScriptFn for ColumnRename {
    fn get_fn_name(&self) -> String {
        "column".to_string()
    }
    fn get_fn_params(&self) -> Vec<String> {
        vec!["name".to_string()]
    }
    fn get_code(&self) -> String {
        self.data.code.clone()
    }
}

impl CanCreateCodeBlock for ColumnRename {}

impl HasPorts for ColumnRename {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(
                self.info.id,
                1,
                PortType::Aggregator,
                ContentDataType::Control,
            ),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnRename {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let data_port = self.must_get_link_port(0);
        let control_port = self.must_get_link_port(1);
        let spawn_port = self.must_get_link_port(2);

        let data_link = graph.links_by_port(&data_port).first().map(|x| *x);
        let control_links = graph.links_by_port(&control_port);
        let spawn_links = graph.links_by_port(&spawn_port);

        // no control links can be multi-shot
        for link in control_links {
            if link.content.multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has multi-shot control link, but only single-shot is supported.",
                    self.info.id,
                    self.info.genus,
                ));
                break;
            }
        }

        let out_multi_shot = data_link.map_or(false, |link| link.content.multi_shot);

        // if any data terminus is multi-shot, then all data spawns must be multi-shot (if it exists)
        for link in spawn_links {
            if link.content.multi_shot != out_multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has incoming multi-shot data, but outgoing data is not multi-shot.",
                    self.info.id,
                    self.info.genus,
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
        // it'll either work or it won't lol
        Ok(())
    }
}

impl Waterfall for ColumnRename {
    fn exec_waterfall(
        &self,
        _config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        info!("Executing ColumnRename node: {}", self.info.id);

        // get incoming data link
        let incoming_data_link = match graph.links_by_port(&self.must_get_link_port(0)).first() {
            Some(link) => *link,
            None => {
                return Ok(WaterfallResponse::empty());
            }
        };

        // get data from the incoming data link upstream link port
        let incoming_data = input_data.get_iter(&incoming_data_link.start);

        // create a new FunctionBuilder
        let mut function_builder = create_code_block(self, graph)
            .map_err(|e| anyhow::anyhow!("Failed to create code block: {}", e))?;

        // create output_data
        let mut output_data = Data::new();
        let output_link_port = self.must_get_link_port(2);

        // for each file
        for file in incoming_data {
            // set up header names
            let original_headers = file.headers();
            let mut seen_headers: HashSet<String> = HashSet::new();
            let mut new_headers: Vec<String> = Vec::new();

            // for each key in the hashset, call the function with the column name, and set it as the hashmap value
            for name in original_headers.iter() {
                if !seen_headers.insert(name.to_string()) {
                    // if we've already seen this header, skip it
                    new_headers.push(name.to_string());
                    continue;
                }

                let new_name = match function_builder.call::<Option<String>>(name) {
                    Ok(value) => value.unwrap_or_else(|| name.to_string()),
                    Err(e) => {
                        anyhow::bail!("Failed to call function for column '{}': {}", name, e);
                    }
                };

                new_headers.push(new_name);
            }

            let mut new_csv_data = CSVData::new(file.name(), csv::StringRecord::from(new_headers));

            for row in file.into_iter() {
                new_csv_data.add_row(row.clone());
            }

            output_data.add_file(&output_link_port, new_csv_data);
        }

        Ok(WaterfallResponse::new(output_data))
    }
}

impl NodeTrait for ColumnRename {}
