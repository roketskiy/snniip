//! Win32 process heap compaction and working-set trimming helpers.

use windows::Win32::System::Memory::GetProcessHeap;
use windows::Win32::System::Memory::HEAP_FLAGS;
use windows::Win32::System::Memory::HeapCompact;
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::System::Threading::SetProcessWorkingSetSize;

/// Compacts the process heap and trims inactive pages from the working set.
pub fn trim_process_memory() {
    // SAFETY: `GetProcessHeap` returns the default process heap handle owned by the OS;
    // `HeapCompact` safely coalesces free blocks in that heap when called with flags = 0.
    unsafe {
        if let Ok(heap) = GetProcessHeap() {
            let _ = HeapCompact(heap, HEAP_FLAGS(0));
        }
    }

    // SAFETY: `GetCurrentProcess` returns a pseudo-handle to the current process, and passing
    // `(usize::MAX, usize::MAX)` (`(SIZE_T)-1`) instructs Windows to trim unused working-set pages.
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}
