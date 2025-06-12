use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    },
    links::{link::{ContentDataType, LinkPort}, port::{HasPorts, PortDescription, PortType}},
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::{config::Config, validate::ValidateNode},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct RowMerge {
    pub info: NodeInfo,
    pub data: RowMergeData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowMergeData {
    pub code: String,
}

// terminus 0 is the eventual output csv
// terminus 1 specifies unique columns: if none provided, no columns are unique, so there will be at most one output row
// body is the special function (f, r, m) => { ... }
// unlike other functions, return does nothing.
// unlike other functions, r is an object and must use r["column"] notation. It represents the output row.
// cannot have a known column in both r[] AND terminus 1, or at least that doesn't make sense; it's 'merge' value will be effectively discarded.
// m is a function, and can be used to access an array of other rows. You are not limited to r["col_x"] = m("col_x")...; is perfectly legal to do r["col_x"] = m("col_y")...
// m("unique_col") is legal, but will be an array of only one element
// if error_level is "fail" then, cannot have an unknown column in r[], m(), or unique column terminus. Otherwise, unknowns will simply be discarded.
// AN EXAMPLE: summing values in the "point" column might look like: r["point"] = m("point").reduce((a, b) => a + b);

// OR
// could be a special function (name, vals) => { return something;}
// where name is the name of a column, and vals is an array of all values in that column (grouped by a unique set of columns)
// so this function will get called once per header (aka column, aka name) that is not in terminus 1
// YES - do this one

impl HasInfo for RowMerge {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for RowMerge {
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

impl ValidateNode for RowMerge {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();
        let data_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 0))
            .first()
            .map(|x| *x);
        let unique_link = graph
            .links_by_port(&LinkPort::new(self.info.id, 1))
            .first()
            .map(|x| *x);
        let control_links = graph.links_by_port(&LinkPort::new(self.info.id, 2));
        let spawn_links = graph.links_by_port(&LinkPort::new(self.info.id, 3));

        // no control links can be multi-shot
        for link in control_links {
            if link.content.multi_shot {
                errors.push(format!(
                    "Node {} has multi-shot control link, but control links must be single-shot.",
                    self.info.id
                ));
            }
        }

        let data_multi_shot = data_link.map_or(false, |link| link.content.multi_shot);
        let unique_multi_shot = unique_link.map_or(false, |link| link.content.multi_shot);
        let out_multi_shot = data_multi_shot || unique_multi_shot;

        // data can be multi-shot, or unique can be multi-shot, but not both
        if data_multi_shot && unique_multi_shot {
            errors.push(format!(
                "Node {} has both data and unique links as multi-shot, which is not allowed.",
                self.info.id
            ));
        }

        // if any data terminus is multi-shot, then all data spawns must be multi-shot (if it exists)
        for link in spawn_links {
            if link.content.multi_shot != out_multi_shot {
                errors.push(format!(
                    "Spawn link for node {} is not multi-shot, but at least one terminus link is.",
                    self.info.id
                ));
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), Vec<String>> {
        unimplemented!()
    }
}

impl Runnable for RowMerge {
    fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
        unimplemented!()
    }
}

impl NodeTrait for RowMerge {}