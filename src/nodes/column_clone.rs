use crate::{
    flow::{
        data::Data,
        graph::Graph,
        waterfall::{Waterfall, WaterfallConfig, WaterfallResult},
    },
    links::{
        link::{ContentDataType, LinkPort},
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
pub struct ColumnClone {
    pub info: NodeInfo,
    pub data: EmptyStruct,
}

// terminus 0 = the output csv
// terminus 1 = the csv with header columns that will be cloned
// cloned headers will be suffixed with "_clone", maintain sort order, but exist before all original headers
// so if termins 0 has headers A, B, C
// and terminus 1 has headers A, B, D
// and the global error level is below "fail"
// then the output csv will have headers A_clone, B_clone, A, B, C,

impl HasInfo for ColumnClone {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnClone {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnClone {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let data_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 0))
            .first()
            .map(|x| *x);
        let clone_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 1))
            .first()
            .map(|x| *x);
        let spawn_links = graph.links_by_port(&LinkPort::new(self.info.id, 2));

        let data_multi = data_link.map_or(false, |link| link.content.multi_shot);
        let clone_multi = clone_link.map_or(false, |link| link.content.multi_shot);
        let out_multi_shot = data_multi || clone_multi;

        // only one data terminus can be multi-shot
        if data_multi && clone_multi {
            errors.push(format!(
                "Node {} ({:?}) can only support one incoming multi-shot data link, found two.",
                self.info.id, self.info.genus,
            ));
        }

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

impl Waterfall for ColumnClone {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for ColumnClone {}
