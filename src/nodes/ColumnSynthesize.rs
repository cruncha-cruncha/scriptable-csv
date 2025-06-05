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
pub struct ColumnSynthesize {
    pub name: String,
    pub body: String,
}

// name = new column name
// body = a special function (f, r) => { ... return some_value; }
// where f is the special function that can be used to access controls
// and r is the row data
// this function is called for each row in the csv
// the new column is always added to the beginning of the csv
// if no body, always error

impl ValidateNode for ColumnSynthesize {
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
        if self.name.is_empty() || self.body.is_empty() {
            return false;
        }

        true
    }

    fn validate_js(&self) -> bool {
        let mut context = boa_engine::Context::default();

        let script = format!(r#"
            ((f) => {{
                return {};
            }})
        "#, self.name);

        match context.eval(boa_engine::Source::from_bytes(&script)) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("JavaScript validation error: {}", e);
                return false;
            }
        }

        let script = format!(r#"
            ((f, r) => {{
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

impl AddContext for ColumnSynthesize {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    ) {
        // TODO
    }
}