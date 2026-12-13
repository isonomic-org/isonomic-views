// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn ids(line: &str) -> Vec<&'static str> {
    scan_line(line).into_iter().map(|r| r.id).collect()
}

#[test]
fn each_kind_of_leak_gives_one_finding() {
    let key = format!("{}RSA PRIVATE {}", "-----BEGIN ", "KEY-----");
    let cases = [
        (key.as_str(), "private-key"),
        ("id = AKIAABCDEFGHIJKLMNOP", "access-key"),
        (
            "token: ghp_abcdefghijklmnopqrstuvwxyz0123456789",
            "access-key",
        ),
        ("the account 123456789012 holds it", "account-number"),
        ("arn:x:iam::123456789012:role/r", "account-number"),
        ("copy it to s3://bucket/key", "storage-address"),
        ("gs://bucket/data.csv", "storage-address"),
        ("see /Users/someone/notes.md", "home-path"),
        ("cd /home/someone/work", "home-path"),
        (r"C:\Users\someone\file.txt", "home-path"),
    ];
    for (line, want) in cases {
        assert_eq!(ids(line), [want], "{line}");
    }
}

#[test]
fn plain_text_gives_none() {
    for line in [
        "A plain paragraph about views and their state.",
        "https://example.test/a?b=1 and mailto:a@example.test",
        "git+https://example.test/repo and file:///etc/passwd",
        "const T0: f64 = 1_794_699_000.0; // 123456789012, a plain number",
        "the account has 1234567890123 rows",
        "the account id is abc123456789012",
        "/home/ alone, and /Users without a name",
        "AKIA alone, and ghp_short",
        "sha256 3f2a9b0c1d2e3f405162738495a6b7c8d9e0f10213243546",
    ] {
        assert_eq!(ids(line), Vec::<&str>::new(), "{line}");
    }
}

#[test]
fn a_finding_names_the_place_and_rule_never_the_text() {
    let found = scan_text("notes.md", "fine\nsee /home/someone/x\n");
    assert_eq!(
        found,
        ["notes.md:2: home-path (an absolute path into someone's home folder)"]
    );
}

#[test]
fn the_branch_name_and_pull_request_text_are_read() {
    let event = r#"{"pull_request": {"title": "Fix s3://b/k", "body": "ok\n/home/someone/x"}}"#;
    let found = scan_change(Some("fix/account-123456789012".into()), Some(event.into()));
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found[0].starts_with("branch name:1: account-number"));
    assert!(found[1].starts_with("pull request title:1: storage-address"));
    assert!(found[2].starts_with("pull request body:2: home-path"));
    assert!(scan_change(None, None).is_empty());
}

#[test]
fn the_repository_is_clean() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let (read, found) = scan_tree(root);
    assert!(read > 100, "read {read} files");
    assert!(found.is_empty(), "{found:#?}");
}
