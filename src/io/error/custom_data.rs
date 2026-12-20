use core::error::Error;
use core::mem;
use core::ptr::{self, NonNull};
use super::ErrorKind;

extern crate alloc;
use alloc::boxed::Box;

type DynError = dyn Error + Send + Sync + 'static;

// concept taken from anyhow
// CustomData is a structure which stores type-erased error without double allocation (i.e. Box<dyn Error> as last field)
// #[repr(C)] is mandatory. Field order must not change for different E values
#[repr(C)]
pub struct CustomData<E = ()> {
    vtable: &'static ErrorVtable,
    kind: ErrorKind,
    err: E,
}

unsafe fn get<E: Error + Send + Sync + 'static>(ptr: NonNull<CustomData>) -> *const DynError {
    let ptr: NonNull<CustomData<E>> = ptr.cast();
    unsafe { &(*ptr.as_ptr()).err }
}

unsafe fn drop<E>(ptr: NonNull<CustomData>) {
    let ptr: NonNull<CustomData<E>> = ptr.cast();
    let boxed = unsafe { Box::from_raw(ptr.as_ptr()) };
    mem::drop(boxed);
}

impl CustomData {
    pub fn new<E: Error + Send + Sync + 'static>(kind: ErrorKind, err: E) -> NonNull<CustomData> {
        let custom_data = CustomData {
            vtable: &ErrorVtable {
                get: get::<E>,
                drop: drop::<E>,
            },
            kind,
            err,
        };

        // We assert Send + Sync in the only place where CustomData can be created, before E is erased
        fn assert_send<T: Send>(_: &T) {}
        fn assert_sync<T: Sync>(_: &T) {}
        assert_send(&custom_data);
        assert_sync(&custom_data);

        let boxed = Box::new(custom_data);
        let ptr = Box::into_raw(boxed);
        let nonnull = unsafe { NonNull::new_unchecked(ptr) };
        let erased: NonNull<CustomData> = nonnull.cast();
        erased
    }

    pub unsafe fn get(this: NonNull<CustomData>) -> *const DynError {
        // Access vtable field directly, without touching the rest of the structure
        unsafe {
            let vtable_field = ptr::addr_of!((*this.as_ptr()).vtable);
            let vtable = *vtable_field;
            (vtable.get)(this)
        }
    }

    pub unsafe fn kind(this: NonNull<CustomData>) -> ErrorKind {
        // Access kind field directly, without touching the rest of the structure
        unsafe {
            let kind_field = ptr::addr_of!((*this.as_ptr()).kind);
            let kind = *kind_field;
            kind
        }
    }

    pub unsafe fn drop(this: NonNull<CustomData>) {
        // Access vtable field directly, without touching the rest of the structure
        unsafe {
            let vtable_field = ptr::addr_of!((*this.as_ptr()).vtable);
            let vtable = *vtable_field;
            (vtable.drop)(this);
        }
    }
}

struct ErrorVtable {
    get: unsafe fn(NonNull<CustomData>) -> *const DynError,
    drop: unsafe fn(NonNull<CustomData>),
}
