//! IOHIDManager listener: one callback per key-down, with device identity.
//! Needs the macOS Input Monitoring permission; open reports NotPermitted
//! until the user grants it.

#[derive(Debug, thiserror::Error)]
pub enum HidError {
    #[error("input monitoring permission has not been granted")]
    NotPermitted,
    #[error("IOHIDManagerOpen failed: {0:#x}")]
    OpenFailed(u32),
    #[cfg(not(target_os = "macos"))]
    #[error("HID key counter is supported on macOS only")]
    UnsupportedPlatform,
}

pub struct KeyEvent {
    pub vendor_id: u32,
    pub product: String,
    pub usage: u16,
}

#[cfg(target_os = "macos")]
mod imp {
    use super::{HidError, KeyEvent};
    use core_foundation::base::{CFRelease, TCFType};
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::number::CFNumber;
    use core_foundation::runloop::{kCFRunLoopDefaultMode, CFRunLoop};
    use core_foundation::string::{CFString, CFStringRef};
    use io_kit_sys::hid::base::IOHIDValueRef;
    use io_kit_sys::hid::device::IOHIDDeviceGetProperty;
    use io_kit_sys::hid::element::{
        IOHIDElementGetDevice, IOHIDElementGetUsage, IOHIDElementGetUsagePage,
    };
    use io_kit_sys::hid::keys::kIOHIDOptionsTypeNone;
    use io_kit_sys::hid::manager::{
        IOHIDManagerCreate, IOHIDManagerOpen, IOHIDManagerRegisterInputValueCallback,
        IOHIDManagerScheduleWithRunLoop, IOHIDManagerSetDeviceMatching,
    };
    use io_kit_sys::hid::value::{IOHIDValueGetElement, IOHIDValueGetIntegerValue};
    use io_kit_sys::ret::IOReturn;
    use std::ffi::c_void;

    const K_IO_RETURN_NOT_PERMITTED: u32 = 0xE000_02E2;

    struct CallbackState {
        on_key: Box<dyn FnMut(KeyEvent)>,
    }

    extern "C" fn input_value_cb(
        context: *mut c_void,
        _result: IOReturn,
        _sender: *mut c_void,
        value: IOHIDValueRef,
    ) {
        unsafe {
            let element = IOHIDValueGetElement(value);
            if IOHIDElementGetUsagePage(element) != 0x07 {
                return;
            }
            let usage = IOHIDElementGetUsage(element);
            // Real keys live in 0x04..=0xE7; below that are error rollover codes.
            if !(0x04..=0xE7).contains(&usage) {
                return;
            }
            if IOHIDValueGetIntegerValue(value) != 1 {
                return; // key-up or repeat count
            }
            let device = IOHIDElementGetDevice(element);
            let mut vendor_id = 0u32;
            let mut product = String::new();
            if !device.is_null() {
                let vendor_key = CFString::new("VendorID");
                let v = IOHIDDeviceGetProperty(device, vendor_key.as_concrete_TypeRef());
                if !v.is_null() {
                    let n = CFNumber::wrap_under_get_rule(v as _);
                    vendor_id = n.to_i64().unwrap_or(0) as u32;
                }
                let product_key = CFString::new("Product");
                let p = IOHIDDeviceGetProperty(device, product_key.as_concrete_TypeRef());
                if !p.is_null() {
                    let s = CFString::wrap_under_get_rule(p as CFStringRef);
                    product = s.to_string();
                }
            }
            let state = &mut *(context as *mut CallbackState);
            (state.on_key)(KeyEvent { vendor_id, product, usage: usage as u16 });
        }
    }

    /// Blocks on the current thread's run loop, delivering one KeyEvent per
    /// key-down on any keyboard-class HID device.
    pub fn run_listener(on_key: impl FnMut(KeyEvent) + 'static) -> Result<(), HidError> {
        unsafe {
            let manager = IOHIDManagerCreate(std::ptr::null(), kIOHIDOptionsTypeNone);
            // Match keyboards: Generic Desktop page (0x01), Keyboard usage (0x06).
            let matching = CFDictionary::from_CFType_pairs(&[
                (CFString::new("DeviceUsagePage"), CFNumber::from(0x01i32)),
                (CFString::new("DeviceUsage"), CFNumber::from(0x06i32)),
            ]);
            IOHIDManagerSetDeviceMatching(manager, matching.as_concrete_TypeRef());

            let state = Box::into_raw(Box::new(CallbackState { on_key: Box::new(on_key) }));
            IOHIDManagerRegisterInputValueCallback(manager, input_value_cb, state as *mut c_void);
            IOHIDManagerScheduleWithRunLoop(
                manager,
                CFRunLoop::get_current().as_concrete_TypeRef(),
                kCFRunLoopDefaultMode,
            );
            let ret = IOHIDManagerOpen(manager, kIOHIDOptionsTypeNone);
            if ret as u32 == K_IO_RETURN_NOT_PERMITTED {
                CFRelease(manager as _);
                drop(Box::from_raw(state));
                return Err(HidError::NotPermitted);
            }
            if ret != 0 {
                CFRelease(manager as _);
                drop(Box::from_raw(state));
                return Err(HidError::OpenFailed(ret as u32));
            }
            CFRunLoop::run_current();
            // Unreachable in normal operation; the run loop owns the process.
            drop(Box::from_raw(state));
            Ok(())
        }
    }
}

#[cfg(target_os = "macos")]
pub use imp::run_listener;

#[cfg(not(target_os = "macos"))]
pub fn run_listener(_on_key: impl FnMut(KeyEvent) + 'static) -> Result<(), HidError> {
    Err(HidError::UnsupportedPlatform)
}
