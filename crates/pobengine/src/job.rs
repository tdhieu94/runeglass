//! Giới hạn worker PoB bằng Windows Job Object: worker không tạo được tiến trình con
//! (Lua `os.execute`/`io.popen` sẽ thất bại), không dùng quá `MEMORY_LIMIT` RAM,
//! và tự tắt khi app đóng (kể cả khi app bị tắt đột ngột).

/// Trần RAM cho worker. PoB thường dùng dưới 1 GB; trần này chỉ chặn trường hợp chạy mất kiểm soát.
#[cfg_attr(not(windows), allow(dead_code))]
pub const MEMORY_LIMIT: usize = 3 * 1024 * 1024 * 1024;

#[cfg(windows)]
mod imp {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_ACTIVE_PROCESS, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOB_OBJECT_LIMIT_PROCESS_MEMORY,
    };

    pub struct Job(HANDLE);

    // HANDLE của job chỉ được dùng để đóng khi drop.
    unsafe impl Send for Job {}

    impl Job {
        /// Tạo job có giới hạn và gắn tiến trình vào. Lỗi thì trả về None (worker vẫn chạy, chỉ không bị giới hạn).
        pub fn confine(child: &std::process::Child) -> Option<Job> {
            // SAFETY: gọi Win32 với tham số hợp lệ; handle được đóng trong Drop.
            unsafe {
                let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if h.is_null() {
                    return None;
                }
                let job = Job(h);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                    | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                    | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
                info.BasicLimitInformation.ActiveProcessLimit = 1;
                info.ProcessMemoryLimit = super::MEMORY_LIMIT;
                let ok = SetInformationJobObject(
                    h,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const core::ffi::c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if ok == 0 {
                    return None;
                }
                if AssignProcessToJobObject(h, child.as_raw_handle() as HANDLE) == 0 {
                    return None;
                }
                Some(job)
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: handle do CreateJobObjectW trả về, chỉ đóng một lần.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub struct Job;

    impl Job {
        pub fn confine(_child: &std::process::Child) -> Option<Job> {
            None
        }
    }
}

pub use imp::Job;
