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
pub struct RowAppend {
    pub info: NodeInfo,
    pub data: RowAppendData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowAppendData {
    pub multi_file_out: bool,
}

// multi_file_out can only be true if both conditions are met:
// - exactly one multi_shot input data link input
// - at least one non-multi_shot input data link input
// otherwise, multi_file_out is false and disabled
// if multi_file_out is true, then all non-multi_shot input data is appended to every file of the multi_shot input
// if multi_file_out is false, the all data is collapsed into a single file
// rows are appended in alphabetical order of their original file name
// the output file does not have a name
// if the global error level is "fail", then all input data files must have exactly the same headers
// otherwise, the output file will add headers as necessary. headers are added to the front; the last appended file will have the first headers

// impl ValidateNode for RowAppend {
//     fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
//         for link in links {
//             let key = (
//                 link.content.data_type,
//                 link.end.port_type,
//                 link.end.port_num.as_str(),
//             );
//             match key {
//                 (ContentDataType::Data, PortType::Aggregator, "0") => {}
//                 (ContentDataType::Control, PortType::Aggregator, "0") => {}
//                 (ContentDataType::Data, PortType::Spawn, "0") => {}
//                 _ => {
//                     return Err(format!(
//                         "RowAppend: Invalid link {:?}",
//                         key
//                     ));
//                 }
//             }
//         }

//         Ok(())
//     }

//     fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String> {
//         let count = links.iter()
//             .filter(|link| {
//                 link.content.data_type == ContentDataType::Data
//                     && link.end.port_type == PortType::Aggregator
//                     && link.content.multi_shot
//             })
//             .count();

//         if count > 1 && self.data.multi_file_out {
//             return Err("RowAppend: Multi-file output requires exactly one multi-shot data link".to_string());
//         }

//         let multi_shot = count > 0 && self.data.multi_file_out;
//         for link in links {
//             if link.content.data_type == ContentDataType::Data
//                 && link.end.port_type == PortType::Spawn
//                 && link.content.multi_shot != multi_shot
//             {
//                 return Err(format!(
//                     "RowAppend: Spawn port must match multi_shot status of aggregator port AND multi_shot_out control, but found mismatch: {:?}",
//                     link
//                 ));
//             }
//         }

//         Ok(())
//     }
// }

// impl Runnable for RowAppend {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
