use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    },
    setup::{
        validate::ValidateNode,
        Config::Config,
        Link::{ContentDataType, PartialLink, PortType},
        Node::{EmptyStruct, NodeInfo},
    },
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnClone {
    pub info: NodeInfo,
    data: EmptyStruct,
}

// terminus 0 = the output csv
// terminus 1 = the csv with header columns that will be cloned
// cloned headers will be suffixed with "_clone", maintain sort order, but exist before all original headers
// so if termins 0 has headers A, B, C
// and terminus 1 has headers A, B, D
// and the global error level is below "fail"
// then the output csv will have headers A_clone, B_clone, A, B, C,

impl ValidateNode for ColumnClone {
    fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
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
                    return Err(format!("ColumnClone: Invalid link {:?}", key));
                }
            }
        }

        Ok(())
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String> {
        // either data terminus 0 or data terminus 1 can be multi_shot, but not both
        let count = links
            .iter()
            .filter(|link| {
                link.content.data_type == ContentDataType::Data
                    && link.end.port_type == PortType::Terminus
                    && link.content.multi_shot
            })
            .count();
        if count > 1 {
            return Err("Cannot have more than one multi_shot data terminus".to_string());
        }

        // if either inputs are multi_shot, then all outputs are multi_shot
        let multi_shot = count > 0;
        for link in links {
            if link.content.data_type == ContentDataType::Data
                && link.end.port_type == PortType::Spawn
                && link.content.multi_shot != multi_shot
            {
                return Err(format!(
                    "ColumnClone: Spawn port {} must match multi_shot status of terminus ports",
                    link.end.port_num
                ));
            }
        }

        Ok(())
    }
}

impl Runnable for ColumnClone {
    fn exec(&self, config: &Config, input_data: &mut Data, graph: &Graph) -> RunnableResult {
        RunnableResult {
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }
}
