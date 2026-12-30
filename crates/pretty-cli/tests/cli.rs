#![allow(clippy::unwrap_used)]

use std::{fs, process::Command};

fn pretty() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pretty"))
}

#[test]
fn check_write_and_repeat() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.cs");
    let source = "class C\n{\nint X;\n}\n";
    fs::write(&path, source).unwrap();
    assert_eq!(
        pretty().arg("--check").arg(&path).status().unwrap().code(),
        Some(1)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    assert!(pretty().arg(dir.path()).status().unwrap().success());
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "class C\n{\n    int X;\n}\n"
    );
    assert!(pretty()
        .arg("--check")
        .arg(dir.path())
        .status()
        .unwrap()
        .success());
}

#[test]
fn invalid_files_are_not_written() {
    let dir = tempfile::tempdir().unwrap();
    for (name, input) in [
        ("invalid.cs", "class C {"),
        ("directive.cs", "#if X\n#endif\n"),
    ] {
        let path = dir.path().join(name);
        fs::write(&path, input).unwrap();
        assert_eq!(pretty().arg(&path).status().unwrap().code(), Some(2));
        assert_eq!(fs::read_to_string(path).unwrap(), input);
    }
}

#[test]
fn respects_gitignore_and_skips_build_outputs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join(".gitignore"), "ignored.cs\n").unwrap();
    fs::write(root.join("ignored.cs"), "invalid {").unwrap();
    fs::create_dir(root.join("obj")).unwrap();
    fs::write(root.join("obj/a.cs"), "invalid {").unwrap();
    assert!(pretty().arg(root).status().unwrap().success());
}

#[test]
fn refuses_invalid_utf8_without_modifying_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("invalid.cs");
    let bytes = [0xff, 0xfe, 0x00];
    fs::write(&path, bytes).unwrap();
    assert_eq!(pretty().arg(&path).status().unwrap().code(), Some(2));
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[cfg(unix)]
#[test]
fn does_not_follow_directory_symlinks_or_write_explicit_symlink() {
    let dir = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    let path = target.path().join("source.cs");
    let source = "class C\n{\nint X;\n}\n";
    fs::write(&path, source).unwrap();
    std::os::unix::fs::symlink(target.path(), dir.path().join("linked")).unwrap();
    let link = dir.path().join("linked.cs");
    std::os::unix::fs::symlink(&path, &link).unwrap();
    assert!(pretty().arg(dir.path()).status().unwrap().success());
    assert_eq!(pretty().arg(&link).status().unwrap().code(), Some(2));
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
}
