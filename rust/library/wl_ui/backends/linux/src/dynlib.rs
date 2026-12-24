//! Minimal POSIX dynamic library loader for native Linux UI toolkits.
//!
//! Loading `libgtk-4.so.1`, `libgtk-3.so.0`, and `libX11.so.6` at runtime avoids
//! compile-time `-dev` header requirements and lets binaries start cleanly even
//! on headless or minimal systems.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::ptr::NonNull;

const RTLD_LAZY: c_int = 0x0001;
const RTLD_LOCAL: c_int = 0x0000;

extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
    fn dlerror() -> *const c_char;
}

/// Owned handle to a dynamically loaded shared object (`dlopen`).
pub(crate) struct DynamicLibrary {
    handle: NonNull<c_void>,
}

impl DynamicLibrary {
    /// Attempts to open the first available library candidate in `names`.
    pub(crate) fn open_any(names: &[&str]) -> Result<Self, String> {
        let mut last_error = String::new();
        for name in names {
            match Self::open(name) {
                Ok(lib) => return Ok(lib),
                Err(err) => last_error = err,
            }
        }
        Err(last_error)
    }

    /// Opens a single shared object by soname or path.
    pub(crate) fn open(name: &str) -> Result<Self, String> {
        let c_name = CString::new(name)
            .map_err(|_| format!("shared library name contains an interior NUL byte: {name}"))?;
        // Clear any stale dlerror state before calling dlopen.
        unsafe {
            let _ = dlerror();
        }
        let raw = unsafe { dlopen(c_name.as_ptr(), RTLD_LAZY | RTLD_LOCAL) };
        match NonNull::new(raw) {
            Some(handle) => Ok(Self { handle }),
            None => {
                let message = unsafe {
                    let err = dlerror();
                    if err.is_null() {
                        format!("failed to load {name}")
                    } else {
                        CStr::from_ptr(err).to_string_lossy().into_owned()
                    }
                };
                Err(message)
            }
        }
    }

    /// Resolves a typed symbol pointer from this library.
    ///
    /// # Safety
    /// Callers must ensure `T` matches the exact C ABI signature of `symbol`.
    pub(crate) unsafe fn symbol<T: Copy>(&self, symbol: &str) -> Result<T, String> {
        if std::mem::size_of::<T>() != std::mem::size_of::<*mut c_void>() {
            return Err(format!("invalid function pointer size for symbol {symbol}"));
        }
        let c_sym = CString::new(symbol)
            .map_err(|_| format!("symbol name contains an interior NUL byte: {symbol}"))?;
        unsafe {
            let _ = dlerror();
        }
        let ptr = unsafe { dlsym(self.handle.as_ptr(), c_sym.as_ptr()) };
        if ptr.is_null() {
            let message = unsafe {
                let err = dlerror();
                if err.is_null() {
                    format!("missing symbol {symbol}")
                } else {
                    CStr::from_ptr(err).to_string_lossy().into_owned()
                }
            };
            return Err(message);
        }
        Ok(unsafe { std::mem::transmute_copy(&ptr) })
    }
}

impl Drop for DynamicLibrary {
    fn drop(&mut self) {
        unsafe {
            let _ = dlclose(self.handle.as_ptr());
        }
    }
}
