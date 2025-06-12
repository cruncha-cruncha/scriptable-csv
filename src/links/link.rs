use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Link {
    pub content: LinkContent,
    pub start: LinkPort,
    pub end: LinkPort,
}

#[derive(Deserialize, Clone, Debug)]
pub struct LinkContent {
    pub multi_shot: bool,
    pub data_type: ContentDataType,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ContentDataType {
    Data,
    Control,
}

#[derive(Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LinkPort {
    pub node_id: u32,
    pub port_num: u32,
}

impl LinkPort {
    pub fn new(node_id: u32, port_num: u32) -> Self {
        LinkPort { node_id, port_num }
    }
    
    pub fn key(&self) -> String {
        format!("lp-{}-{}", self.node_id, self.port_num)
    }
}

