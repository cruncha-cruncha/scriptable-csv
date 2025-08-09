use crate::{
    flow::graph::Graph,
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType}, utils::LinkHelpers,
    },
    nodes::{
        node::{HasInfo, NodeInfo, NodeTrait},
        utils::EmptyStruct,
    },
    setup::validate::ValidateNode,
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnReorder {
    pub info: NodeInfo,
    pub data: EmptyStruct,
}

// terminus 0 is the eventual output csv
// terminus 1 defines the new order of columns
// if terminus 0 has headers A, B, C, D
// and terminus 1 has headers C, A, E
// then the output csv will have headers C, A, B, D
// (all unmatched headers are appended to the end in their original order)

impl HasInfo for ColumnReorder {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnReorder {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnReorder {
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

impl NodeTrait for ColumnReorder {}
