//! Đo tài nguyên của CHÍNH Runeglass (tiến trình app + các tiến trình WebView2 con),
//! để hiển thị cho người dùng. Không đụng tới tiến trình game.

/// Tổng bộ nhớ (working set, byte) và thời gian CPU (đơn vị 100 ns) của cây tiến trình.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Usage {
    pub working_set: u64,
    pub cpu_100ns: u64,
    pub processes: u32,
}

/// Tập PID thuộc cây tiến trình bắt đầu từ `root`, từ danh sách (pid, parent).
pub fn descendants(root: u32, pairs: &[(u32, u32)]) -> Vec<u32> {
    let mut out = vec![root];
    let mut i = 0;
    while i < out.len() {
        let p = out[i];
        for &(pid, parent) in pairs {
            if parent == p && pid != p && !out.contains(&pid) {
                out.push(pid);
            }
        }
        i += 1;
    }
    out
}

#[cfg(windows)]
pub fn self_usage() -> Option<Usage> {
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcessId, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut pairs = Vec::new();
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut e) != 0 {
            loop {
                pairs.push((e.th32ProcessID, e.th32ParentProcessID));
                if Process32NextW(snap, &mut e) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);

        let ft = |f: FILETIME| ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64;
        let mut u = Usage::default();
        for pid in descendants(GetCurrentProcessId(), &pairs) {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                continue;
            }
            let mut mc: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
            mc.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            if K32GetProcessMemoryInfo(h, &mut mc, mc.cb) != 0 {
                u.working_set += mc.WorkingSetSize as u64;
            }
            let (mut c, mut x, mut k, mut us): (FILETIME, FILETIME, FILETIME, FILETIME) =
                std::mem::zeroed();
            if GetProcessTimes(h, &mut c, &mut x, &mut k, &mut us) != 0 {
                u.cpu_100ns += ft(k) + ft(us);
            }
            u.processes += 1;
            CloseHandle(h);
        }
        Some(u)
    }
}

/// Working set (byte) của một tiến trình (dùng cho worker PoB).
#[cfg(windows)]
pub fn process_memory(pid: u32) -> Option<u64> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    // SAFETY: handle mở rồi đóng trong hàm; cấu trúc có cb đúng kích thước.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut mc: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        mc.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        let ok = K32GetProcessMemoryInfo(h, &mut mc, mc.cb) != 0;
        CloseHandle(h);
        ok.then_some(mc.WorkingSetSize as u64)
    }
}

#[cfg(not(windows))]
pub fn self_usage() -> Option<Usage> {
    None
}

#[cfg(not(windows))]
pub fn process_memory(_pid: u32) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree() {
        let pairs = [(1, 0), (10, 1), (11, 10), (12, 10), (20, 2), (13, 11)];
        let mut d = descendants(1, &pairs);
        d.sort();
        assert_eq!(d, vec![1, 10, 11, 12, 13]);
        // Vòng lặp cha/con lỗi không làm treo.
        assert_eq!(descendants(5, &[(5, 6), (6, 5)]).len(), 2);
    }
}
