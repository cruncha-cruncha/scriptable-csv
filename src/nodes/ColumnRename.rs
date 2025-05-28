use crate::setup::{
    validate::ValidateNode,
    Link::{ContentDataType, PartialLink, PortType},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnRename {
    pub body: String,
}

// body is a special function (f, name) => { ... return name; }
// so all column names are passed in one-by-one
// is essentially a map function, but with the f arg thrown in there so we can access controls
// you can use a giant switch statement, or append everything with a suffix, or modify just one name, or match on a regex, or whatever

impl ValidateNode for ColumnRename {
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
