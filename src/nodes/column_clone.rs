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
pub struct ColumnClone {
    pub info: NodeInfo,
    pub data: EmptyStruct,
}

// terminus 0 = the output csv
// terminus 1 = the csv with header columns that will be cloned
// cloned headers will be suffixed with "_clone", appear in sort order of original headers, and be appended to the back
// so if terminus 0 has headers A, B, C
// and terminus 1 has headers B, D, A
// then the output csv will have headers A, B, C, A_clone, B_clone
// duplicates are respected, but will clone the first instance of the header
// so if terminus 0 has headers A(00), A(01)
// and terminus 1 has headers A(10), A(11)
// then the output csv will have headers A(00), A(01), A(00)_clone, A(00)_clone
// -> the column A(01) is not cloned

impl HasInfo for ColumnClone {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnClone {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnClone {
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

impl NodeTrait for ColumnClone {}