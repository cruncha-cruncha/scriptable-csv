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
pub struct OutputFile {
    pub info: NodeInfo,
    pub data: OutputFileData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct OutputFileData {
    pub file_path: String,
}

// file_path = the full file path, including name and extension
// is always relative to some global directory
// note that for multi-shot, will overwrite existing files
// to get the original file path of the current csv, use f("file_path")

// impl ValidateNode for OutputFile {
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
//                 _ => {
//                     return Err(format!(
//                         "OutputFile: Invalid link {:?}",
//                         key
//                     ));
//                 }
//             }
//         }

//         Ok(())
//     }

//     fn validate_multi_shot(&self, _links: &[PartialLink]) -> Result<(), String> {
//         Ok(())
//     }
// }

// impl Runnable for OutputFile {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
