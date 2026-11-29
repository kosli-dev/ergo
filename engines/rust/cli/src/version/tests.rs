use super::*;

const HASH: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn a_commit_gives_the_version_and_the_commit_in_parentheses() {
    assert_eq!(
        line("0.5.0", Some(HASH)),
        format!("ergo 0.5.0 (commit {HASH})\n")
    );
}

#[test]
fn no_commit_gives_just_the_version_with_no_parentheses() {
    assert_eq!(line("0.5.0", None), "ergo 0.5.0\n");
}
