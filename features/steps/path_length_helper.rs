use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use super::workflow_helper::get_repo_root;

static CHECKER_BIN: OnceLock<PathBuf> = OnceLock::new();

pub fn build_relative_path(length: usize) -> String {
    let prefix = "dir/";
    let suffix = ".txt";
    let remaining = length
        .checked_sub(prefix.len() + suffix.len())
        .unwrap_or_else(|| panic!("Requested length {length} is too short for fixture path"));
    assert!(
        remaining > 0,
        "Requested length {length} is too short for fixture path"
    );
    let rel_path = format!("{prefix}{}{suffix}", "a".repeat(remaining));
    assert_eq!(
        rel_path.chars().count(),
        length,
        "Expected length {length}, got {}",
        rel_path.chars().count()
    );
    rel_path
}

fn checker_binary() -> &'static Path {
    CHECKER_BIN
        .get_or_init(|| {
            let repo_root = get_repo_root();
            let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
            let status = Command::new(cargo)
                .args(["build", "--quiet", "--locked", "-p", "check-path-lengths"])
                .current_dir(&repo_root)
                .status()
                .expect("Failed to invoke cargo build for check-path-lengths");
            assert!(
                status.success(),
                "cargo build -p check-path-lengths failed with status {status}"
            );

            let target_dir = env::var_os("CARGO_TARGET_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| repo_root.join("target"));
            let bin_name = format!("check-path-lengths{}", env::consts::EXE_SUFFIX);
            let bin_path = target_dir.join("debug").join(bin_name);
            assert!(
                bin_path.exists(),
                "Built check-path-lengths binary not found at {}",
                bin_path.display()
            );
            bin_path
        })
        .as_path()
}

pub fn run_path_length_checker(target: &Path) -> Output {
    let bin = checker_binary();
    Command::new(bin)
        .arg(target)
        .output()
        .unwrap_or_else(|err| panic!("Failed to run {}: {err}", bin.display()))
}
