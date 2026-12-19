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
fn test_gates_pass_outside_the_repository_root() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let out = Command::new(env!("CARGO_BIN_EXE_poppet"))
        .arg("test")
        .current_dir(dir.path())
        .output()
        .expect("run poppet test");
    assert!(
        out.status.success(),
        "poppet test failed outside the repo:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("ALL QUALIFICATION GATES PASSED"));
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

fn run_sim(step: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_poppet"))
        .args(["sim", "--duration-ms", "20", &format!("--step-ms={step}")])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn poppet sim");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        if child.try_wait().expect("wait").is_some() {
            break;
        }
        if std::time::Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("poppet sim --step-ms={step} did not exit");
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    child.wait_with_output().expect("collect output")
}

#[test]
fn sim_rejects_steps_that_do_not_advance_time() {
    for step in ["0", "-1", "nan", "inf"] {
        let out = run_sim(step);
        assert_eq!(out.status.code(), Some(2), "step {step}");
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("--step-ms must be a positive, finite number"),
            "step {step}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn sim_runs_with_a_positive_step() {
    let out = run_sim("5");
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("Simulation finished cleanly."));
}
