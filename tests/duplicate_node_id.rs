use crate::common::compare_csvs::compare_csvs;
use assert_cmd::Command;
mod common;

#[test]
fn duplicate_node_id() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/duplicate_node_id");

    // run small-data command in the root_test_path
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.current_dir(root_test_path);
    let output = cmd.output().unwrap();

    println!("Command output: {:?}", output);

    assert_eq!(output.status.code(), Some(1));

    assert_eq!(
        std::str::from_utf8(&output.stderr).unwrap(),
        "Error parsing JSON: Error parsing nodes: Duplicate node ID found: 0\n"
    )
}
