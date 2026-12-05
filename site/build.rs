//! Build provenance for the footer, as X_eTaL-demos' pages show it: the
//! build host, this repository's short commit, the build time, and the
//! pinned X_eTaL and X_eTaL-libraries commits.

use std::process::Command;

fn run(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

fn pin(file: &str) -> String {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    match text.trim() {
        "" => "unknown".into(),
        c => c.chars().take(7).collect(),
    }
}

fn main() {
    println!("cargo:rustc-env=BUILD_SHA={}", run("git", &["rev-parse", "--short", "HEAD"]));
    println!("cargo:rustc-env=BUILD_HOST={}", run("hostname", &["-s"]));
    println!("cargo:rustc-env=BUILD_TIMESTAMP={}", run("date", &["-u", "+%Y%m%dT%H%M%S"]));
    println!("cargo:rustc-env=XETAL_SHA={}", pin("../XETAL_COMMIT"));
    println!("cargo:rustc-env=LIBRARIES_SHA={}", pin("../LIBRARIES_COMMIT"));
    println!("cargo:rustc-env=DATA_STRUCTURES_SHA={}", pin("../DATA_STRUCTURES_COMMIT"));
    println!("cargo:rerun-if-changed=../XETAL_COMMIT");
    println!("cargo:rerun-if-changed=../LIBRARIES_COMMIT");
    println!("cargo:rerun-if-changed=../DATA_STRUCTURES_COMMIT");
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/logs/HEAD");
}
