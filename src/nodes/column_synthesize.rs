use crate::{
    flow::{graph::Graph, scripting::CanBuildScript},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType}, utils::LinkHelpers,
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnSynthesize {
    pub info: NodeInfo,
    pub data: ColumnSynthesizeData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnSynthesizeData {
    pub new_header: String,
    pub code: String,
}

// new_header = new column header
// code = a special function synth(row) => { ... return some_value; }
// where row is a lua table with all the data from each row
// this function is called for each row in the csv
// the new column is always added to the beginning of the csv

impl HasInfo for ColumnSynthesize {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl CanBuildScript for ColumnSynthesize {
    fn fn_name(&self) -> String {
        "synth".to_string()
    }
    fn fn_params(&self) -> Vec<String> {
        vec!["row".to_string()]
    }
    fn fn_code(&self) -> String {
        self.data.code.clone()
    }
}

impl HasPorts for ColumnSynthesize {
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

impl ValidateNode for ColumnSynthesize {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        // don't need this, as only one data input port!
        // LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // any string is a valid column name (including an empty string)
        // no other validation needed right now
        Ok(())
    }
}

impl NodeTrait for ColumnSynthesize {}
