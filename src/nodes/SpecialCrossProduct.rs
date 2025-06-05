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
pub struct SpecialCrossProduct {
    pub body: String,
}

// output csv always has headers from both csvs
// all rows from terminus 0 are always included in the output, can filter out non-matches later if desired
// special func (f, r1, r2) => { ... return true/false; }, and r2 will only be included if true
// instead of using r("column") to get values for this row, use r1("column") and r2("column")

impl ValidateNode for SpecialCrossProduct {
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
        if self.body.is_empty() {
            return false;
        }

        true
    }

    fn validate_js(&self) -> bool {
        let mut context = boa_engine::Context::default();

        let script = format!(r#"
            ((f, r1, r2) => {{
                {}
            }})
        "#, self.body);

        match context.eval(boa_engine::Source::from_bytes(&script)) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("JavaScript validation error: {}", e);
                return false;
            }
        }

        true
    }
}

impl AddContext for SpecialCrossProduct {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    ) {
        // TODO
    }
}
