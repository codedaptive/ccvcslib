pub fn zero_limit_child(name: &str, reason: &str) {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("git_vcs_time_limits::{name}"), "--nocapture"])
        .env("CCVCSLIB_ZERO_LIMIT_CHILD", name)
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "child failed: {stdout}\n{stderr}");
    assert!(stdout.contains(&format!("zero-limit child answered: {name}")), "child did not run: {stdout}");
    assert!(stderr.lines().any(|line| line.starts_with("[ccvcslib] git ")
        && line.contains(" was stopped: ") && line.ends_with(reason)), "unexpected stderr: {stderr}");
}
