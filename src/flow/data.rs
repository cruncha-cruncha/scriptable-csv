use std::collections::HashMap;

use crate::links::link::LinkPort;

#[derive(Debug)]
pub struct Data {
    data: HashMap<String, Vec<CSVData>>,
}

impl Data {
    pub fn new() -> Self {
        Data {
            data: HashMap::new(),
        }
    }

    pub fn concat(&mut self, other: Data) {
        self.data.extend(other.data);
    }

    pub fn add_file(&mut self, link_port: &LinkPort, file: CSVData) {
        self.data
            .entry(link_port.key())
            .or_insert_with(Vec::new)
            .push(file);
    }

    pub fn has_entry(&self, link_port: &LinkPort) -> bool {
        self.data.contains_key(&link_port.key())
    }

    pub fn get_iter<'a>(&'a self, link_port: &LinkPort) -> DataEntryIter<'a> {
        let data = self
            .data
            .get(&link_port.key())
            .map(|v| v.as_slice())
            .unwrap_or(&[]);
        DataEntryIter { data, i: 0 }
    }
}

pub struct DataEntryIter<'a> {
    data: &'a [CSVData],
    i: usize,
}

impl<'a> Iterator for DataEntryIter<'a> {
    type Item = &'a CSVData;
    fn next(&mut self) -> Option<Self::Item> {
        if self.i >= self.data.len() {
            None
        } else {
            self.i += 1;
            Some(&self.data[self.i - 1])
        }
    }
}

#[derive(Debug)]
pub struct CSVData {
    name: String,
    headers: csv::StringRecord,
    rows: Vec<csv::StringRecord>,
}

impl CSVData {
    pub fn new(name: &str, headers: csv::StringRecord) -> Self {
        CSVData {
            name: String::from(name),
            headers: headers,
            rows: Vec::new(),
        }
    }

    pub fn clone(&self) -> Self {
        CSVData {
            name: self.name.clone(),
            headers: self.headers.clone(),
            rows: Vec::new(),
        }
    }

    pub fn from_path(path: &str) -> Result<Self, csv::Error> {
        let mut rdr = csv::Reader::from_path(path)?;
        let headers = rdr.headers()?.clone();
        let mut rows = Vec::new();
        for result in rdr.records() {
            rows.push(result?);
        }

        Ok(CSVData {
            name: String::from(path),
            headers,
            rows,
        })
    }

    pub fn len(&self) -> usize {
        return self.rows.len();
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn headers(&self) -> &csv::StringRecord {
        &self.headers
    }

    // pub fn set_headers(&mut self, headers: csv::StringRecord) {
    //     self.headers = headers;
    // }

    pub fn add_row(&mut self, row: csv::StringRecord) {
        self.rows.push(row);
    }

    // pub fn replace_row(&mut self, i: usize, row: csv::StringRecord) -> bool {
    //     if i < 0 {
    //         return false; // invalid index
    //     } else if self.rows.len() >= i {
    //         self.rows[i-1] = row;
    //         return true;
    //     }
    //     false
    // }

    pub fn get_row(&self, i: usize) -> Option<&csv::StringRecord> {
        if self.rows.len() >= i {
            return Some(&self.rows[i - 1]);
        }
        None
    }
}

pub struct CSVDataIter<'a> {
    data: &'a CSVData,
    i: usize,
}

impl<'a> Iterator for CSVDataIter<'a> {
    type Item = &'a csv::StringRecord;
    fn next(&mut self) -> Option<Self::Item> {
        if self.i >= self.data.rows.len() {
            None
        } else {
            self.i += 1;
            Some(&self.data.rows[self.i - 1])
        }
    }
}

impl<'a> IntoIterator for &'a CSVData {
    type Item = &'a csv::StringRecord;
    type IntoIter = CSVDataIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        CSVDataIter { data: self, i: 0 }
    }
}
