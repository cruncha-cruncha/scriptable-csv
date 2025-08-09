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
pub struct RowMerge {
    pub info: NodeInfo,
    pub data: RowMergeData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowMergeData {
    pub code: String,
}

// a special function (name, vals) => { return something;}
// where name is the name of a column, and vals is an array of all values in that column (grouped by a unique set of columns)
// so this function will get called once per header (aka column, aka name) that is not in terminus 1

impl HasInfo for RowMerge {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

// impl HasScriptFn for RowMerge {
//     fn get_fn_name(&self) -> String {
//         "merge".to_string()
//     }
//     fn get_fn_params(&self) -> Vec<String> {
//         vec!["name".to_string(), "vals".to_string()]
//     }
//     fn get_code(&self) -> String {
//         self.data.code.clone()
//     }
// }

impl HasPorts for RowMerge {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(
                self.info.id,
                2,
                PortType::Aggregator,
                ContentDataType::Control,
            ),
            PortDescription::new(self.info.id, 3, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for RowMerge {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl NodeTrait for RowMerge {}
