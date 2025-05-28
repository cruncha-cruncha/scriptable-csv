use crate::setup::{
    validate::ValidateNode,
    Link::{ContentDataType, PartialLink, PortType},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct RowAppend {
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

impl ValidateNode for RowAppend {
    fn validate_ports(&self, links: &[PartialLink]) -> bool {
        for link in links {
            let key = (
                link.content.data_type,
                link.end.port_type,
                link.end.port_num.as_str(),
            );
            match key {
                (ContentDataType::Data, PortType::Aggregator, "0") => {}
                (ContentDataType::Control, PortType::Aggregator, "0") => {}
                (ContentDataType::Data, PortType::Spawn, "0") => {}
                _ => {
                    return false;
                }
            }
        }

        true
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> bool {
        for link in links {
            if link.content.data_type == ContentDataType::Data
                && link.end.port_type == PortType::Spawn
                && link.content.multi_shot != self.multi_file_out
            {
                return false;
            }
        }

        true
    }

    fn validate_data(&self) -> bool {
        // multi_file_out can only be true if:
        // exactly one multi_shot input data link input
        // at least one non-multi_shot input data link input
        
        false
    }
}