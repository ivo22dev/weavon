//! Linux reads `/proc`, so a build sandbox without procps also runs the
//! tests.

/// Returns the identifiers of the child processes of `parent`, in ascending
/// order.
#[cfg(target_os = "linux")]
pub(super) fn children(parent: u32) -> Vec<u32> {
    let parent = parent.to_string();
    let mut pids: Vec<u32> = std::fs::read_dir("/proc")
        .unwrap()
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
        .filter(|pid| status(*pid, "PPid").as_deref() == Some(parent.as_str()))
        .collect();
    pids.sort_unstable();
    pids
}

#[cfg(not(target_os = "linux"))]
pub(super) fn children(parent: u32) -> Vec<u32> {
    let output = std::process::Command::new("pgrep")
        .args(["-P", &parent.to_string()])
        .output()
        .unwrap();
    let mut pids: Vec<u32> = String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .filter_map(|pid| pid.parse().ok())
        .collect();
    pids.sort_unstable();
    pids
}

#[cfg(target_os = "linux")]
#[allow(dead_code, reason = "only some test programs read the memory")]
pub(super) fn resident_mib(pid: u32) -> u64 {
    let field = status(pid, "VmRSS").unwrap();
    let kib: u64 = field.trim_end_matches(" kB").parse().unwrap();
    kib >> 10
}

#[cfg(not(target_os = "linux"))]
#[allow(dead_code, reason = "only some test programs read the memory")]
pub(super) fn resident_mib(pid: u32) -> u64 {
    let kib: u64 = ps(pid, "rss=").parse().unwrap();
    kib >> 10
}

/// Linux keeps the first thread a zombie until each other thread is gone
/// from the task list, and only then can the parent read it.
#[cfg(target_os = "linux")]
pub(super) fn reapable(pid: u32) -> bool {
    let Ok(threads) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
        return true;
    };
    threads.count() <= 1 && status(pid, "State").is_none_or(|state| state.starts_with(['Z', 'X']))
}

#[cfg(not(target_os = "linux"))]
pub(super) fn reapable(pid: u32) -> bool {
    let state = ps(pid, "stat=");
    state.is_empty() || state.starts_with('Z')
}

/// Tells if each thread of the process `pid` is stopped by a signal.
#[cfg(target_os = "linux")]
#[allow(dead_code, reason = "only some test programs stop a process")]
pub(super) fn stopped(pid: u32) -> bool {
    std::fs::read_dir(format!("/proc/{pid}/task")).is_ok_and(|mut threads| {
        threads.all(|thread| {
            thread.is_ok_and(|thread| {
                field(&thread.path().join("status"), "State")
                    .is_some_and(|state| state.starts_with('T'))
            })
        })
    })
}

#[cfg(not(target_os = "linux"))]
#[allow(dead_code, reason = "only some test programs stop a process")]
pub(super) fn stopped(pid: u32) -> bool {
    ps(pid, "stat=").starts_with('T')
}

#[cfg(target_os = "linux")]
fn status(pid: u32, name: &str) -> Option<String> {
    field(std::path::Path::new(&format!("/proc/{pid}/status")), name)
}

#[cfg(target_os = "linux")]
fn field(status: &std::path::Path, name: &str) -> Option<String> {
    let text = std::fs::read_to_string(status).ok()?;
    text.lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
        .map(|value| value.trim().to_owned())
}

#[cfg(not(target_os = "linux"))]
fn ps(pid: u32, column: &str) -> String {
    let output = std::process::Command::new("ps")
        .args(["-o", column, "-p", &pid.to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}
