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
pub struct OutputFile {
    pub file_path: String,
}

// file_path = the full file path, including name and extension
// is always relative to some global directory
// note that for multi-shot, will overwrite existing files
// to get the original file path of the current csv, use f("file_path")

impl ValidateNode for OutputFile {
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
                _ => {
                    return false;
                }
            }
        }

        true
    }

    fn validate_multi_shot(&self, _links: &[PartialLink]) -> bool {
        true
    }

    fn validate_data(&self) -> bool {
        if self.file_path.is_empty() {
            return false;
        }

        // more runtime validation required

        true
    }

    fn validate_js(&self) -> bool {
        let mut context = boa_engine::Context::default();

        let script = format!(r#"
            ((f) => {{
                return {};
            }})
        "#, self.file_path);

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

impl AddContext for OutputFile {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    ) {
        // TODO
    }
}
