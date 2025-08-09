use crate::{
    flow::graph::Graph,
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType}, utils::LinkHelpers,
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnDelete {
    pub info: NodeInfo,
    pub data: ColumnDeleteData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnDeleteData {
    pub invert: bool,
}

// terminus 0 is the eventual output csv
// terminus 1 is the columns to delete
// if `invert` is true, then terminus 1 is the columns to keep
// column order is maintained
// so if termins 0 has headers A, B, C, D
// and terminus 1 has headers B, A, E
// and "invert" is false,
// then the output csv will have headers C, D
// if `invert` is true,
// then the output csv will have headers A, B
// the first duplicate is deleted
// so if input is A, A, B, C and to delete is A, B then output is A, C
// if input is A, A, B, C and to delete is A, A then output is B, C

impl HasInfo for ColumnDelete {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnDelete {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnDelete {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // nothing else to validate right now
        Ok(())
    }
}

impl NodeTrait for ColumnDelete {}
