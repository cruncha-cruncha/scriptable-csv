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

        if self.multi_file_out {
            let multi_shot_in_count = links.iter().filter(|l| {
                l.content.data_type == ContentDataType::Data
                    && l.end.port_type == PortType::Aggregator
                    && l.content.multi_shot
            }).count();

            let non_multi_shot_in_count = links.iter().filter(|l| {
                l.content.data_type == ContentDataType::Data
                    && l.end.port_type == PortType::Aggregator
                    && !l.content.multi_shot
            }).count();

            if multi_shot_in_count != 1 || non_multi_shot_in_count < 1 {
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

impl AddContext for RowAppend {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    ) {
        // TODO
    }
}