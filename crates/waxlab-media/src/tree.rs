//! A spawned helper together with every process it starts (R-026).
//!
//! Package-manager shims (Chocolatey, Scoop on Windows) run the real ffmpeg as a child of a small
//! `ffmpeg.exe`. `Child::kill` stopped only the shim: the real ffmpeg kept encoding and holding the
//! pipes, so Stop waited for the whole file. Here the child gets its own process group (Unix) or
//! Job Object (Windows) and killing it kills all of them.
//!
//! On Unix the group also means a Ctrl+C in the terminal running the app no longer reaches ffmpeg
//! directly; it still dies with the app through the guards that own it.

#![allow(clippy::disallowed_methods)]

use std::process::{Child, Command};

pub(crate) struct ProcessTree {
    child: Option<Child>,
    #[cfg(windows)]
    job: Option<job::Job>,
}

impl ProcessTree {
    pub(crate) fn spawn(cmd: &mut Command) -> std::io::Result<ProcessTree> {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        let child = cmd.spawn()?;
        Ok(ProcessTree {
            #[cfg(windows)]
            job: job::Job::for_child(&child),
            child: Some(child),
        })
    }

    /// The child, until the tree is killed and reaped
    pub(crate) fn child(&mut self) -> std::io::Result<&mut Child> {
        self.child
            .as_mut()
            .ok_or_else(|| std::io::Error::other("the process was already reaped"))
    }

    /// Kill the child and everything it started, then reap the child
    pub(crate) fn kill(&mut self) {
        let Some(child) = self.child.as_mut() else { return };
        #[cfg(unix)]
        {
            // The group id is the child's pid (process_group(0)); it cannot be reused while the
            // group has members, and the child is not reaped yet
            let pgid = child.id() as libc::pid_t;
            // SAFETY: plain syscall, no memory involved
            unsafe {
                libc::kill(-pgid, libc::SIGKILL);
            }
        }
        #[cfg(windows)]
        if let Some(job) = &self.job {
            job.terminate();
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

impl Drop for ProcessTree {
    fn drop(&mut self) {
        let running = self.child.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None)));
        if running {
            self.kill();
        } else if let Some(c) = self.child.as_mut() {
            let _ = c.wait();
        }
        // Windows: closing the job (KILL_ON_JOB_CLOSE) ends anything the child left behind
    }
}

#[cfg(windows)]
mod job {
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
        JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
        JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    /// How long `terminate` waits for the killed processes to be gone
    const EXIT_DEADLINE: Duration = Duration::from_secs(5);

    pub(super) struct Job(HANDLE);

    // SAFETY: a job handle may be used and closed from any thread
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    impl Job {
        /// A job holding `child` (and, from now on, whatever it starts). None if the OS refuses;
        /// then only the child itself can be killed.
        pub(super) fn for_child(child: &Child) -> Option<Job> {
            // SAFETY: handles are checked; `info` lives across the call that reads it
            unsafe {
                let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if h.is_null() {
                    log::warn!("CreateJobObjectW failed: {}", std::io::Error::last_os_error());
                    return None;
                }
                let job = Job(h);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let ok = SetInformationJobObject(
                    h,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const core::ffi::c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                ) != 0
                    && AssignProcessToJobObject(h, child.as_raw_handle() as HANDLE) != 0;
                if !ok {
                    log::warn!("job object setup failed: {}", std::io::Error::last_os_error());
                    return None;
                }
                Some(job)
            }
        }

        /// Kill every process of the job and wait (up to `EXIT_DEADLINE`) until none is left.
        /// `TerminateJobObject` returns before they are gone: a shim's real ffmpeg could still hold
        /// its output open, so the caller failed to remove the temporary (R-026 test on Windows).
        pub(super) fn terminate(&self) {
            // SAFETY: valid handle owned by self
            unsafe {
                TerminateJobObject(self.0, 1);
            }
            let start = Instant::now();
            while self.active_processes().is_some_and(|n| n > 0) && start.elapsed() < EXIT_DEADLINE {
                std::thread::sleep(Duration::from_millis(10));
            }
        }

        /// Processes still running in the job; None if the OS does not say
        fn active_processes(&self) -> Option<u32> {
            // SAFETY: valid handle owned by self; `info` lives across the call that writes it
            unsafe {
                let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = std::mem::zeroed();
                let ok = QueryInformationJobObject(
                    self.0,
                    JobObjectBasicAccountingInformation,
                    &mut info as *mut _ as *mut core::ffi::c_void,
                    std::mem::size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                    std::ptr::null_mut(),
                ) != 0;
                ok.then_some(info.ActiveProcesses)
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: valid handle owned by self, closed once
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
