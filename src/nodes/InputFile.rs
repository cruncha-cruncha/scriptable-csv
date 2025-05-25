use serde::Deserialize;

use crate::setup::{validate::ValidateNode, Link::{ContentDataType, PartialLink, PortType}};

#[derive(Deserialize, Debug, Clone)]
pub struct InputFile {
    pub multi_shot: bool,
    pub file_path: String,
}

impl ValidateNode for InputFile {
    fn validate_ports(&self, links: &[PartialLink]) -> bool {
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
                && link.content.multi_shot != self.multi_shot
            {
                return false;
            }
        }
        true
    }

    fn validate_data(&self) -> bool {
        false
    }
}