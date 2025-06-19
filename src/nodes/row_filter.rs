use crate::{
    flow::{
        code_block::{create_code_block, CanCreateCodeBlock, HasScriptFn},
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
use log::{info, trace};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct RowFilter {
    pub info: NodeInfo,
    pub data: RowFilterData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowFilterData {
    pub code: String,
}

// code is expected to be function filter(row) => { ... return true/false; }
// is called once for each row in the csv (is essentially Array.filter)
// if a row returns true, it gets added to the csv that will be returned by port 2
// if a row returns false, it gets added to the csv that will be returned by port 3
// if a row returns nothing, it is treated as false

impl HasInfo for RowFilter {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasScriptFn for RowFilter {
    fn get_fn_name(&self) -> String {
        "filter".to_string()
    }
    fn get_fn_params(&self) -> Vec<String> {
        vec!["row".to_string()]
    }
    fn get_code(&self) -> String {
        self.data.code.clone()
    }
}

impl CanCreateCodeBlock for RowFilter {}

impl HasPorts for RowFilter {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(
                self.info.id,
                1,
                PortType::Aggregator,
                ContentDataType::Control,
            ),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data), // matched
            PortDescription::new(self.info.id, 3, PortType::Spawn, ContentDataType::Data), // rejected
        ]
    }
}

impl ValidateNode for RowFilter {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let data_link = graph
            .links_by_port(&self.must_get_link_port(0))
            .first()
            .map(|x| *x);
        let control_links = graph.links_by_port(&self.must_get_link_port(1));
        let matched_links = graph.links_by_port(&self.must_get_link_port(2));
        let rejected_links = graph.links_by_port(&self.must_get_link_port(3));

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
        for link in matched_links {
            if link.content.multi_shot != out_multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has incoming multi-shot data, but outgoing matched data is not multi-shot.",
                    self.info.id,
                    self.info.genus,
                ));
                break;
            }
        }
        for link in rejected_links {
            if link.content.multi_shot != out_multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has incoming multi-shot data, but outgoing rejected data is not multi-shot.",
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
        // the code will either work or it won't lol
        Ok(())
    }
}

impl Waterfall for RowFilter {
    fn exec_waterfall(
        &self,
        _config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        info!("Executing RowFilter node: {}", self.info.id);

        // get incoming data link
        let incoming_data_link = match graph
            .links_by_port(&self.must_get_link_port(0))
            .first()
            .map(|x| *x)
        {
            Some(link) => link,
            None => {
                // this should never happen, but just in case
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

        // for each file
        for file in incoming_data {
            // create matched CSVData and rejected CSVData
            // both with the same name??
            let mut matched_csv_data = file.clone(); // or create a new CSVData with the same name
            let mut rejected_csv_data = file.clone(); // or create a new CSVData with the same name

            // for each row in the data
            for row in file.into_iter() {
                // convert the row to a Lua table
                let lua_table = function_builder.row_to_arg(&file.headers(), &row);

                // FunctionBuilder.call with the Lua table
                let matched = match function_builder.call::<Option<bool>>(lua_table) {
                    Ok(result) => result.unwrap_or(false),
                    Err(e) => {
                        anyhow::bail!(
                            "Failed to execute filter function for node {}: {}",
                            self.info.id,
                            e
                        );
                    }
                };

                // if true -> add to matched CSVData
                // if false -> add to rejected CSVData
                if matched {
                    trace!("Row matched for node {}: {:?}", self.info.id, row);
                    matched_csv_data.add_row(row.clone());
                } else {
                    trace!("Row rejected for node {}: {:?}", self.info.id, row);
                    rejected_csv_data.add_row(row.clone());
                }
            }

            // add the matched CSVData to the matched spawn port
            output_data.add_file(&self.must_get_link_port(2), matched_csv_data);

            // add the rejected CSVData to the rejected spawn port
            output_data.add_file(&self.must_get_link_port(3), rejected_csv_data);
        }

        // return
        Ok(WaterfallResponse::new(output_data))
    }
}

impl NodeTrait for RowFilter {}
