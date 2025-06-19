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
pub struct ColumnSynthesize {
    pub info: NodeInfo,
    pub data: ColumnSynthesizeData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnSynthesizeData {
    pub name: String,
    pub code: String,
}

// name = new column name
// code = a special function synth(row) => { ... return some_value; }
// where row is a lua table with all the data from each row
// this function is called for each row in the csv
// the new column is always added to the beginning of the csv

impl HasInfo for ColumnSynthesize {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasScriptFn for ColumnSynthesize {
    fn get_fn_name(&self) -> String {
        "synth".to_string()
    }
    fn get_fn_params(&self) -> Vec<String> {
        vec!["row".to_string()]
    }
    fn get_code(&self) -> String {
        self.data.code.clone()
    }
}

impl CanCreateCodeBlock for ColumnSynthesize {}

impl HasPorts for ColumnSynthesize {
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

impl ValidateNode for ColumnSynthesize {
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
        // empty string is a valid name, if a little bit unusual
        // the code will either work or it won't lol
        Ok(())
    }
}

impl Waterfall for ColumnSynthesize {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for ColumnSynthesize {}
