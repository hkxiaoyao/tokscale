use std::ffi::{OsStr, OsString};
use std::path::Path;

/// Restores process environment variables when the test exits, including panics.
///
/// Every variable a test mutates must be listed in [`EnvGuard::capture`]. The
/// guard restores the captured values on both normal return and panic; callers
/// that mutate process-global environment should also use a serial test.
pub(crate) struct EnvGuard(Vec<(&'static str, Option<OsString>)>);

impl EnvGuard {
    pub(crate) fn capture(keys: &[&'static str]) -> Self {
        Self(
            keys.iter()
                .map(|key| (*key, std::env::var_os(key)))
                .collect(),
        )
    }

    /// Capture and pin the config root used by filesystem-writing tests.
    pub(crate) fn config_dir(path: &Path) -> Self {
        let mut guard = Self::capture(&["TOKSCALE_CONFIG_DIR"]);
        guard.set("TOKSCALE_CONFIG_DIR", path);
        guard
    }

    pub(crate) fn set(&mut self, key: &str, value: impl AsRef<OsStr>) {
        unsafe { std::env::set_var(key, value) };
    }

    pub(crate) fn remove(&mut self, key: &str) {
        unsafe { std::env::remove_var(key) };
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (key, previous) in self.0.drain(..) {
            unsafe {
                match previous {
                    Some(value) => std::env::set_var(key, value),
                    None => std::env::remove_var(key),
                }
            }
        }
    }
}
