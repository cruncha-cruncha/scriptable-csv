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
    setup::{
        code_block::{CanCreateCodeBlock, HasScriptFn},
        validate::ValidateNode,
    },
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct RowSort {
    pub info: NodeInfo,
    pub data: RowSortData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowSortData {
    pub code: String,
}

// aka the body in Array.sort((r1, r2) => { ... }), but also has access to f
// so is more like a special function (f, r1, r2) => { ... return 1/0/-1; }
// sort is stable

impl HasInfo for RowSort {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasScriptFn for RowSort {
    fn get_fn_name(&self) -> String {
        "sort".to_string()
    }
    fn get_fn_params(&self) -> Vec<String> {
        vec!["r1".to_string(), "r2".to_string()]
    }
    fn get_code(&self) -> String {
        self.data.code.clone()
    }
}

impl CanCreateCodeBlock for RowSort {}

impl HasPorts for RowSort {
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

impl ValidateNode for RowSort {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let terminus_link = graph
            .links_by_port(&self.must_get_link_port(0))
            .first()
            .map(|x| *x);
        let control_links = graph.links_by_port(&self.must_get_link_port(1));
        let spawn_links = graph.links_by_port(&self.must_get_link_port(2));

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
        // the code will either work or it won't lol
        Ok(())
    }
}

impl Waterfall for RowSort {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for RowSort {}
