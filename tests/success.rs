use assert_cmd::Command;

#[test]
fn minimal_success() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/success");
    
    // delete the output directory if it exists
    let output_path = root_test_path.join("output");
    if output_path.exists() {
        std::fs::remove_dir_all(output_path).unwrap();
    }

    // run the small-data command in the success directory
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.current_dir(root_test_path);
    let _output = cmd.output().unwrap();

    // assert that a new file data.csv was created in ./data/success/output?
    assert!(root_test_path.join("output").join("data.csv").exists());
}