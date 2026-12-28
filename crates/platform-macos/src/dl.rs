//! Runtime loading of Apple private frameworks (they are not in the SDK, so
//! they cannot be linked at build time).

use std::ffi::{c_void, CStr};

pub struct Library(*mut c_void);

// dlopen handles are process-global and never closed.
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

impl Library {
    pub fn open(path: &CStr) -> Result<Self, String> {
        let handle = unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_NOW) };
        if handle.is_null() {
            Err(format!("could not load {}", path.to_string_lossy()))
        } else {
            Ok(Self(handle))
        }
    }

    /// # Safety
    /// `T` must be a function pointer type matching the symbol's C signature.
    pub unsafe fn symbol<T: Copy>(&self, name: &CStr) -> Result<T, String> {
        let ptr = libc::dlsym(self.0, name.as_ptr());
        if ptr.is_null() {
            return Err(format!("missing symbol {}", name.to_string_lossy()));
        }
        Ok(std::mem::transmute_copy(&ptr))
    }
}
