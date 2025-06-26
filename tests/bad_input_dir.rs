use assert_cmd::Command;
mod common;

#[test]
fn bad_input_dir() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/bad_input_dir");

    // run small-data command in the root_test_path
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.current_dir(root_test_path);
    let output = cmd.output().unwrap();

    assert_eq!(output.status.code(), Some(2));

    assert_eq!(
        std::str::from_utf8(&output.stderr).unwrap(),
        "Validation failed:\n  - InputFile node (0) is multi-shot and it's file path './data.csv' is not a directory (or can't be found)\n"
    )
}
