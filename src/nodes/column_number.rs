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
    nodes::{
        node::{HasInfo, NodeInfo, NodeTrait},
        utils::EmptyStruct,
    },
    setup::validate::ValidateNode,
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnNumber {
    pub info: NodeInfo,
    pub data: EmptyStruct,
}

// adds a new column called "number" to the csv
// it is always the leftmost column
// it's values are 1 for the first row, 2 for the second row, etc.

impl HasInfo for ColumnNumber {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnNumber {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnNumber {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let terminus_link = graph
            .links_by_port(&self.must_get_link_port(0))
            .first()
            .map(|x| *x);
        let spawn_links = graph.links_by_port(&self.must_get_link_port(1));

        let out_multi_shot = terminus_link.map_or(false, |link| link.content.multi_shot);

        // if any data terminus is multi-shot, then all data spawns must be multi-shot (if it exists)
        for link in spawn_links {
            if link.content.multi_shot != out_multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has incoming multi-shot data, but outgoing data is not multi-shot.",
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
        // nothing else to validate
        Ok(())
    }
}

impl Waterfall for ColumnNumber {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for ColumnNumber {}
