use crate::links::link::{ContentDataType, LinkPort};
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct PortDescription {
    pub node_id: u32,
    pub port_num: u32,
    pub port_type: PortType,
    pub data_type: ContentDataType,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PortType {
    Spawn,      // any number of links can start here
    Terminus,   // only one link can end here
    OneShot,    // only one single_shot link can end here
    Aggregator, // any number of links can end here
}

impl PortDescription {
    pub fn new(
        node_id: u32,
        port_num: u32,
        port_type: PortType,
        data_type: ContentDataType,
    ) -> Self {
        PortDescription {
            node_id,
            port_num,
            port_type,
            data_type,
        }
    }
}

impl Into<LinkPort> for PortDescription {
    fn into(self) -> LinkPort {
        LinkPort {
            node_id: self.node_id,
            port_num: self.port_num,
        }
    }
}

impl Into<LinkPort> for &PortDescription {
    fn into(self) -> LinkPort {
        LinkPort {
            node_id: self.node_id,
            port_num: self.port_num,
        }
    }
}

pub trait HasPorts {
    fn get_ports(&self) -> Vec<PortDescription>;
    fn get_port(&self, link_port: &LinkPort) -> Option<PortDescription> {
        self.get_ports()
            .into_iter()
            .find(|port| port.node_id == link_port.node_id && port.port_num == link_port.port_num)
    }
    fn must_get_link_port(&self, port_num: u32) -> LinkPort {
        self.get_ports()
            .into_iter()
            .find(|port| port.port_num == port_num)
            .map(|port| port.into())
            .expect(&format!("Port {} not found", port_num,))
    }
}
