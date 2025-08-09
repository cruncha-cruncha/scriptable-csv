use crate::{
    flow::{graph::Graph, scripting::CanBuildScript},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType}, utils::LinkHelpers,
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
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

// output csv always has headers from both csvs; all headers from terminus 0 then all from terminus 1
// all rows from terminus 0 are always included in the output, can filter out non-matches later if desired
// special func (f, r1, r2) => { ... return true/false; }, and r2 will only be included if true
// instead of using r("column") to get values for this row, use r1("column") and r2("column")

impl HasInfo for SpecialCrossProduct {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl CanBuildScript for SpecialCrossProduct {
    fn fn_name(&self) -> String {
        "product".to_string()
    }
    fn fn_params(&self) -> Vec<String> {
        vec!["row_1".to_string(), "row_2".to_string()]
    }
    fn fn_code(&self) -> String {
        self.data.code.clone()
    }
}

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
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl NodeTrait for SpecialCrossProduct {}
