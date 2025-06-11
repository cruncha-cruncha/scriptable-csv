use super::validate::ValidateLink;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Link {
    pub content: LinkContent,
    pub start: LinkPort,
    pub end: LinkPort,
}

#[derive(Debug)]
pub struct PartialLink<'a> {
    pub content: &'a LinkContent,
    pub end: &'a LinkPort,
}

#[derive(Deserialize, Clone, Debug)]
pub struct LinkContent {
    pub multi_shot: bool,
    pub data_type: ContentDataType,
}

#[derive(Deserialize, Clone, Debug)]
pub struct LinkPort {
    pub node_id: u32,
    pub port_type: PortType, // 'spawn', 'terminus', or 'aggregator'
    pub port_num: String,    // '0', '1', '2', etc. is combined with port_type
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ContentDataType {
    Data,
    Control,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PortType {
    Spawn,
    Terminus,
    Aggregator,
}

impl Link {
    pub fn to_partial(&self, node_id: u32) -> Option<PartialLink> {
        if self.start.node_id == node_id {
            return Some(PartialLink {
                content: &self.content,
                end: &self.start,
            });
        } else if self.end.node_id == node_id {
            return Some(PartialLink {
                content: &self.content,
                end: &self.end,
            });
        }
        None
    }
}

impl ValidateLink for Link {
    fn validate_no_loop(&self) -> Result<(), String> {
        // no self references
        if self.start.node_id == self.end.node_id {
            return Err(String::from(
                "Link cannot reference the same node for both start and end.",
            ));
        }
        Ok(())
    }

    fn validate_direction(&self) -> Result<(), String> {
        // data_type, multi_shot, start.port_type, and end.port_type, make sense
        // multi_shot may not work with the node, but that's validated later on
        let key = (
            self.content.data_type,
            self.content.multi_shot,
            self.start.port_type,
            self.end.port_type,
        );
        match key {
            (ContentDataType::Data, true, PortType::Spawn, PortType::Terminus) => {}
            (ContentDataType::Data, true, PortType::Spawn, PortType::Aggregator) => {}
            (ContentDataType::Data, false, PortType::Spawn, PortType::Terminus) => {}
            (ContentDataType::Data, false, PortType::Spawn, PortType::Aggregator) => {}
            (ContentDataType::Control, false, PortType::Spawn, PortType::Terminus) => {}
            (ContentDataType::Control, false, PortType::Spawn, PortType::Aggregator) => {}
            _ => {
                return Err(format!(
                    "Invalid link direction: {:?} with multi_shot: {}, start: {:?}, end: {:?}",
                    self.content.data_type, self.content.multi_shot, self.start, self.end
                ))
            }
        }

        Ok(())
    }
}

impl LinkPort {
    pub fn key(&self) -> String {
        format!("lp-{}-{:?}-{}", self.node_id, self.port_type, self.port_num)
    }
}