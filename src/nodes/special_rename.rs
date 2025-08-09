use crate::{
    flow::graph::Graph,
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
pub struct SpecialRename {
    pub info: NodeInfo,
    pub data: SpecialRenameData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct SpecialRenameData {
    pub code: String,
}

// rename the actual file
// expects a function file(name) -> { return new_name; }

impl HasInfo for SpecialRename {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

// impl HasScriptFn for SpecialRename {
//     fn get_fn_name(&self) -> String {
//         "file".to_string()
//     }
//     fn get_fn_params(&self) -> Vec<String> {
//         vec!["name".to_string()]
//     }
//     fn get_code(&self) -> String {
//         self.data.code.clone()
//     }
// }

impl HasPorts for SpecialRename {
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

impl ValidateNode for SpecialRename {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl NodeTrait for SpecialRename {}
