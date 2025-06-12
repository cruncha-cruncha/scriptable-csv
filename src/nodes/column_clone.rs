use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    }, nodes::{node::NodeInfo, utils::EmptyStruct}, setup::{
        config::Config,
        validate::ValidateNode,
    }
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnClone {
    pub info: NodeInfo,
    data: EmptyStruct,
}

// terminus 0 = the output csv
// terminus 1 = the csv with header columns that will be cloned
// cloned headers will be suffixed with "_clone", maintain sort order, but exist before all original headers
// so if termins 0 has headers A, B, C
// and terminus 1 has headers A, B, D
// and the global error level is below "fail"
// then the output csv will have headers A_clone, B_clone, A, B, C,

// impl HasPorts for ColumnClone {
//     fn get_ports(&self) -> Vec<PortDescription> {
//         vec![
//             PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
//             PortDescription::new(self.info.id, 1, PortType::Terminus, ContentDataType::Data),
//             PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
//         ]
//     }
// }

// impl ValidateNode for ColumnClone {
//     fn validate_multi_shot(&self, links: &[Link]) -> Result<(), String> {
//         // either data terminus 0 or data terminus 1 can be multi_shot, but not both
//         let count = links
//             .iter()
//             .filter(|link| {
//                 if !link.content.multi_shot {
//                     return false; // Only consider multi_shot links
//                 }

//                 let port_description = match self.get_port(&link.end) {
//                     Some(port) => port,
//                     None => {
//                         return false; // must be an outgoing link, skip it
//                     }
//                 };

//                 return port_description.port_type == PortType::Terminus
//                     && port_description.data_type == ContentDataType::Data;
//             })
//             .count();

//         if count > 1 {
//             return Err("Cannot have more than one multi_shot data terminus".to_string());
//         }

//         // if either inputs are multi_shot, then all outputs are multi_shot
//         let multi_shot = count > 0;
//         for link in links {
//             let port_description = match self.get_port(&link.start) {
//                 Some(port) => port,
//                 None => {
//                     continue; // must be an incoming link, skip it
//                 }
//             };

//             if port_description.data_type == ContentDataType::Data
//                 && port_description.port_type == PortType::Spawn
//                 && link.content.multi_shot != multi_shot
//             {
//                 return Err(format!(
//                     "ColumnClone: Spawn port {} must match multi_shot status of terminus ports",
//                     link.end.port_num
//                 ));
//             }
//         }

//         Ok(())
//     }
// }

// impl Runnable for ColumnClone {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
