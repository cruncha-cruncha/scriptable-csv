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
pub struct RowSort {
    pub info: NodeInfo,
    pub data: RowSortData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowSortData {
    pub code: String,
}

// aka the body in Array.sort((r1, r2) => { ... })
// expects an integer to be returned:
// A negative value indicates that r1 should come before r2.
// A positive value indicates that r1 should come after r2.
// Zero or NaN indicates that r1 and r2 are considered equal.
// sort is stable (I hope?)

impl HasInfo for RowSort {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl CanBuildScript for RowSort {
    fn fn_name(&self) -> String {
        "sort".to_string()
    }
    fn fn_params(&self) -> Vec<String> {
        vec!["row_1".to_string(), "row_2".to_string()]
    }
    fn fn_code(&self) -> String {
        self.data.code.clone()
    }
}

impl HasPorts for RowSort {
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

impl ValidateNode for RowSort {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl NodeTrait for RowSort {}
