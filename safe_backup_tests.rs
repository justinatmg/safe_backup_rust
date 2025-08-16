use std::fs;
use std::io::Write;

use safe_backup::{backup_file, delete_file, read_to_string, restore_file, sanitize_basename};

#[test]
fn test_backup_restore_delete_valid() {
    let fname = "sample.txt";
    let mut f = fs::File::create(fname).unwrap();
    writeln!(f, "hello world").unwrap();

    let bak = backup_file(fname).expect("backup failed");
    assert!(bak.exists());

    let trashed = delete_file(fname).expect("delete failed");
    assert!(trashed.exists());
    assert!(!std::path::Path::new(fname).exists());

    let restored = restore_file(fname).expect("restore failed");
    assert!(restored.exists());

    let s = read_to_string(fname).expect("read failed");
    assert!(s.contains("hello world"));
}

#[test]
fn test_malicious_filename_traversal() {
    assert!(sanitize_basename("../../etc/passwd").is_err());
    assert!(sanitize_basename("subdir/evil.txt").is_err());
    assert!(sanitize_basename("normal..evil").is_err());
}

#[test]
fn test_backup_overwrite_protection() {
    let fname = "data.txt";
    let mut f = fs::File::create(fname).unwrap();
    writeln!(f, "payload").unwrap();

    let first = backup_file(fname).expect("backup 1 failed");
    assert!(first.exists());

    let second = backup_file(fname);
    assert!(second.is_err());
}
