//! Exact system roots, not entire system subtrees.

// Fork src/utils.ts:45-49 lists every spelling; the literal check uses all of them on every platform, while
// `sensitive_system_paths` keeps only this platform's for the realpath set.
pub(super) const SENSITIVE_PATHS: &[&str] = &[
    "/", "/etc", "/usr", "/bin", "/sbin", "/var", "/tmp", "/dev", "/proc", "/sys",
    "/root", "/boot", "/lib", "/lib64", "/opt", "c:\\", "c:\\windows", "c:\\windows\\system32",
];
