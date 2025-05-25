/*
pub trait ValidateNode {
    fn validate_ports(&self, links: &[PartialLink]) -> bool;
    fn validate_multi_shot(&self, links: &[PartialLink]) -> bool;
    fn validate_data(&self) -> bool;
}
     */

use crate::setup::{
    validate::ValidateNode,
    Link::{ContentDataType, PartialLink, PortType},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct RowAppend {
    pub multi_file_out: bool,
}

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