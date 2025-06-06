use std::collections::HashMap;

use crate::setup::{Link::Link, Node::Node};

pub struct Data {
    // TODO
}

pub struct Graph<'a> {
    node_lookup: HashMap<u32, &'a Node>,
    links: Vec<&'a Link>,
}
