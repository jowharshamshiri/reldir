//! `reldir --build-info`: what the program is, as the release builder and a
//! release's checks read it.

use assert_cmd::Command;
use std::path::Path;
use std::process::Command as Process;

/// The repository the tests build reldir from: its top, two folders above
/// this crate.
fn repository() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// The commit this test's reldir names: the checkout's, when it holds
/// nothing uncommitted and the build was given no commit of its own.
fn checkout_commit() -> Option<String> {
    let git = |args: &[&str]| {
        let out = Process::new("git")
            .arg("-C")
            .arg(repository())
            .args(args)
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8(out.stdout).unwrap().trim().to_owned())
    };
    let given = std::env::var("RELDIR_SOURCE_COMMIT")
        .ok()
        .filter(|commit| !commit.is_empty());
    if given.is_some() {
        return given;
    }
    let head = git(&["rev-parse", "--verify", "HEAD^{commit}"])?;
    git(&["status", "--porcelain", "--untracked-files=normal"])?
        .is_empty()
        .then_some(head)
}

#[test]
fn build_info_names_the_program_its_version_and_commit() {
    // Built by the tests, with no release line: nothing names a channel.
    let out = Command::cargo_bin("reldir")
        .unwrap()
        .arg("--build-info")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let commit = match checkout_commit() {
        Some(commit) => format!("\"{commit}\""),
        None => "null".to_owned(),
    };
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "{{\"program\":\"reldir\",\"version\":\"{}\",\"commit\":{commit},\"release\":null}}\n",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert!(
        out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn build_info_is_asked_for_alone() {
    let out = Command::cargo_bin("reldir")
        .unwrap()
        .args(["--build-info", "check"])
        .output()
        .unwrap();
    assert!(
        !out.status.success(),
        "--build-info beside a command was not refused"
    );
    assert!(
        !String::from_utf8_lossy(&out.stdout).contains("\"program\""),
        "it answered anyway"
    );
}
