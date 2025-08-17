use assert_cmd::Command;
mod common;

// RUST_LOG=trace cargo test --test file_argument_2 -- --nocapture

#[test]
fn file_argument_2() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/file_argument_2");

    // delete the output directory if it exists
    let output_path = root_test_path.join("output");
    if output_path.exists() {
        std::fs::remove_dir_all(&output_path).unwrap();
    }

    // run small-data command in the root_test_path
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.arg("-f").arg("./nested/other-spec.json");
    cmd.current_dir(root_test_path);
    let output = cmd.output().unwrap();
    println!("stdout:\n{}", String::from_utf8_lossy(&output.stdout));
    println!("stderr:\n{}", String::from_utf8_lossy(&output.stderr));

    assert_eq!(output.status.code(), Some(0));

    // clean up the output directory
    std::fs::remove_dir_all(&output_path).unwrap();
}
