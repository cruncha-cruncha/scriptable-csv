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
pub struct InputFunction {
    pub name: String,
    pub params: Vec<String>,
    pub body: String,
}

// name = the function name. "file_path" is an illegal name: this function already exists, and will return the file name of the current csv file
// params = the function parameters. 'f' is an illegal param name: this function already has an f
// body = the function body, which is a string that will be evaluated as JS code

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
        if self.name.is_empty() || self.name == "file_path" {
            return false;
        }

        if self.params.iter().any(|p| p.is_empty() || p == "f") {
            return false;
        }

        if self.body.is_empty() {
            return false;
        }

        if !self.name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return false;
        }

        if !self
            .params
            .iter()
            .all(|p| p.chars().all(|c| c.is_alphanumeric() || c == '_'))
        {
            return false;
        }

        true
    }

    fn validate_js(&self) -> bool {
        let mut context = boa_engine::Context::default();

        let script = format!(
            r#"((f, {}) => {{
                {}
            }})"#,
            self.params.join(", "),
            self.body
        );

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

impl AddContext for InputFunction {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    ) {
        // TODO
    }
}
