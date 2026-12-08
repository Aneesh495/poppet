//! End-to-end checks for the `poppet run` command line.
//!
//! Copyright (c) 2026 Aneesh Krishna Parthasarathy
//! Licensed under the ISC License.

use std::io::Write;
use std::process::Command;

fn run_kernel(source: &str) -> std::process::Output {
    let mut file = tempfile::Builder::new()
        .suffix(".b98")
        .tempfile()
        .expect("create temp kernel");
    file.write_all(source.as_bytes()).expect("write temp kernel");
    Command::new(env!("CARGO_BIN_EXE_poppet"))
        .args(["run", "--max-cycles", "500"])
        .arg(file.path())
        .output()
        .expect("run poppet")
}

#[test]
fn run_returns_q_exit_code() {
    let out = run_kernel("7q");
    assert_eq!(out.status.code(), Some(7));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Final VM State: Halted"));

    // Codes above 9 come from arithmetic, e.g. 5 * 9 = 45.
    assert_eq!(run_kernel("59*q").status.code(), Some(45));
}

#[test]
fn run_exits_zero_on_halt_and_on_cycle_budget() {
    assert_eq!(run_kernel("@").status.code(), Some(0));
    // An endless control loop stops at the cycle budget; that is the normal
    // way kernels in kernels/ finish, so it is not an error.
    let out = run_kernel(">");
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Final VM State: Timeout"));
}
