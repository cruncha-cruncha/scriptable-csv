use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    },
    nodes::node::NodeInfo,
    setup::{config::Config, validate::ValidateNode},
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

// impl ValidateNode for RowSort {
//     fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
//         for link in links {
//             let key = (
//                 link.content.data_type,
//                 link.end.port_type,
//                 link.end.port_num.as_str(),
//             );
//             match key {
//                 (ContentDataType::Data, PortType::Terminus, "0") => {}
//                 (ContentDataType::Control, PortType::Aggregator, "0") => {}
//                 (ContentDataType::Data, PortType::Spawn, "0") => {}
//                 _ => {
//                     return Err(format!(
//                         "RowSort: Invalid link {:?}",
//                         key
//                     ));
//                 }
//             }
//         }

//         Ok(())
//     }

//     fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String> {
//         let mut multi_shot = false;
//         if links.iter().any(|link| {
//             link.content.multi_shot
//                 && link.content.data_type == ContentDataType::Data
//                 && link.end.port_type == PortType::Terminus
//         }) {
//             multi_shot = true;
//         }

//         for link in links {
//             if link.content.data_type == ContentDataType::Data
//                 && link.end.port_type == PortType::Spawn
//                 && link.content.multi_shot != multi_shot
//             {
//                 return Err(format!(
//                     "RowSort: Spawn port must match multi_shot status of terminus port, but found mismatch: {:?}",
//                     link
//                 ));
//             }
//         }

//         Ok(())
//     }
// }

// impl Runnable for RowSort {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
