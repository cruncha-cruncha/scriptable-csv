use crate::{
    flow::context::{AddContext, ContextBuilder},
    setup::{
        validate::ValidateNode,
        Link::{ContentDataType, Link, PartialLink, PortType},
        Node::Node,
    },
};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug, Clone)]
pub struct InputLiteral {
    pub content: String,
}

// content = actual text representation of a csv, with newline characters and double quote encoding
// for example:
// "col1","col2","col3"
// "data1.1","data1.2","data1.3"
// "data2.1","data2.2","data2.3"

impl ValidateNode for InputLiteral {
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
            if link.content.multi_shot {
                return false;
            }
        }
        true
    }

    fn validate_data(&self) -> bool {
        // TODO: has to be a valid CSV string
        false
    }

    fn validate_js(&self) -> bool {
        true
    }
}

impl AddContext for InputLiteral {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    ) {
        // TODO
    }
}
