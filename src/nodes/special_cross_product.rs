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
pub struct SpecialCrossProduct {
    pub info: NodeInfo,
    pub data: SpecialCrossProductData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct SpecialCrossProductData {
    pub code: String,
}

// output csv always has headers from both csvs
// all rows from terminus 0 are always included in the output, can filter out non-matches later if desired
// special func (f, r1, r2) => { ... return true/false; }, and r2 will only be included if true
// instead of using r("column") to get values for this row, use r1("column") and r2("column")

// impl ValidateNode for SpecialCrossProduct {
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
//                         "SpecialCrossProduct: Invalid link {:?}",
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
//                     "SpecialCrossProduct: Spawn port must match multi_shot status of terminus port, but found mismatch: {:?}",
//                     link
//                 ));
//             }
//         }

//         Ok(())
//     }
// }

// impl Runnable for SpecialCrossProduct {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
