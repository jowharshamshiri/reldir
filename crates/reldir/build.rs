//! Where the documentation built into the binary is read from: the
//! repository's `docs/` in a checkout, or the copy packaged with the crate --
//! `crates/reldir/docs` is a link to the repository's, which `cargo package`
//! resolves into files.
//!
//! And what `reldir --build-info` says (`build/stamp.rs` holds the rules):
//! `RELDIR_COMMIT`, the commit it is built from (empty when it is no one
//! commit), and, for a release build, `RELDIR_RELEASE_CHANNEL`,
//! `RELDIR_RELEASE_REGISTRY` and `RELDIR_RELEASE_ENVIRONMENT` (empty for any
//! other build).

#[path = "build/stamp.rs"]
mod stamp;

use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let repository = manifest.join("../..");
    let docs = if repository.join("docs/getting-started.md").is_file() {
        repository.join("docs")
    } else {
        manifest.join("docs")
    };
    let docs = docs.canonicalize().expect("the documentation is present");
    println!("cargo:rustc-env=RELDIR_DOCS={}", docs.display());
    println!("cargo:rerun-if-changed={}", docs.display());

    println!("cargo:rerun-if-changed=build/stamp.rs");
    println!("cargo:rerun-if-env-changed={}", stamp::SOURCE_COMMIT);
    for name in stamp::RELEASE_INPUTS {
        println!("cargo:rerun-if-env-changed={name}");
    }
    // The commit is the repository's, in a checkout; a packaged crate has no
    // repository around it, and names only a commit it is given.
    let top =
        if repository.join("Cargo.toml").is_file() && repository.join("crates/reldir").is_dir() {
            repository
        } else {
            manifest
        };
    let given = std::env::var(stamp::SOURCE_COMMIT).ok();
    let commit = stamp::commit_of(&top, given.as_deref()).unwrap_or_else(|e| panic!("{e}"));
    for path in &commit.watch {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    println!(
        "cargo:rustc-env=RELDIR_COMMIT={}",
        commit.named.unwrap_or_default()
    );
    let line =
        stamp::release_line(&|name| std::env::var(name).ok()).unwrap_or_else(|e| panic!("{e}"));
    let (channel, registry, environment) = match line {
        Some(line) => (line.channel, line.registry, line.environment),
        None => Default::default(),
    };
    println!("cargo:rustc-env=RELDIR_RELEASE_CHANNEL={channel}");
    println!("cargo:rustc-env=RELDIR_RELEASE_REGISTRY={registry}");
    println!("cargo:rustc-env=RELDIR_RELEASE_ENVIRONMENT={environment}");
}
