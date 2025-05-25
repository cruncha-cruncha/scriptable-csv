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
pub struct InputFunction {}

impl ValidateNode for InputFunction {
    fn validate_ports(&self, links: &[PartialLink]) -> bool {
        for link in links {
            let key = (
                link.content.data_type,
                link.end.port_type,
                link.end.port_num.as_str(),
            );
            match key {
                (ContentDataType::Control, PortType::Aggregator, "0") => {}
                (ContentDataType::Control, PortType::Spawn, "0") => {}
                _ => {
                    return false;
                }
            }
        }

        true
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> bool {
        for link in links {
            if link.content.multi_shot {
                return false;
            }
        }

        true
    }

    fn validate_data(&self) -> bool {
        false
    }
}
