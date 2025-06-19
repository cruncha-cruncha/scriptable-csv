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
pub struct RowAppend {
    pub info: NodeInfo,
    pub data: RowAppendData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowAppendData {
    pub multi_file_out: bool,
}

// multi_file_out can only be true if both conditions are met:
// - exactly one multi_shot input data link input
// - at least one non-multi_shot input data link input
// otherwise, multi_file_out is false and disabled
// if multi_file_out is true, then all non-multi_shot input data is appended to every file of the multi_shot input
// if multi_file_out is false, the all data is collapsed into a single file
// rows are appended in alphabetical order of their original file name
// the output file does not have a name
// if the global error level is "fail", then all input data files must have exactly the same headers
// otherwise, the output file will add headers as necessary. headers are added to the front; the last appended file will have the first headers

impl HasInfo for RowAppend {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for RowAppend {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Aggregator, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for RowAppend {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let aggregator_links = graph.links_by_port(&self.must_get_link_port(0));
        let spawn_links = graph.links_by_port(&self.must_get_link_port(1));

        // if multi_file_out is true, then there must be exactly one multi-shot incoming data link
        if self.data.multi_file_out {
            let count = aggregator_links
                .iter()
                .filter(|link| link.content.multi_shot)
                .count();

            if count != 1 {
                errors.push(format!(
                    "Node {} ({:?}) has multi_file_out: true, but does not have exactly one multi-shot data link.",
                    self.info.id, self.info.genus
                ));
            }
        }

        // if multi_file_out is true, then all outgoing data links must be multi-shot
        if self.data.multi_file_out {
            for link in spawn_links {
                if !link.content.multi_shot {
                    errors.push(format!(
                        "Node {} ({:?}) has multi_file_out: true, but has a non-multi-shot spawn link.",
                        self.info.id, self.info.genus
                    ));
                    break;
                }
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

impl Waterfall for RowAppend {
    fn exec_waterfall(
        &self,
        config: &WaterfallConfig,
        input_data: &Data,
        graph: &Graph,
    ) -> WaterfallResult {
        unimplemented!()
    }
}

impl NodeTrait for RowAppend {}
