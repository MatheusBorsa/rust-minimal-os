use std::alloc::{Layout, alloc, dealloc};
use std::mem::{align_of, size_of};
use std::ptr::NonNull;

//ptr - pointer to the heap
//offset - how much memore it has used
//cap - total memory
pub struct Arena {
    ptr: NonNull<u8>,
    offset: usize,
    cap: usize,
}

impl Arena {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0);

        let layout =
            Layout::from_size_align(capacity, align_of::<usize>()).expect("Invalid layout");

        let raw_ptr = unsafe { alloc(layout) };
        let ptr = NonNull::new(raw_ptr).expect("Allocation failed");

        Arena {
            ptr,
            offset: 0,
            cap: capacity,
        }
    }

    pub fn alloc<T>(&mut self, value: T) -> &mut T {
        let align = align_of::<T>();
        let size = size_of::<T>();

        let start = (self.offset + align - 1) & !(align - 1);
        let end = start + size;

        if end > self.cap {
            panic!("Arena out of memory");
        }

        let ptr = unsafe { self.ptr.as_ptr().add(start) as *mut T };

        unsafe {
            ptr.write(value);
            self.offset = end;
            &mut *ptr
        }
    }
    //Just resets the arena, doesnt drop it
    pub fn reset(&mut self) {
        self.offset = 0;
    }
}
//Drops completely the arena
impl Drop for Arena {
    fn drop(&mut self) {
        let layout = Layout::from_size_align(self.cap, align_of::<usize>()).unwrap();

        unsafe {
            dealloc(self.ptr.as_ptr(), layout);
        }
    }
}
