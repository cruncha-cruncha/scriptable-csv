use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    },
    links::{
        link::{ContentDataType, LinkPort},
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::{config::Config, validate::ValidateNode},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct SpecialRename {
    pub info: NodeInfo,
    pub data: SpecialRenameData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct SpecialRenameData {
    pub code: String,
}

// rename the actual file
// expects a function file(name) -> { return new_name; }
// the terminus 0 file name is completely ignored
// the terminus 1 file name is used as the file name

impl HasInfo for SpecialRename {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for SpecialRename {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(
                self.info.id,
                2,
                PortType::Aggregator,
                ContentDataType::Control,
            ),
            PortDescription::new(self.info.id, 3, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for SpecialRename {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let original_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 0))
            .first()
            .map(|x| *x);
        let rename_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 1))
            .first()
            .map(|x| *x);
        let control_links = graph.links_by_port(&LinkPort::new(self.info.id, 2));
        let spawn_links = graph.links_by_port(&LinkPort::new(self.info.id, 3));

        // no control links can be multi-shot
        for link in control_links {
            if link.content.multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has multi-shot control link, but only single-shot is supported.",
                    self.info.id,
                    self.info.genus,
                ));
                break;
            }
        }

        let original_multi = original_link.map_or(false, |link| link.content.multi_shot);
        let out_multi_shot = original_multi;

        // if the original data terminus is multi-shot, then all data spawns must be multi-shot (if it exists)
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

        // more validation is required at runtime:
        // if data_link is multi-shot, then either:
        // - rename_link must be multi-shot and have the same number of shots as data_link
        // - OR rename_link must be single-shot
        // if data_link is single-shot, then either:
        // - rename_link must be single-shot
        // - OR rename_link must be multi-shot, and it acts like duplicating the file

        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), Vec<String>> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl Runnable for SpecialRename {
    fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
        unimplemented!()
    }
}

impl NodeTrait for SpecialRename {}
