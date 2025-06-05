use std::collections::HashMap;

use boa_engine::{JsResult, JsValue};

use crate::{
    nodes::InputFunction::InputFunction,
    setup::{
        Link::{Link},
        Node::{Node, NodeInfo},
    },
};

pub struct ContextBuilder {
    context: boa_engine::Context,
    pub funcs: Vec<String>,
    pub nodes: Vec<String>,
}

impl ContextBuilder {
    pub fn new() -> Self {
        ContextBuilder {
            context: boa_engine::Context::default(),
            funcs: Vec::new(),
            nodes: Vec::new(),
        }
    }

    pub fn add_function_definition(&mut self, node_id: u32, data: &InputFunction) {
        let code = format!(
            r#""{}": {{
              node_id: {},
              params: [{}],
              func: (f, {}) => {{
                {}
              }},
            }},"#,
            data.name,
            node_id,
            data.params
                .iter()
                .map(|p| format!("\"{}\"", p))
                .collect::<Vec<_>>()
                .join(", "),
            data.params.join(", "),
            data.body,
        );

        self.funcs.push(code);
    }

    pub fn add_node_definition(&mut self, info: &NodeInfo, allowed_funcs: Vec<String>) {
        let code = format!(
            r#"{}: {{
              allowed: [{}],
              genus: "{:?}",
              position: {{
                x: {},
                y: {},
              }},
            }},"#,
            info.id,
            allowed_funcs
                .iter()
                .map(|func| format!("\"{}\"", func))
                .collect::<Vec<_>>()
                .join(", "),
            info.genus,
            info.x,
            info.y,
        );
        self.nodes.push(code);
    }

    pub fn clear(&mut self) {
        // TODO
    }

    pub fn execute(code: String) -> JsResult<JsValue> {
        unimplemented!()
    }
}

pub trait AddContext {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    );
}
