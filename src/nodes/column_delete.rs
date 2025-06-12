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
pub struct ColumnDelete {
    pub info: NodeInfo,
    pub data: ColumnDeleteData,
}

#[derive(Deserialize, Debug, Clone)]
struct ColumnDeleteData {
    pub invert: bool,
}

// terminus 0 is the eventual output csv
// terminus 1 is the columns to delete
// if `everything_but` is true, then terminus 1 is the columns to keep
// column order is maintained
// so if termins 0 has headers A, B, C, D
// and terminus 1 has headers A, B, E
// and "everything_but" is false,
// and the global error level is below "fail"
// then the output csv will have headers C, D
// if `everything_but` is true,
// then the output csv will have headers A, B

// impl ValidateNode for ColumnDelete {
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
//                 (ContentDataType::Control, PortType::Aggregator, "0") => {}
//                 (ContentDataType::Data, PortType::Spawn, "0") => {}
//                 _ => {
//                     return Err(format!(
//                         "ColumnDelete: Invalid link {:?}",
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
//                     "ColumnDelete: Spawn port {} must match multi_shot status of terminus ports",
//                     link.end.port_num
//                 ));
//             }
//         }

//         Ok(())
//     }
// }

// impl Runnable for ColumnDelete {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
