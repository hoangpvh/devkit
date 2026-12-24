use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Power::{
    POWER_REQUEST_TYPE, PowerClearRequest, PowerCreateRequest, PowerRequestDisplayRequired, PowerRequestSystemRequired,
    PowerSetRequest,
};
use windows::Win32::System::SystemServices::POWER_REQUEST_CONTEXT_VERSION;
use windows::Win32::System::Threading::{POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0};
use windows::core::{PWSTR, w};

/// Windows drops the request by itself if DevKit crashes.
pub struct Assertion {
    request: HANDLE,
    kinds: Vec<POWER_REQUEST_TYPE>,
    ends_at: Option<Instant>,
}

unsafe impl Send for Assertion {}

impl Assertion {
    pub fn start(minutes: Option<u64>, keep_display_on: bool) -> Result<Self, String> {
        let context = REASON_CONTEXT {
            Version: POWER_REQUEST_CONTEXT_VERSION,
            Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            Reason: REASON_CONTEXT_0 { SimpleReasonString: PWSTR(w!("Keep awake is on in DevKit").0.cast_mut()) },
        };
        let request = unsafe { PowerCreateRequest(&context) }.map_err(|error| error.to_string())?;
        let ends_at = minutes.map(|minutes| Instant::now() + Duration::from_secs(minutes * 60));
        let mut assertion = Self { request, kinds: Vec::new(), ends_at };
        assertion.require(PowerRequestSystemRequired)?;
        if keep_display_on {
            assertion.require(PowerRequestDisplayRequired)?;
        }
        Ok(assertion)
    }

    fn require(&mut self, kind: POWER_REQUEST_TYPE) -> Result<(), String> {
        unsafe { PowerSetRequest(self.request, kind) }.map_err(|error| error.to_string())?;
        self.kinds.push(kind);
        Ok(())
    }

    pub fn is_over(&mut self) -> bool {
        self.ends_at.is_some_and(|ends_at| Instant::now() >= ends_at)
    }

    pub fn end(self) {}
}

impl Drop for Assertion {
    fn drop(&mut self) {
        for kind in &self.kinds {
            let _ = unsafe { PowerClearRequest(self.request, *kind) };
        }
        let _ = unsafe { CloseHandle(self.request) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ends_when_its_time_is_up() {
        assert!(Assertion::start(Some(0), true).unwrap().is_over());
        assert!(!Assertion::start(Some(5), false).unwrap().is_over());
        assert!(!Assertion::start(None, false).unwrap().is_over());
    }
}
