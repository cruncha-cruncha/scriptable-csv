use std::path::Path;

#[derive(Debug, Clone)]
pub struct CsvData {
    pub name: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl CsvData {
    pub fn new(name: &str, headers: Vec<String>) -> Self {
        CsvData {
            name: String::from(name),
            headers,
            rows: Vec::new(),
        }
    }

    pub fn add_row(&mut self, row: Vec<String>) {
        if row.len() != self.headers.len() {
            panic!("Row length does not match headers length");
        }

        self.rows.push(row);
    }

    #[allow(dead_code)]
    pub fn header_index(&self, col: &str) -> Option<usize> {
        self.headers.iter().position(|h| h == col)
    }

    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[allow(dead_code)]
    // get value by row index and column name
    pub fn get_value(&self, row: usize, col: &str) -> Option<&String> {
        let col_index = self.header_index(col)?;
        self.rows.get(row).and_then(|r| r.get(col_index))
    }

    pub fn file_name_from_path(path: &Path) -> Result<String, String> {
        let name = match path.file_name() {
            Some(name) => name,
            None => panic!("Path does not have a file name: {:?}", path),
        };

        let name = match name.to_str() {
            Some(name) => name,
            None => {
                return Err(format!(
                    "Path does not have a valid UTF-8 file name: {:?}",
                    path
                ))
            }
        };

        Ok(name.to_string())
    }

    pub fn read_from_path(path: &Path) -> Result<Self, anyhow::Error> {
        let mut rdr = csv::Reader::from_path(path)?;

        let name = match Self::file_name_from_path(path) {
            Ok(name) => name,
            Err(e) => return Err(anyhow::anyhow!(e)),
        };

        let headers: Vec<String> = rdr.headers()?.iter().map(|s| s.to_string()).collect();

        let mut rows: Vec<Vec<String>> = Vec::new();
        for result in rdr.records() {
            rows.push(result?.iter().map(|s| s.to_string()).collect());
        }

        Ok(CsvData {
            name,
            headers,
            rows,
        })
    }

    pub fn read_from_str(name: &str, content: &str) -> Result<Self, anyhow::Error> {
        let mut rdr = csv::Reader::from_reader(content.as_bytes());

        let headers: Vec<String> = match rdr.headers() {
            Ok(headers) => headers.iter().map(|s| s.to_string()).collect(),
            Err(e) => return Err(anyhow::anyhow!(e)),
        };

        let mut out = CsvData::new(name, headers);

        for result in rdr.records() {
            let record = match result {
                Ok(r) => r,
                Err(e) => return Err(anyhow::anyhow!(format!("Error reading CSV record: {}", e))),
            };
            out.add_row(record.iter().map(|s| s.to_string()).collect());
        }

        Ok(out)
    }

    pub fn write_to_path(&self, path: &Path) -> Result<(), anyhow::Error> {
        let mut wtr = csv::Writer::from_path(path)?;
        wtr.write_record(&self.headers)?;
        for row in &self.rows {
            wtr.write_record(row)?;
        }
        wtr.flush()?;
        Ok(())
    }
}
