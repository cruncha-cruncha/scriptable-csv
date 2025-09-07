use assert_cmd::Command;
mod common;

#[test]
fn empty_multi_input() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/empty_multi_input");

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
        root_test_path.join("output").read_dir().unwrap().count(),
        0,
        "Output directory is not empty"
    );

    // clean up the output directory
    std::fs::remove_dir_all(&output_path).unwrap();
}
