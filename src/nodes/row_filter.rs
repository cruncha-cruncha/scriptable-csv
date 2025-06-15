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
pub struct RowFilter {
    pub info: NodeInfo,
    pub data: RowFilterData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowFilterData {
    pub code: String,
}

// body is a special function (f, r) => { ... return true/false; }
// it is called once for each row in the csv (is essentially Array.filter)
// if a row returns true, it goes to the spawn 0 port csv
// if a row returns false, it goes to the spawn 1 port csv
// no response, assume false, although this will generate an error

impl HasInfo for RowFilter {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for RowFilter {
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
            PortDescription::new(self.info.id, 3, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for RowFilter {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let terminus_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 0))
            .first()
            .map(|x| *x);
        let control_links = graph.links_by_port(&LinkPort::new(self.info.id, 1));
        let matched_links = graph.links_by_port(&LinkPort::new(self.info.id, 2));
        let rejected_links = graph.links_by_port(&LinkPort::new(self.info.id, 3));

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
        for link in matched_links {
            if link.content.multi_shot != out_multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has incoming multi-shot data, but outgoing matched data is not multi-shot.",
                    self.info.id,
                    self.info.genus,
                ));
                break;
            }
        }
        for link in rejected_links {
            if link.content.multi_shot != out_multi_shot {
                errors.push(format!(
                    "Node {} ({:?}) has incoming multi-shot data, but outgoing rejected data is not multi-shot.",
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
        // the code will either work or it won't lol
        Ok(())
    }
}

impl Waterfall for RowFilter {
    fn exec_waterfall(&self, config: &WaterfallConfig, input_data: &Data, graph: &Graph) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for RowFilter {}
