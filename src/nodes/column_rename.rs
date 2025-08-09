use crate::{
    flow::{graph::Graph},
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
pub struct ColumnRename {
    pub info: NodeInfo,
    pub data: ColumnRenameData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnRenameData {
    pub code: String,
}

// terminus 0 is eventual data output
// terminus 1 defines the headers
// so if 0 is A, B, C and 1 is D, E, F then output is D, E, F
// if 0 is A, B, C and 1 is A, D, C then output is A, D, C
// output always has the same number of headers as terminus 0 has, extras are discarded. Duplicates are allowed
// if 0 is A, B, C and 1 is C then output is C, B, C
// if 0 is A, B, C and 1 is D, D, D, D then output is D, D, D

impl HasInfo for ColumnRename {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnRename {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnRename {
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

impl NodeTrait for ColumnRename {}
