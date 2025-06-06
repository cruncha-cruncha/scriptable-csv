use crate::setup::{
    validate::ValidateNode,
    Link::{ContentDataType, PartialLink, PortType},
    Node::NodeInfo,
};
use serde::Deserialize;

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

impl ValidateNode for InputFile {
    fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
        for link in links {
            let key = (
                link.content.data_type,
                link.end.port_type,
                link.end.port_num.as_str(),
            );
            match key {
                (ContentDataType::Control, PortType::Aggregator, "0") => {}
                (ContentDataType::Data, PortType::Spawn, "0") => {}
                _ => {
                    return Err(format!(
                        "InputFile: Invalid link {:?}",
                        key
                    ));
                }
            }
        }

        Ok(())
    }

    fn validate_multi_shot(&self, _links: &[PartialLink]) -> Result<(), String> {
        Ok(())
    }
}
