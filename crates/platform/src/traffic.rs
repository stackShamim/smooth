//! How much each program sends and receives. Who does which of the two is told only to administrators, but
//! Windows also counts both together for every process, to know what it costs the battery.
use std::sync::LazyLock;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;

/// `ProcessEnergyValues`, and the number in it that counts the bytes. Neither is documented.
const ENERGY: i32 = 76;
const BYTES: usize = 11;

fn of(process: HANDLE) -> Option<u64> {
    windows_core::link!("ntdll.dll" "system" fn NtQueryInformationProcess(process: HANDLE, what: i32, out: *mut u64, len: u32, needed: *mut u32) -> NTSTATUS);
    let mut b = [0u64; 128];
    let mut n = 0;
    let ok = unsafe { NtQueryInformationProcess(process, ENERGY, b.as_mut_ptr(), size_of_val(&b) as u32, &mut n) }.is_ok();
    (ok && n as usize >= (BYTES + 1) * size_of::<u64>()).then_some(b[BYTES])
}

/// What a process has sent and received since it began; `None` if nobody tells.
pub(crate) fn moved(pid: u32) -> Option<u64> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let v = of(p);
        let _ = CloseHandle(p);
        v
    }
}

/// Whether this Windows counts at all.
pub(crate) static COUNTS: LazyLock<bool> = LazyLock::new(|| of(unsafe { GetCurrentProcess() }).is_some());
