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
use std::path::Path;

#[derive(Deserialize, Debug, Clone)]
pub struct InputFile {
    pub info: NodeInfo,
    pub data: InputFileData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct InputFileData {
    pub multi_shot: bool,
    pub file_path: String,
}

// if multi_shot is false, then file_path must specify a single csv file
// if multi_shot is true, then file_path must specify a directory, and all csv files in that directory will be fed through the flow, one at a time
// the file_path is always relative to some global directory

// impl ValidateNode for InputFile {
//     fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
//         for link in links {
//             let key = (
//                 link.content.data_type,
//                 link.end.port_type,
//                 link.end.port_num.as_str(),
//             );
//             match key {
//                 (ContentDataType::Data, PortType::Spawn, "0") => {}
//                 _ => {
//                     return Err(format!("InputFile: Invalid link {:?}", key));
//                 }
//             }
//         }

//         Ok(())
//     }

//     fn validate_multi_shot(&self, _links: &[PartialLink]) -> Result<(), String> {
//         let path = Path::new(&self.data.file_path);

//         if !path.is_relative() {
//             return Err(format!(
//                 "InputFile: File path '{}' is not relative",
//                 self.data.file_path
//             ));
//         }

//         if self.data.multi_shot && path.is_file() {
//             return Err(format!("InputFile: Multi-shot is true, but file path '{}' points to a file, not a directory", self.data.file_path));
//         }

//         if !self.data.multi_shot && path.is_dir() {
//             return Err(format!("InputFile: Multi-shot is false, but file path '{}' points to a directory, not a file", self.data.file_path));
//         }

//         Ok(())
//     }
// }

// impl Runnable for InputFile {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
