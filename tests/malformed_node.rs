use assert_cmd::Command;
mod common;

#[test]
fn malformed_node() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/malformed_node");

    // run small-data command in the root_test_path
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.current_dir(root_test_path);
    let output = cmd.output().unwrap();

    assert_eq!(output.status.code(), Some(1));

    assert_eq!(
        std::str::from_utf8(&output.stderr).unwrap(),
        "Error parsing JSON: Error parsing nodes: Node info genus key is missing\n"
    )
}
