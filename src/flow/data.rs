pub struct Data {
    files: Vec<CSVData>,
}

impl Data {
    pub fn new() -> Self {
        Data { files: Vec::new() }
    }

    pub fn concat(&mut self, other: Data) {
        self.files.extend(other.files);
    }

    pub fn add(&mut self, file: CSVData) {
        self.files.push(file);
    }

    pub fn by_link_port(&self, key: &str) -> Option<&CSVData> {
        for file in &self.files {
            match file.get_link_port() {
                Some(link_port) => {
                    if link_port == key {
                        return Some(file);
                    }
                }
                None => {}
            }
        }
        None
    }

    pub fn by_name(&self, name: &str) -> Option<&CSVData> {
        for file in &self.files {
            if file.get_name() == name {
                return Some(file);
            }
        }
        None
    }
}

pub struct CSVData {
    name: String,
    link_port: Option<String>,
    headers: csv::StringRecord,
    rows: Vec<csv::StringRecord>,
}

impl CSVData {
    pub fn new(name: &str, link_port: &str, headers: csv::StringRecord) -> Self {
        CSVData {
            name: String::from(name),
            link_port: Some(String::from(link_port)),
            headers: headers,
            rows: Vec::new(),
        }
    }

    pub fn clone(&self) -> Self {
        CSVData {
            name: self.name.clone(),
            link_port: None,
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
            link_port: None,
            headers,
            rows,
        })
    }

    pub fn len(&self) -> usize {
        return self.rows.len();
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_link_port(&self) -> Option<&str> {
        if self.link_port.is_some() {
            return Some(&self.link_port.as_ref().unwrap());
        }
        None
    }

    pub fn get_headers(&self) -> csv::StringRecord {
        self.headers.clone()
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

    pub fn set_link_port(&mut self, link_port: String) {
        self.link_port = Some(link_port);
    }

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
