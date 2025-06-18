use crate::{
    flow::{
        builder::FunctionBuilder,
        data::Data,
        graph::Graph,
        waterfall::{Waterfall, WaterfallConfig, WaterfallResponse, WaterfallResult},
    },
    links::{
        link::{ContentDataType, LinkPort},
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, Node, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
};
use anyhow::anyhow;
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

// body is a special function filter(r) => { ... return true/false; }
// it is called once for each row in the csv (is essentially Array.filter)
// if a row returns true, it goes to the spawn 0 port csv
// if a row returns false, it goes to the spawn 1 port csv
// no response, assume false, although this will generate an error

impl HasInfo for RowFilter {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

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
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
            PortDescription::new(self.info.id, 3, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for RowFilter {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let terminus_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 0))
            .first()
            .map(|x| *x);
        let control_links = graph.links_by_port(&LinkPort::new(self.info.id, 1));
        let matched_links = graph.links_by_port(&LinkPort::new(self.info.id, 2));
        let rejected_links = graph.links_by_port(&LinkPort::new(self.info.id, 3));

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

        let out_multi_shot = terminus_link.map_or(false, |link| link.content.multi_shot);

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
        // set up warnings
        let mut warnings: Vec<String> = Vec::new();

        // get incoming data link
        let incoming_data_link = match graph
            .links_by_port(&LinkPort::new(self.info.id, 0))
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
        let mut function_builder = FunctionBuilder::new(&["r"]);

        // get all upstream InputFunctions, add them to the function builder
        let upstream_function_nodes = graph.get_upstream_functions(self.info.id);
        // order matters here, trust that the graph knows what it's doing
        for node_id in upstream_function_nodes {
            if let Some(node) = graph.get_node(node_id) {
                match node {
                    Node::InputFunction(input_function) => {
                        // add the input function to the function builder
                        function_builder
                            .add_code(&input_function.data.code)
                            .expect("Failed to add input function code to FunctionBuilder");
                    }
                    _ => {
                        unreachable!("Expected InputFunction node, found {:?}", node);
                    }
                }
            }
        }

        // add the filter code to the FunctionBuilder
        function_builder
            .add_code(&self.data.code)
            .expect("Failed to add filter code to FunctionBuilder");

        // add 'return filter(r)' ro the FunctionBuilder
        function_builder
            .add_code("return filter(r)")
            .expect("Failed to add filter code to FunctionBuilder");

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
                    Ok(result) => {
                        if result.is_none() {
                            warnings.push(format!(
                                "Node {} ({:?}) returned no result for row: {:?}. Assuming false.",
                                self.info.id, self.info.genus, row
                            ));
                        }
                        result.unwrap_or(false)
                    }
                    Err(e) => {
                        return Err(anyhow!(
                            "Failed to execute filter function for node {}: {}",
                            self.info.id,
                            e
                        ));
                    }
                };

                // if true -> add to matched CSVData
                // if false -> add to rejected CSVData
                if matched {
                    matched_csv_data.add_row(row.clone());
                } else {
                    rejected_csv_data.add_row(row.clone());
                }
            }

            // add the matched CSVData to the matched spawn port
            output_data.add_file(&LinkPort::new(self.info.id, 2), matched_csv_data);

            // add the rejected CSVData to the rejected spawn port
            output_data.add_file(&LinkPort::new(self.info.id, 3), rejected_csv_data);
        }

        // return
        Ok(WaterfallResponse::new(output_data))
    }
}

impl NodeTrait for RowFilter {}
