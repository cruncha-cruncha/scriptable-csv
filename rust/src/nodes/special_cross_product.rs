use crate::{
    flow::{
        csv_data::CsvData,
        execution::{Executable, ExecutionHelpers},
        graph::Graph,
        scripting::{CanBuildScript, ScriptBuilder},
        state::DataState,
    },
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
        utils::LinkHelpers,
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::{ValidateNode, ValidationErr},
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
// special func (f, r1, r2) => { ... return true/false; }, and and a (r1, r2) row will only exist in the output if true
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
            PortDescription::new(self.info.id, 2, PortType::Aggregator, ContentDataType::Code),
            PortDescription::new(self.info.id, 3, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for SpecialCrossProduct {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl NodeTrait for SpecialCrossProduct {}

impl Executable for SpecialCrossProduct {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing SpecialCrossProduct node {}", self.info.id);
        let c1_port = self.must_get_link_port(0);
        let c2_port = self.must_get_link_port(1);
        let script_port = self.must_get_link_port(2);
        let output_port = self.must_get_link_port(3);

        let c1_file = state.get_next_csv_data(&c1_port);
        let c2_file = state.get_next_csv_data(&c2_port);
        let all_closed = state.all_queues_closed(&c1_port) && state.all_queues_closed(&c2_port);
        if c1_file.is_none() || c2_file.is_none() {
            if all_closed {
                state.close_queue(&output_port);
                return Ok(true);
            } else {
                state.unread_csv_data(&c1_port);
                state.unread_csv_data(&c2_port);
                return Ok(false);
            }
        }

        let c1_file = c1_file.unwrap();
        let c2_file = c2_file.unwrap();

        let mut script = match state.take_script(&script_port) {
            Some(s) => s,
            None => {
                let mut s = ScriptBuilder::new(self);
                s.add_all_upstream_code(self.info.id, state);
                s.compile().map_err(|e| e.to_string())?;
                s
            }
        };

        let combined_headers = c1_file
            .headers
            .iter()
            .chain(c2_file.headers.iter())
            .cloned()
            .collect::<Vec<_>>();
        let mut csv_data = CsvData::new(&c1_file.name, combined_headers);

        for c1_row in c1_file.rows.iter() {
            for c2_row in c2_file.rows.iter() {
                let c1_table = script.must_get_row_as_table(&c1_file.headers, c1_row);
                let c2_table = script.must_get_row_as_table(&c2_file.headers, c2_row);
                let keep = script
                    .call::<bool>((c1_table, c2_table))
                    .map_err(|e| e.to_string())?;

                if keep {
                    let combined_row = c1_row
                        .iter()
                        .chain(c2_row.iter())
                        .cloned()
                        .collect::<Vec<_>>();
                    csv_data.add_row(combined_row)?;
                }
            }
        }

        // if c1 is multi and c2 is single -> unread c2
        // if c2 is multi and c1 is single -> unread c1
        ExecutionHelpers::unread_single_iff_multi(state, &c1_port, &c2_port);
        ExecutionHelpers::unread_single_iff_multi(state, &c2_port, &c1_port);

        state.add_script(&script_port, script);
        state.add_csv_data(&output_port, csv_data);
        Ok(false)
    }
}
