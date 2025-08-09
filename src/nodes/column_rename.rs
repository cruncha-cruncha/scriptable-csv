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
pub struct ColumnRename {
    pub info: NodeInfo,
    pub data: ColumnRenameData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnRenameData {
    pub code: String,
}

// code is expected to be a function column(name) => { ... return name; }
// and all column names are passed in one-by-one
// if nothing returned, then the column name is unchanged

impl HasInfo for ColumnRename {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

// impl HasScriptFn for ColumnRename {
//     fn get_fn_name(&self) -> String {
//         "column".to_string()
//     }
//     fn get_fn_params(&self) -> Vec<String> {
//         vec!["name".to_string()]
//     }
//     fn get_code(&self) -> String {
//         self.data.code.clone()
//     }
// }

impl HasPorts for ColumnRename {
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

impl ValidateNode for ColumnRename {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        // don't need this, as only one data input port!
        // Helpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // nothing else to validate right now
        Ok(())
    }
}

impl NodeTrait for ColumnRename {}
