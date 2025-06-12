use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    },
    nodes::{node::NodeInfo, utils::EmptyStruct},
    setup::{config::Config, validate::ValidateNode},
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
// and the global error level is below "fail"
// then the output csv will have headers C, A, B, D
// (all unmatched headers are appended to the end in their original order)

// impl ValidateNode for ColumnReorder {
//     fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
//         for link in links {
//             let key = (
//                 link.content.data_type,
//                 link.end.port_type,
//                 link.end.port_num.as_str(),
//             );
//             match key {
//                 (ContentDataType::Data, PortType::Terminus, "0") => {}
//                 (ContentDataType::Data, PortType::Terminus, "1") => {}
//                 (ContentDataType::Data, PortType::Spawn, "0") => {}
//                 _ => {
//                     return Err(format!(
//                         "ColumnReorder: Invalid link {:?}",
//                         key
//                     ));
//                 }
//             }
//         }

//         Ok(())
//     }

//     fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String> {
//         // either data terminus 0 or data terminus 1 can be multi_shot, but not both
//         let count = links.iter()
//             .filter(|link| {
//                 link.content.data_type == ContentDataType::Data
//                     && link.end.port_type == PortType::Terminus
//                     && link.content.multi_shot
//             })
//             .count();
//         if count > 1 {
//             return Err("Cannot have more than one multi_shot data terminus".to_string());
//         }

//         // if either inputs are multi_shot, then all outputs are multi_shot
//         let multi_shot = count > 0;
//         for link in links {
//             if link.content.data_type == ContentDataType::Data
//                 && link.end.port_type == PortType::Spawn
//                 && link.content.multi_shot != multi_shot
//             {
//                 return Err(format!(
//                     "ColumnReorder: Spawn port must match multi_shot status of terminus port, but found mismatch: {:?}",
//                     link
//                 ));
//             }
//         }

//         Ok(())
//     }
// }

// impl Runnable for ColumnReorder {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
