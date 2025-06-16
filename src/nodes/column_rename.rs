use crate::{
    flow::{
        builder::FunctionBuilder,
        data::{CSVData, Data},
        graph::Graph,
        waterfall::{Waterfall, WaterfallConfig, WaterfallResult},
    },
    links::{
        link::{ContentDataType, LinkPort},
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, Node, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
};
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

// body is a special function column(name) => { ... return name; }
// so all column names are passed in one-by-one
// is essentially a map function, but with the f arg thrown in there so we can access controls
// you can use a giant switch statement, or append everything with a suffix, or modify just one name, or match on a regex, or whatever
// if no output for a given name, then that column's name is unchanged - this is a failure if error_level is 'fail

impl HasInfo for ColumnRename {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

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
        let terminus_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 0))
            .first()
            .map(|x| *x);
        let control_links = graph.links_by_port(&LinkPort::new(self.info.id, 1));
        let spawn_links = graph.links_by_port(&LinkPort::new(self.info.id, 2));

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
                return WaterfallResult::empty();
            }
        };

        // get data from the incoming data link upstream link port
        let incoming_data = input_data.get_iter(&incoming_data_link.start);

        // create a new FunctionBuilder
        let mut function_builder = FunctionBuilder::new(&["name"]);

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

        // add 'return column(name)' ro the FunctionBuilder
        function_builder
            .add_code("return column(name)")
            .expect("Failed to add rename code to FunctionBuilder");

        // create output_data
        let mut output_data = Data::new();
        let output_link_port = LinkPort::new(self.info.id, 2);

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
                    Ok(value) => {
                        if value.is_none() {
                            warnings.push(format!(
                                "Column '{}' was not renamed by the function.",
                                name
                            ));
                        }
                        value.unwrap_or_else(|| name.to_string())
                    }
                    Err(e) => {
                        return WaterfallResult::with_error(&format!(
                            "Failed to call function for column '{}': {}",
                            name, e
                        ));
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

        WaterfallResult {
            data: output_data,
            warnings,
            errors: vec![],
        }
    }
}

impl NodeTrait for ColumnRename {}
