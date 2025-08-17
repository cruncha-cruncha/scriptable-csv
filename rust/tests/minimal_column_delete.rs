use crate::common::compare_csvs::compare_csvs;
use assert_cmd::Command;
mod common;

// aka column_reorder, but just the delete part
// the y values of nodes defined in csv-spec.json for this test are intentionally 
// out-of-order: the input_file node is at the bottom (will be executed last)

#[test]
fn minimal_column_delete() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/minimal_column_delete");

    // delete the output directory if it exists
    let output_path = root_test_path.join("output");
    if output_path.exists() {
        std::fs::remove_dir_all(&output_path).unwrap();
    }

    // run small-data command in the root_test_path
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.current_dir(root_test_path);
    let output = cmd.output().unwrap();
    println!("stdout:\n{}", String::from_utf8_lossy(&output.stdout));
    println!("stderr:\n{}", String::from_utf8_lossy(&output.stderr));
    
    assert_eq!(output.status.code(), Some(0));

    // assert that a new file was created, and it matches the expected output
    assert_eq!(
        compare_csvs(
            root_test_path.join("output").join("data.csv"),
            root_test_path.join("expected").join("data.csv"),
        ),
        true,
        "CSV files do not match"
    );

    // clean up the output directory
    std::fs::remove_dir_all(&output_path).unwrap();
}
