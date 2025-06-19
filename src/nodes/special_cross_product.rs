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
pub struct SpecialCrossProduct {
    pub info: NodeInfo,
    pub data: SpecialCrossProductData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct SpecialCrossProductData {
    pub code: String,
}

// output csv always has headers from both csvs
// all rows from terminus 0 are always included in the output, can filter out non-matches later if desired
// special func (f, r1, r2) => { ... return true/false; }, and r2 will only be included if true
// instead of using r("column") to get values for this row, use r1("column") and r2("column")

impl HasInfo for SpecialCrossProduct {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasScriptFn for SpecialCrossProduct {
    fn get_fn_name(&self) -> String {
        "product".to_string()
    }
    fn get_fn_params(&self) -> Vec<String> {
        vec!["r1".to_string(), "r2".to_string()]
    }
    fn get_code(&self) -> String {
        self.data.code.clone()
    }
}

impl CanCreateCodeBlock for SpecialCrossProduct {}

impl HasPorts for SpecialCrossProduct {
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

impl ValidateNode for SpecialCrossProduct {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let left_link = graph
            .links_by_port(&self.must_get_link_port(0))
            .first()
            .map(|x| *x);
        let right_link = graph
            .links_by_port(&self.must_get_link_port(1))
            .first()
            .map(|x| *x);
        let control_links = graph.links_by_port(&self.must_get_link_port(2));
        let spawn_links = graph.links_by_port(&self.must_get_link_port(3));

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

        let left_multi = left_link.map_or(false, |link| link.content.multi_shot);
        let right_multi = right_link.map_or(false, |link| link.content.multi_shot);
        let out_multi_shot = left_multi || right_multi;

        // only one data terminus can be multi-shot
        if left_multi && right_multi {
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
        // the code will either work or it won't lol
        Ok(())
    }
}

impl Waterfall for SpecialCrossProduct {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for SpecialCrossProduct {}
