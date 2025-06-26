use assert_cmd::Command;
mod common;

#[test]
fn unknown_node() {
    // define the root path for the test
    let root_test_path = std::path::Path::new("./tests/data/unknown_node");

    // run small-data command in the root_test_path
    let mut cmd = Command::cargo_bin("small-data").unwrap();
    cmd.current_dir(root_test_path);
    let output = cmd.output().unwrap();

    assert_eq!(output.status.code(), Some(1));

    assert_eq!(
        std::str::from_utf8(&output.stderr).unwrap(),
        "Error parsing JSON: Error parsing nodes: unknown variant `not_a_genus`, expected one of `column_clone`, `column_delete`, `column_number`, `column_rename`, `column_reorder`, `column_synthesize`, `input_file`, `input_function`, `input_literal`, `output_directory`, `row_append`, `row_filter`, `row_merge`, `row_sort`, `special_cross_product`, `special_rename`\n"
    )
}
