use super::{
    Config::Config,
    Link::Link,
    Node::{ Node, NodeData, NodeInfo},
};
use serde_json::Value;

pub fn parse_config(v: &Value) -> Result<Config, String> {
    let config = v.get("config").ok_or("Config not found")?;

    let typed_config: Config = serde_json::from_value(config.clone()).map_err(|e| e.to_string())?;

    Ok(typed_config)
}

pub fn parse_nodes(v: &Value) -> Result<Vec<Node>, String> {
    let nodes = v
        .get("nodes")
        .ok_or("Nodes key is missing")?
        .as_array()
        .ok_or("Nodes must be an array")?;

    let mut typed_nodes: Vec<Node> = Vec::with_capacity(nodes.len());
    for node in nodes {
        // parse info
        let info = node.get("info").ok_or("Node info key is missing")?;
        let typed_info: NodeInfo =
            serde_json::from_value(info.clone()).map_err(|e| e.to_string())?;

        // parse data
        let data = node.get("data").ok_or("Node data key is missing")?;
        let typed_data = NodeData::new(typed_info.genus, data.clone())?;

        // save node
        let typed_node = Node {
            info: typed_info,
            data: typed_data,
        };
        typed_nodes.push(typed_node);
    }

    Ok(typed_nodes)
}

pub fn parse_links(v: &Value) -> Result<Vec<Link>, String> {
    let links = v
        .get("links")
        .ok_or("Links key is missing")?
        .as_array()
        .ok_or("Links must be an array")?;

    let mut typed_links: Vec<Link> = Vec::with_capacity(links.len());
    for link in links {
        let typed_link: Link = serde_json::from_value(link.clone()).map_err(|e| e.to_string())?;
        typed_links.push(typed_link);
    }

    Ok(typed_links)
}
