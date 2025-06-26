use assert_cmd::Command;
mod common;

#[test]
fn maybe_cyclic() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/maybe_cyclic");

    // run small-data command in the root_test_path
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.current_dir(root_test_path);
    let output = cmd.output().unwrap();

    assert_eq!(output.status.code(), Some(2));

    assert_eq!(
        std::str::from_utf8(&output.stderr).unwrap(),
        "Validation failed:\n  - No start nodes found, graph may be cyclic\n"
    )
}
