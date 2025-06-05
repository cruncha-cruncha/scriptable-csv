use crate::{
    flow::{context::{AddContext, ContextBuilder}, data::Data, execute::{ExecFailure, ExecParams, ExecSuccess, Execute}},
    setup::{
        validate::ValidateNode,
        Link::{ContentDataType, Link, PartialLink, PortType},
        Node::Node,
    },
};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnClone {}

// terminus 0 = the output csv
// terminus 1 = the csv with header columns that will be cloned
// cloned headers will be suffixed with "_clone", maintain sort order, but exist before all original headers
// so if termins 0 has headers A, B, C
// and terminus 1 has headers A, B, D
// and the global error level is below "fail"
// then the output csv will have headers A_clone, B_clone, A, B, C,

impl ValidateNode for ColumnClone {
    fn validate_ports(&self, links: &[PartialLink]) -> bool {
        for link in links {
            let key = (
                link.content.data_type,
                link.end.port_type,
                link.end.port_num.as_str(),
            );
            match key {
                (ContentDataType::Data, PortType::Terminus, "0") => {}
                (ContentDataType::Data, PortType::Terminus, "1") => {}
                (ContentDataType::Data, PortType::Spawn, "0") => {}
                _ => {
                    return false;
                }
            }
        }

        true
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> bool {
        // either data terminus 0 or data terminus 1 can be multi_shot, but not both
        let multi_shot_0 = links
            .iter()
            .find(|link| {
                link.content.data_type == ContentDataType::Data
                    && link.end.port_type == PortType::Terminus
                    && link.end.port_num == "0"
            })
            .map(|link| link.content.multi_shot)
            .unwrap_or(false);
        let multi_shot_1 = links
            .iter()
            .find(|link| {
                link.content.data_type == ContentDataType::Data
                    && link.end.port_type == PortType::Terminus
                    && link.end.port_num == "1"
            })
            .map(|link| link.content.multi_shot)
            .unwrap_or(false);
        if multi_shot_0 && multi_shot_1 {
            return false;
        }

        // if either inputs are multi_shot, then all outputs are multi_shot
        let multi_shot = multi_shot_0 || multi_shot_1;
        for link in links {
            if link.content.data_type == ContentDataType::Data
                && link.end.port_type == PortType::Spawn
                && link.content.multi_shot != multi_shot
            {
                return false;
            }
        }

        true
    }

    fn validate_data(&self) -> bool {
        true
    }

    fn validate_js(&self) -> bool {
        true
    }
}

impl AddContext for ColumnClone {
    fn add_context(
        &self,
        node_lookup: &HashMap<u32, &Node>,
        links: &[Link],
        builder: &mut ContextBuilder,
    ) {
        // TODO: we need a way to get the node id down here
        // reorganize the node struct to do this?
        // duplicate node_id in this struct?
        // always pass the info when calling something on this node?
        // maybe read in the node to some struct, and then refactor every node into another struct
        // two traits? one without node_id, one with node_id?

        let info = node_lookup
            .get(&self.info().id)
            .expect("Node not found in lookup")
            .info();

        builder.add_node_definition(
            &self.info(),
            vec!["ColumnClone".to_string()],
        );
    }
}

impl Execute for ColumnClone {
    fn dry_run(
        &self,
        params: ExecParams,
    ) -> Result<ExecSuccess, ExecFailure> {
        // TODO
        Ok(ExecSuccess { data: HashMap::new(), warnings: vec![] })
    }

    fn execute(
        &self,
        params: ExecParams,
    ) -> Result<ExecSuccess, ExecFailure> {
        Ok(ExecSuccess { data: HashMap::new(), warnings: vec![] })
    }
}
