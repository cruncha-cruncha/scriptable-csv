use crate::{
    flow::{execution::Executable, graph::Graph, scripting::CanBuildScript, state::DataState},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
        utils::LinkHelpers,
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
};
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

impl CanBuildScript for RowFilter {
    fn fn_name(&self) -> String {
        "filter".to_string()
    }
    fn fn_params(&self) -> Vec<String> {
        vec!["row".to_string()]
    }
    fn fn_code(&self) -> String {
        self.data.code.clone()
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
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data), // matched
            PortDescription::new(self.info.id, 3, PortType::Spawn, ContentDataType::Data), // rejected
        ]
    }
}

impl ValidateNode for RowFilter {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        // don't need this, as only one data input port!
        // Helpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl NodeTrait for RowFilter {}

impl Executable for RowFilter {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        // TODO
        // get files from port 0
        // get code from self.data.code
        // set up a ScriptBuilder
        // create two new CsvData objects, one for matched rows and one for rejected rows
        // for each file (from port 0):
        //   for each row in the file:
        //     call the script builder with the row
        //     if true, add to matched rows
        //     if false, add to rejected rows
        // push matched rows to port 2
        // push rejected rows to port 3
        Ok(false)
    }
}
