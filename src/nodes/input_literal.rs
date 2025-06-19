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
pub struct InputLiteral {
    pub info: NodeInfo,
    pub data: InputLiteralData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct InputLiteralData {
    pub content: String,
}

// content = actual text representation of a csv, with newline characters and double quote encoding
// for example:
// "col1","col2","col3"
// "data1.1","data1.2","data1.3"
// "data2.1","data2.2","data2.3"

impl HasInfo for InputLiteral {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for InputLiteral {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![PortDescription::new(
            self.info.id,
            0,
            PortType::Spawn,
            ContentDataType::Data,
        )]
    }
}

impl ValidateNode for InputLiteral {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let spawn_links = graph.links_by_port(&self.must_get_link_port(0));

        // is not multi-shot
        for link in spawn_links {
            if link.content.multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has multi-shot data output, but only single-shot is supported.",
                    self.info.id, self.info.genus,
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
        // leave the validation for runtime
        Ok(())
    }
}

impl Waterfall for InputLiteral {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for InputLiteral {}
