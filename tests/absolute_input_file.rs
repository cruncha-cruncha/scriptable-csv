use assert_cmd::Command;
mod common;

#[test]
fn absolute_input_file() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/absolute_input_file");

    // run small-data command in the root_test_path
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.current_dir(root_test_path);
    let output = cmd.output().unwrap();
    println!("stdout:\n{}", String::from_utf8_lossy(&output.stdout));
    println!("stderr:\n{}", String::from_utf8_lossy(&output.stderr));

    assert_eq!(output.status.code(), Some(2));
}
