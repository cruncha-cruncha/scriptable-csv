use crate::links::link::{Link, LinkPort};

pub struct Links {
    links: Vec<Link>,
}

impl Links {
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
