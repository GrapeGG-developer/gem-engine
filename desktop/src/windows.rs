// GEM desktop console policy: never attach to a parent console.
// Diagnostics are delivered through explicitly redirected stdout/stderr or log files.

pub(super) struct Console;

impl Console {
    pub(super) fn attach() -> Self {
        Self
    }
}
