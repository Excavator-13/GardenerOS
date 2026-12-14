mod heap_allocator;

mod address;
use address::{VPNRange, StepByOne};
pub use address::{PhysAddr, VirtAddr, PhysPageNum, VirtPageNum};

mod frame_allocator;
pub use frame_allocator::{FrameTracker, frame_alloc};

mod page_table;
use page_table::{PageTable, PTEFlags};
pub use page_table::{PageTableEntry, translated_byte_buffer};

mod memory_set;
pub use memory_set::{MemorySet, KERNEL_SPACE, MapPermission};
pub use memory_set::remap_test;

pub fn init() {
    heap_allocator::init_heap();
    frame_allocator::init_frame_allocator();
    KERNEL_SPACE.exclusive_access().activate();
}
