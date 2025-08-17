use std::path::PathBuf;

#[allow(dead_code)]
pub fn compare_csvs(f1: PathBuf, f2: PathBuf) -> bool {
    // try to read the first file
    let mut rdr1 = match csv::Reader::from_path(f1) {
        Ok(rdr) => rdr,
        Err(_) => return false,
    };

    // try to read the second file
    let mut rdr2 = match csv::Reader::from_path(f2) {
        Ok(rdr) => rdr,
        Err(_) => return false,
    };

    // compare headers
    if rdr1.headers().unwrap() != rdr2.headers().unwrap() {
        return false;
    }

    // compare records
    for (record1, record2) in rdr1.records().zip(rdr2.records()) {
        match (record1, record2) {
            (Ok(r1), Ok(r2)) => {
                if r1 != r2 {
                    return false;
                }
            }
            _ => return false, // if any record fails to read, return false
        }
    }

    // check if any records left
    if rdr1.records().count() != rdr2.records().count() {
        return false;
    }

    true
}