//! One job object per sidecar (Windows): the process of a sidecar and everything it starts (a launcher script, a JVM,
//! a proxy) belong to it. Stopping the sidecar ends the whole tree, and if the program ends in any way (killed from
//! the task manager, a crash) the system ends the sidecars with it: none stays behind as an orphan.

#[cfg(windows)]
#[allow(unsafe_code)] // Win32 API: job objects
mod imp {
    use std::collections::HashMap;
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use std::sync::{Mutex, OnceLock};

    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    /// The handles stay open until the process ends: closing the last one ends the processes of the job.
    static JOBS: OnceLock<Mutex<HashMap<String, isize>>> = OnceLock::new();

    fn job_of(name: &str) -> Option<HANDLE> {
        let mut jobs = JOBS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
        if let Some(h) = jobs.get(name) {
            return Some(*h as HANDLE);
        }
        // SAFETY: a new unnamed job object; the limit structure is plain data that lives through the call.
        unsafe {
            let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if h.is_null() {
                tracing::warn!("job object for sidecar {name}: {}", std::io::Error::last_os_error());
                return None;
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                h,
                JobObjectExtendedLimitInformation,
                std::ptr::addr_of!(info).cast(),
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            if ok == 0 {
                tracing::warn!("job object for sidecar {name}: {}", std::io::Error::last_os_error());
            }
            jobs.insert(name.to_string(), h as isize);
            Some(h)
        }
    }

    pub fn assign(name: &str, child: &Child) {
        let Some(job) = job_of(name) else { return };
        // SAFETY: the handle of a child that is still owned by the caller.
        let ok = unsafe { AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE) };
        if ok == 0 {
            tracing::warn!("sidecar {name} not put in its job object: {}", std::io::Error::last_os_error());
        }
    }

    pub fn terminate(name: &str) {
        let h = JOBS.get().and_then(|j| j.lock().ok().and_then(|j| j.get(name).copied()));
        if let Some(h) = h {
            // SAFETY: a handle created by `job_of` and never closed.
            unsafe {
                TerminateJobObject(h as HANDLE, 1);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn assign(_name: &str, _child: &std::process::Child) {}
    pub fn terminate(_name: &str) {}
}

pub use imp::{assign, terminate};
