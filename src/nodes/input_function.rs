use crate::{
    flow::{
        data::Data,
        graph::Graph,
        waterfall::{Waterfall, WaterfallConfig, WaterfallResult},
    },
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
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let control_links = graph.links_by_port(&self.must_get_link_port(0));
        let spawn_links = graph.links_by_port(&self.must_get_link_port(1));

        // no control links can be multi-shot
        for link in control_links {
            if link.content.multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has multi-shot control input link, but only single-shot is supported.",
                    self.info.id,
                    self.info.genus,
                ));
                break;
            }
        }

        // no spawn control links can be multi-shot
        for link in spawn_links {
            if link.content.multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has multi-shot control output link, but only single-shot is supported.",
                    self.info.id,
                    self.info.genus,
                ));
                break;
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), Vec<String>> {
        if self.data.exposed.is_some() {
            if self.data.exposed.as_ref() == Some(&String::new()) {
                return Err(vec![format!(
                    "Node {} ({:?}) has an empty 'exposed' value.",
                    self.info.id, self.info.genus,
                )]);
            }
        }

        // the code can be absolutely anything, so don't worry about it
        Ok(())
    }
}

impl Waterfall for InputFunction {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for InputFunction {}
