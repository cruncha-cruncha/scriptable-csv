use crate::setup::{
    validate::ValidateNode,
    Link::{ContentDataType, PartialLink, PortType},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct RowFilter {
    pub body: String,
}

// body is a special function (f, r) => { ... return true/false; }
// it is called once for each row in the csv (is essentially Array.filter)
// if a row returns true, it goes to the spawn 0 port csv
// if a row returns false, it goes to the spawn 1 port csv

impl ValidateNode for RowFilter {
    fn validate_ports(&self, links: &[PartialLink]) -> bool {
        for link in links {
            let key = (
                link.content.data_type,
                link.end.port_type,
                link.end.port_num.as_str(),
            );
            match key {
                (ContentDataType::Data, PortType::Terminus, "0") => {}
                (ContentDataType::Control, PortType::Aggregator, "0") => {}
                (ContentDataType::Data, PortType::Spawn, "0") => {}
                (ContentDataType::Data, PortType::Spawn, "1") => {} // also return rows that were filtered out
                _ => {
                    return false;
                }
            }
        }

        true
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> bool {
        let mut multi_shot = false;
        if links.iter().any(|link| {
            link.content.multi_shot
                && link.content.data_type == ContentDataType::Data
                && link.end.port_type == PortType::Terminus
        }) {
            multi_shot = true;
        }

        for link in links {
            if link.content.data_type == ContentDataType::Data
                && link.end.port_type == PortType::Spawn
                && link.content.multi_shot != multi_shot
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
