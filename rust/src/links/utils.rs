use crate::{
    flow::graph::Graph,
    links::{
        link::{ContentDataType, Link, LinkPort},
        port::PortType,
    },
    nodes::node::NodeTrait,
    setup::validate::{ValidationErr, ValidationErrLocation},
};

#[derive(Debug)]
pub struct Links {
    links: Vec<Link>,
}

impl Links {
    pub fn from_vec(links: Vec<Link>) -> Self {
        Links { links }
    }

    pub fn by_node(&self, node_id: u32) -> Vec<&Link> {
        self.links
            .iter()
            .filter(|link| link.start.node_id == node_id || link.end.node_id == node_id)
            .collect()
    }

    pub fn by_port(&self, port: &LinkPort) -> Vec<&Link> {
        self.links
            .iter()
            .filter(|link| link.start == *port || link.end == *port)
            .collect()
    }
}

pub struct LinksIter<'a> {
    data: &'a Links,
    i: usize,
}

impl<'a> Iterator for LinksIter<'a> {
    type Item = &'a Link;
    fn next(&mut self) -> Option<Self::Item> {
        if self.i >= self.data.links.len() {
            None
        } else {
            self.i += 1;
            Some(&self.data.links[self.i - 1])
        }
    }
}

impl<'a> IntoIterator for &'a Links {
    type Item = &'a Link;
    type IntoIter = LinksIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        LinksIter { data: self, i: 0 }
    }
}

pub struct LinksBuilder {}

impl LinksBuilder {
    pub fn new() -> Self {
        LinksBuilder {}
    }

    pub fn from_values(&self, value: &serde_json::Value) -> Result<Links, String> {
        let links = value
            .get("links")
            .ok_or("Links key is missing")?
            .as_array()
            .ok_or("Links must be an array")?;

        let mut typed_links: Vec<Link> = Vec::with_capacity(links.len());
        for link in links {
            let typed_link: Link =
                serde_json::from_value(link.clone()).map_err(|e| e.to_string())?;
            typed_links.push(typed_link);
        }

        Ok(Links { links: typed_links })
    }
}

pub struct LinkHelpers {}

impl LinkHelpers {
    // at most one data input port can be multi-shot
    pub fn max_one_multi_shot_data_input(
        node: &dyn NodeTrait,
        graph: &Graph,
    ) -> Result<(), ValidationErr> {
        let num_multi = node
            .get_ports()
            .iter()
            .filter(|p| {
                // No need to worry about OneShot links: they are by definition not multi
                return (p.port_type == PortType::Terminus || p.port_type == PortType::Aggregator)
                    && p.data_type == ContentDataType::Data;
            })
            .flat_map(|p| graph.links_by_port(&p.into()))
            .map(|l| l.content.multi_shot)
            .filter(|multi| *multi)
            .count();

        log::trace!(
            "Found {} multi-shot incoming data links for node {}",
            num_multi,
            node.get_info().id
        );
        if num_multi > 1 {
            return Err(ValidationErr {
                message: format!(
                    "Node {} ({:?}) can only support one incoming multi-shot data link, found {}.",
                    node.get_info().id,
                    node.get_info().genus,
                    num_multi,
                ),
                location: ValidationErrLocation::Node {
                    node: true,
                    node_id: node.get_info().id,
                },
            });
        }

        Ok(())
    }

    // all data output ports must be multi-shot if any data input port is multi-shot
    // all data output ports must be single-shot if no data input port is multi-shot
    pub fn multi_out_iff_in(node: &dyn NodeTrait, graph: &Graph) -> Result<(), ValidationErr> {
        let some_multi_in = node
            .get_ports()
            .iter()
            .filter(|p| {
                return (p.port_type == PortType::Terminus || p.port_type == PortType::Aggregator)
                    && p.data_type == ContentDataType::Data;
            })
            .flat_map(|p| graph.links_by_port(&p.into()))
            .map(|l| l.content.multi_shot)
            .any(|multi| multi);

        let bad = node
            .get_ports()
            .iter()
            .filter(|p| {
                return p.port_type == PortType::Spawn && p.data_type == ContentDataType::Data;
            })
            .flat_map(|p| graph.links_by_port(&p.into()))
            .filter(|l| l.content.multi_shot != some_multi_in)
            .count();

        log::trace!(
            "Found {} bad links (some_multi_in is {}) for node {}",
            bad,
            some_multi_in,
            node.get_info().id
        );
        if bad > 0 {
            if some_multi_in {
                return Err(ValidationErr{ message: format!(
                    "Node {} ({:?}) has some incoming multi-shot data, but some outgoing data is not.",
                    node.get_info().id,
                    node.get_info().genus,
                ), location: ValidationErrLocation::Node{
                    node: true,
                    node_id: node.get_info().id
                }});
            } else {
                return Err(ValidationErr{ message: format!(
                    "Node {} ({:?}) has only single-shot data incoming, but some outgoing data is multi-shot.",
                    node.get_info().id,
                    node.get_info().genus,
                ), location: ValidationErrLocation::Node{
                    node: true,
                    node_id: node.get_info().id
                } });
            }
        }

        Ok(())
    }
}
