//! Zero-dependency C-ABI wrapper over [`omnisim_core`].

use std::ffi::{c_char, CStr};

use omnisim_core::protocol::{CallTransportRouter, Envelope, TransportKind};
use omnisim_core::transport::ReconnectBackoff;

/// Opaque handle owning a [`CallTransportRouter`].
pub struct RouterHandle {
    router: CallTransportRouter,
}

static VERSION_CSTR: &[u8] = b"0.1.0\0";

fn cstr_to_str<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().ok()
}

/// Returns exponential reconnect backoff delay in milliseconds (1000..16000).
#[no_mangle]
pub extern "C" fn omnisim_backoff_ms(attempt: u32) -> u64 {
    ReconnectBackoff::delay_ms(attempt as usize)
}

/// Allocates a new [`RouterHandle`]. Caller must free with [`omnisim_router_free`].
#[no_mangle]
pub extern "C" fn omnisim_router_new() -> *mut RouterHandle {
    Box::into_raw(Box::new(RouterHandle {
        router: CallTransportRouter::new(),
    }))
}

/// Pins a call to a transport wire name (`"ble"`, `"vowlan"`, `"relay"`, `"sip"`) and generation.
/// Returns `0` on success, `-1` on conflict or invalid arguments.
#[no_mangle]
pub unsafe extern "C" fn omnisim_router_pin(
    handle: *mut RouterHandle,
    call_id: *const c_char,
    generation: u32,
    transport_wire: *const c_char,
    sim_slot: u32,
) -> i32 {
    if handle.is_null() {
        return -1;
    }
    let Some(call_id) = cstr_to_str(call_id) else {
        return -1;
    };
    let Some(wire) = cstr_to_str(transport_wire) else {
        return -1;
    };
    let Ok(transport) = TransportKind::from_wire(wire) else {
        return -1;
    };
    match (*handle).router.pin(call_id, generation, transport, sim_slot) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

/// Validates that a call matches its pinned transport and generation.
/// Returns `1` if valid, `0` if rejected.
#[no_mangle]
pub unsafe extern "C" fn omnisim_router_validate(
    handle: *const RouterHandle,
    call_id: *const c_char,
    generation: u32,
    transport_wire: *const c_char,
) -> i32 {
    if handle.is_null() {
        return 0;
    }
    let Some(call_id) = cstr_to_str(call_id) else {
        return 0;
    };
    let Some(wire) = cstr_to_str(transport_wire) else {
        return 0;
    };
    let Ok(transport) = TransportKind::from_wire(wire) else {
        return 0;
    };
    let mut env = Envelope::new("ffi-check", "call.check", 0, transport);
    env.call_id = Some(call_id.to_string());
    env.generation = Some(generation);
    if (*handle).router.validate(&env) {
        1
    } else {
        0
    }
}

/// Releases a pinned call from the router.
/// Returns `1` if released, `0` if not found, `-1` on invalid arguments.
#[no_mangle]
pub unsafe extern "C" fn omnisim_router_release(
    handle: *mut RouterHandle,
    call_id: *const c_char,
) -> i32 {
    if handle.is_null() {
        return -1;
    }
    let Some(call_id) = cstr_to_str(call_id) else {
        return -1;
    };
    if (*handle).router.release(call_id).is_some() {
        1
    } else {
        0
    }
}

/// Frees a [`RouterHandle`] allocated by [`omnisim_router_new`]. Safe to call with NULL.
#[no_mangle]
pub unsafe extern "C" fn omnisim_router_free(handle: *mut RouterHandle) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// Returns a static null-terminated UTF-8 version string.
#[no_mangle]
pub extern "C" fn omnisim_version() -> *const c_char {
    VERSION_CSTR.as_ptr() as *const c_char
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn backoff_and_version_work() {
        assert_eq!(omnisim_backoff_ms(0), 1_000);
        assert_eq!(omnisim_backoff_ms(2), 4_000);
        assert_eq!(omnisim_backoff_ms(10), 16_000);

        let v = unsafe { CStr::from_ptr(omnisim_version()) }.to_str().unwrap();
        assert_eq!(v, "0.1.0");
    }

    #[test]
    fn router_pin_validate_release_lifecycle() {
        let handle = omnisim_router_new();
        assert!(!handle.is_null());

        let call_id = CString::new("call-42").unwrap();
        let ble = CString::new("ble").unwrap();
        let vowlan = CString::new("vowlan").unwrap();
        let invalid = CString::new("nope").unwrap();

        unsafe {
            assert_eq!(omnisim_router_pin(handle, call_id.as_ptr(), 1, ble.as_ptr(), 0), 0);
            // Idempotent re-pin
            assert_eq!(omnisim_router_pin(handle, call_id.as_ptr(), 1, ble.as_ptr(), 0), 0);
            // Conflict on transport / generation / invalid wire name
            assert_eq!(omnisim_router_pin(handle, call_id.as_ptr(), 1, vowlan.as_ptr(), 0), -1);
            assert_eq!(omnisim_router_pin(handle, call_id.as_ptr(), 2, ble.as_ptr(), 0), -1);
            assert_eq!(omnisim_router_pin(handle, call_id.as_ptr(), 1, invalid.as_ptr(), 0), -1);

            // Validate
            assert_eq!(omnisim_router_validate(handle, call_id.as_ptr(), 1, ble.as_ptr()), 1);
            assert_eq!(omnisim_router_validate(handle, call_id.as_ptr(), 1, vowlan.as_ptr()), 0);
            assert_eq!(omnisim_router_validate(handle, call_id.as_ptr(), 2, ble.as_ptr()), 0);
            assert_eq!(omnisim_router_validate(handle, call_id.as_ptr(), 1, invalid.as_ptr()), 0);

            // Release
            assert_eq!(omnisim_router_release(handle, call_id.as_ptr()), 1);
            assert_eq!(omnisim_router_release(handle, call_id.as_ptr()), 0);

            // Null safety
            assert_eq!(omnisim_router_pin(std::ptr::null_mut(), call_id.as_ptr(), 1, ble.as_ptr(), 0), -1);
            assert_eq!(omnisim_router_validate(std::ptr::null(), call_id.as_ptr(), 1, ble.as_ptr()), 0);
            assert_eq!(omnisim_router_release(std::ptr::null_mut(), call_id.as_ptr()), -1);

            omnisim_router_free(handle);
            omnisim_router_free(std::ptr::null_mut());
        }
    }
}
