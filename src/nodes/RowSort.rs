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
pub struct RowSort {
    pub body: String,
}

// aka the body in Array.sort((r1, r2) => { ... }), but also has access to f
// so is more like a special function (f, r1, r2) => { ... return 1/0/-1; }
// sort is stable

impl ValidateNode for RowSort {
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

impl AddContext for RowSort {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    ) {
        // TODO
    }
}
