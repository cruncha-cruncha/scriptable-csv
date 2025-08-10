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

    pub fn add_row(&mut self, row: Vec<String>) -> Result<(), String> {
        if row.len() != self.headers.len() {
            return Err(format!("Row length does not match headers length"));
        }

        self.rows.push(row);
        Ok(())
    }

    pub fn must_get_header_index(&self, col: &str) -> usize {
        self.headers
            .iter()
            .position(|h| h == col)
            .expect(&format!("Header '{}', not found", col))
    }

    pub fn file_name_from_path(path: &Path) -> Result<String, String> {
        let name = path
            .file_name()
            .ok_or(format!("Path does not have a file name: {:?}", path))?;

        let name = name.to_str().ok_or(format!(
            "Path does not have a valid UTF-8 file name: {:?}",
            path
        ))?;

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
            out.add_row(record.iter().map(|s| s.to_string()).collect())
                .map_err(|e| anyhow::anyhow!(format!("Error adding row to CsvData: {}", e)))?;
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
