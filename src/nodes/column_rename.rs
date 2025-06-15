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
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::{config::Config, validate::ValidateNode},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnRename {
    pub info: NodeInfo,
    pub data: ColumnRenameData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnRenameData {
    pub code: String,
}

// body is a special function column(name) => { ... return name; }
// so all column names are passed in one-by-one
// is essentially a map function, but with the f arg thrown in there so we can access controls
// you can use a giant switch statement, or append everything with a suffix, or modify just one name, or match on a regex, or whatever
// if no output for a given name, then that column's name is unchanged - this is a failure if error_level is 'fail

impl HasInfo for ColumnRename {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnRename {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(
                self.info.id,
                1,
                PortType::Aggregator,
                ContentDataType::Control,
            ),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnRename {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let terminus_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 0))
            .first()
            .map(|x| *x);
        let control_links = graph.links_by_port(&LinkPort::new(self.info.id, 1));
        let spawn_links = graph.links_by_port(&LinkPort::new(self.info.id, 2));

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
        // it'll either work or it won't lol
        Ok(())
    }
}

impl Waterfall for ColumnRename {
    fn exec_waterfall(&self, config: &WaterfallConfig, input_data: &Data, graph: &Graph) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for ColumnRename {}
