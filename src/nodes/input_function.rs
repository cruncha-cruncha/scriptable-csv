use crate::{
    flow::graph::Graph,
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct InputFunction {
    pub info: NodeInfo,
    pub data: InputFunctionData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct InputFunctionData {
    pub exposed: Option<String>,
    pub code: String,
}

// exposes = when this flow is exported, anything with an 'exposed' value will show up as a field in the node
// code = any code; anything at all

impl HasInfo for InputFunction {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for InputFunction {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(
                self.info.id,
                0,
                PortType::Aggregator,
                ContentDataType::Control,
            ),
            PortDescription::new(self.info.id, 1, PortType::Spawn, ContentDataType::Control),
        ]
    }
}

impl ValidateNode for InputFunction {
    fn validate_link_logic(&self, _graph: &Graph) -> Result<(), String> {
        // the only thing to validate here would be that all links are single-shot
        // but since all control links must be single-shot, it's easier to validate that elsewhere
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        if self.data.exposed.is_some() {
            if self.data.exposed.as_ref() == Some(&String::new()) {
                return Err(format!(
                    "Node {} ({:?}) has an empty 'exposed' value.",
                    self.info.id, self.info.genus,
                ));
            }
        }

        // the code can be absolutely anything, so don't worry about it
        Ok(())
    }
}

impl NodeTrait for InputFunction {}
