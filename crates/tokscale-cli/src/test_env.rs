//! Panic-safe process environment isolation for CLI unit tests.

use std::ffi::{OsStr, OsString};
use std::path::Path;

/// Restores every environment key first touched through [`Self::set`] or
/// [`Self::remove`].
///
/// SAFETY: callers must keep the guard alive for the whole `#[serial]` test.
/// Environment variables are process-global, so this cannot isolate concurrent
/// tests or child processes that outlive the guarded scope.
pub(crate) struct TestEnvGuard(Vec<(&'static str, Option<OsString>)>);

impl TestEnvGuard {
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }

    pub(crate) fn isolated(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref();
        let mut guard = Self::new();
        guard.set("HOME", root);
        guard.set("XDG_CONFIG_HOME", root.join(".xdg-config"));
        guard.set("TOKSCALE_CONFIG_DIR", root);
        guard
    }

    fn capture(&mut self, key: &'static str) {
        if self.0.iter().any(|(captured, _)| *captured == key) {
            return;
        }
        self.0.push((key, std::env::var_os(key)));
    }

    pub(crate) fn set(&mut self, key: &'static str, value: impl AsRef<OsStr>) {
        self.capture(key);
        unsafe { std::env::set_var(key, value) };
    }

    pub(crate) fn remove(&mut self, key: &'static str) {
        self.capture(key);
        unsafe { std::env::remove_var(key) };
    }
}

impl Drop for TestEnvGuard {
    fn drop(&mut self) {
        for (key, value) in self.0.drain(..).rev() {
            unsafe {
                match value {
                    Some(value) => std::env::set_var(key, value),
                    None => std::env::remove_var(key),
                }
            }
        }
    }
}
