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
pub struct ColumnDelete {
    pub invert: bool,
}

// terminus 0 is the eventual output csv
// terminus 1 is the columns to delete
// if `everything_but` is true, then terminus 1 is the columns to keep
// column order is maintained
// so if termins 0 has headers A, B, C, D
// and terminus 1 has headers A, B, E
// and "everything_but" is false,
// and the global error level is below "fail"
// then the output csv will have headers C, D
// if `everything_but` is true,
// then the output csv will have headers A, B

impl ValidateNode for ColumnDelete {
    fn validate_ports(&self, links: &[PartialLink]) -> bool {
        for link in links {
            let key = (
                link.content.data_type,
                link.end.port_type,
                link.end.port_num.as_str(),
            );
            match key {
                (ContentDataType::Data, PortType::Terminus, "0") => {}
                (ContentDataType::Data, PortType::Terminus, "1") => {}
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
        // either data terminus 0 or data terminus 1 can be multi_shot, but not both
        let multi_shot_0 = links
            .iter()
            .find(|link| {
                link.content.data_type == ContentDataType::Data
                    && link.end.port_type == PortType::Terminus
                    && link.end.port_num == "0"
            })
            .map(|link| link.content.multi_shot)
            .unwrap_or(false);
        let multi_shot_1 = links
            .iter()
            .find(|link| {
                link.content.data_type == ContentDataType::Data
                    && link.end.port_type == PortType::Terminus
                    && link.end.port_num == "1"
            })
            .map(|link| link.content.multi_shot)
            .unwrap_or(false);
        if multi_shot_0 && multi_shot_1 {
            return false;
        }

        // if either inputs are multi_shot, then all outputs are multi_shot
        let multi_shot = multi_shot_0 || multi_shot_1;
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
        true
    }

    fn validate_js(&self) -> bool {
        true
    }
}

impl AddContext for ColumnDelete {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    ) {
        // TODO
    }
}