use crate::nodes::{
    column_clone::ColumnClone,
    column_delete::ColumnDelete,
    column_number::ColumnNumber,
    column_rename::ColumnRename,
    column_reorder::ColumnReorder,
    column_synthesize::ColumnSynthesize,
    input_file::InputFile,
    input_function::InputFunction,
    input_literal::InputLiteral,
    node::{Node, NodeGenus},
    output_directory::OutputDirectory,
    row_append::RowAppend,
    row_filter::RowFilter,
    row_merge::RowMerge,
    row_sort::RowSort,
    special_cross_product::SpecialCrossProduct,
    special_rename::SpecialRename,
};
use serde::Deserialize;
use std::collections::HashMap;

pub struct Nodes {
    nodes: HashMap<u32, Node>,
}

impl Nodes {
    pub fn get(&self, id: u32) -> Option<&Node> {
        self.nodes.get(&id)
    }
}

pub struct NodesIter<'a> {
    data: Vec<&'a Node>,
    i: usize,
}

impl<'a> Iterator for NodesIter<'a> {
    type Item = &'a Node;
    fn next(&mut self) -> Option<Self::Item> {
        if self.i >= self.data.len() {
            None
        } else {
            self.i += 1;
            Some(&self.data[self.i - 1])
        }
    }
}

impl<'a> IntoIterator for &'a Nodes {
    type Item = &'a Node;
    type IntoIter = NodesIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        NodesIter {
            data: self.nodes.values().collect(),
            i: 0,
        }
    }
}

pub struct NodesBuilder {}

impl NodesBuilder {
    pub fn new() -> Self {
        NodesBuilder {}
    }

    pub fn from_values(&self, value: &serde_json::Value) -> Result<Nodes, String> {
        let nodes = value
            .get("nodes")
            .ok_or("Nodes key is missing")?
            .as_array()
            .ok_or("Nodes must be an array")?;

        let mut typed_nodes: HashMap<u32, Node> = HashMap::with_capacity(nodes.len());
        for node in nodes {
            let typed_node = self.from_value(node.clone())?;
            if typed_nodes.contains_key(&typed_node.id()) {
                return Err(format!("Duplicate node ID found: {}", typed_node.id()));
            }
            typed_nodes.insert(typed_node.id(), typed_node);
        }

        Ok(Nodes { nodes: typed_nodes })
    }

    pub fn from_value(&self, value: serde_json::Value) -> Result<Node, String> {
        let info = value.get("info").ok_or("Node info key is missing")?;
        let genus = info.get("genus").ok_or("Node info genus key is missing")?;
        let genus: NodeGenus = serde_json::from_value(genus.clone()).map_err(|e| e.to_string())?;

        match genus {
            NodeGenus::ColumnClone => {
                let node: ColumnClone = serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::ColumnClone(node))
            }
            NodeGenus::ColumnDelete => {
                let node: ColumnDelete =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::ColumnDelete(node))
            }
            NodeGenus::ColumnNumber => {
                let node: ColumnNumber =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::ColumnNumber(node))
            }
            NodeGenus::ColumnRename => {
                let node: ColumnRename =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::ColumnRename(node))
            }
            NodeGenus::ColumnReorder => {
                let node: ColumnReorder =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::ColumnReorder(node))
            }
            NodeGenus::ColumnSynthesize => {
                let node: ColumnSynthesize =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::ColumnSynthesize(node))
            }
            NodeGenus::InputFile => {
                let node: InputFile = serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::InputFile(node))
            }
            NodeGenus::InputFunction => {
                let node: InputFunction =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::InputFunction(node))
            }
            NodeGenus::InputLiteral => {
                let node: InputLiteral =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::InputLiteral(node))
            }
            NodeGenus::OutputDirectory => {
                let node: OutputDirectory =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::OutputDirectory(node))
            }
            NodeGenus::RowAppend => {
                let node: RowAppend = serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::RowAppend(node))
            }
            NodeGenus::RowFilter => {
                let node: RowFilter = serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::RowFilter(node))
            }
            NodeGenus::RowMerge => {
                let node: RowMerge = serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::RowMerge(node))
            }
            NodeGenus::RowSort => {
                let node: RowSort = serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::RowSort(node))
            }
            NodeGenus::SpecialCrossProduct => {
                let node: SpecialCrossProduct =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::SpecialCrossProduct(node))
            }
            NodeGenus::SpecialRename => {
                let node: SpecialRename =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                Ok(Node::SpecialRename(node))
            }
        }
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct EmptyStruct {}

impl EmptyStruct {
    pub fn new() -> Self {
        EmptyStruct {}
    }
}
