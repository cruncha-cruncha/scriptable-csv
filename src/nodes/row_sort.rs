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
pub struct RowSort {
    pub info: NodeInfo,
    pub data: RowSortData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowSortData {
    pub code: String,
}

// aka the body in Array.sort((r1, r2) => { ... }), but also has access to f
// so is more like a special function (f, r1, r2) => { ... return 1/0/-1; }
// sort is stable

impl HasInfo for RowSort {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

// impl HasScriptFn for RowSort {
//     fn get_fn_name(&self) -> String {
//         "sort".to_string()
//     }
//     fn get_fn_params(&self) -> Vec<String> {
//         vec!["r1".to_string(), "r2".to_string()]
//     }
//     fn get_code(&self) -> String {
//         self.data.code.clone()
//     }
// }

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
