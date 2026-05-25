use assert_cmd::Command;

#[test]
fn cairn_runs() {
    Command::cargo_bin("cairn").unwrap().assert().success();
}
