use assert_cmd::Command;
mod common;

#[test]
fn missing_input_file_ok() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/missing_input_file_ok");

    // run small-data command in the root_test_path
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.current_dir(root_test_path);
    let output = cmd.output().unwrap();
    println!("stdout:\n{}", String::from_utf8_lossy(&output.stdout));
    println!("stderr:\n{}", String::from_utf8_lossy(&output.stderr));

    assert_eq!(output.status.code(), Some(0));
}
