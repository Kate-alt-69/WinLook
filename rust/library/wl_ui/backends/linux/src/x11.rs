//! Lightweight X11 fallback renderer loaded dynamically via `libX11.so.6`.

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::ptr;

use wl_ui_core::{UiApplication, UiError};

use crate::dynlib::DynamicLibrary;

const CLIENT_MESSAGE: c_int = 33;
const STRUCTURE_NOTIFY_MASK: c_long = 1 << 17;
const EXPOSURE_MASK: c_long = 1 << 15;

#[repr(C)]
union XEvent {
    event_type: c_int,
    client_message: XClientMessageEvent,
    pad: [c_long; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XClientMessageEvent {
    event_type: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: *mut c_void,
    window: c_ulong,
    message_type: c_ulong,
    format: c_int,
    data: [c_long; 5],
}

struct X11Api {
    _lib: DynamicLibrary,
    x_open_display: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    x_close_display: unsafe extern "C" fn(*mut c_void) -> c_int,
    x_default_screen: unsafe extern "C" fn(*mut c_void) -> c_int,
    x_root_window: unsafe extern "C" fn(*mut c_void, c_int) -> c_ulong,
    x_black_pixel: unsafe extern "C" fn(*mut c_void, c_int) -> c_ulong,
    x_create_simple_window: unsafe extern "C" fn(
        *mut c_void,
        c_ulong,
        c_int,
        c_int,
        c_uint,
        c_uint,
        c_uint,
        c_ulong,
        c_ulong,
    ) -> c_ulong,
    x_store_name: unsafe extern "C" fn(*mut c_void, c_ulong, *const c_char) -> c_int,
    x_select_input: unsafe extern "C" fn(*mut c_void, c_ulong, c_long) -> c_int,
    x_intern_atom: unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_ulong,
    x_set_wm_protocols: unsafe extern "C" fn(*mut c_void, c_ulong, *mut c_ulong, c_int) -> c_int,
    x_map_window: unsafe extern "C" fn(*mut c_void, c_ulong) -> c_int,
    x_next_event: unsafe extern "C" fn(*mut c_void, *mut XEvent) -> c_int,
    x_destroy_window: unsafe extern "C" fn(*mut c_void, c_ulong) -> c_int,
}

impl X11Api {
    fn load() -> Result<Self, String> {
        let lib = DynamicLibrary::open_any(&["libX11.so.6", "libX11.so"])?;
        unsafe {
            Ok(Self {
                x_open_display: lib.symbol("XOpenDisplay")?,
                x_close_display: lib.symbol("XCloseDisplay")?,
                x_default_screen: lib.symbol("XDefaultScreen")?,
                x_root_window: lib.symbol("XRootWindow")?,
                x_black_pixel: lib.symbol("XBlackPixel")?,
                x_create_simple_window: lib.symbol("XCreateSimpleWindow")?,
                x_store_name: lib.symbol("XStoreName")?,
                x_select_input: lib.symbol("XSelectInput")?,
                x_intern_atom: lib.symbol("XInternAtom")?,
                x_set_wm_protocols: lib.symbol("XSetWMProtocols")?,
                x_map_window: lib.symbol("XMapWindow")?,
                x_next_event: lib.symbol("XNextEvent")?,
                x_destroy_window: lib.symbol("XDestroyWindow")?,
                _lib: lib,
            })
        }
    }
}

/// Opens a lightweight native X11 window for `application`.
pub(crate) fn run_x11(application: UiApplication) -> Result<(), UiError> {
    let api = X11Api::load().map_err(UiError::Backend)?;
    let display = unsafe { (api.x_open_display)(ptr::null()) };
    if display.is_null() {
        return Err(UiError::Backend(
            "XOpenDisplay returned null (is DISPLAY set?)".to_string(),
        ));
    }

    let screen = unsafe { (api.x_default_screen)(display) };
    let root = unsafe { (api.x_root_window)(display, screen) };
    let bg = unsafe { (api.x_black_pixel)(display, screen) };
    let window = unsafe {
        (api.x_create_simple_window)(
            display,
            root,
            0,
            0,
            application.window_config().width() as c_uint,
            application.window_config().height() as c_uint,
            0,
            bg,
            bg,
        )
    };

    let c_title = CString::new(application.window_config().title())
        .unwrap_or_else(|_| CString::new("WinLook").expect("static string"));
    let wm_delete_name = CString::new("WM_DELETE_WINDOW").expect("static string");
    let mut wm_delete = unsafe { (api.x_intern_atom)(display, wm_delete_name.as_ptr(), 0) };

    unsafe {
        (api.x_store_name)(display, window, c_title.as_ptr());
        (api.x_select_input)(display, window, EXPOSURE_MASK | STRUCTURE_NOTIFY_MASK);
        (api.x_set_wm_protocols)(display, window, &mut wm_delete, 1);
        (api.x_map_window)(display, window);

        let mut event = XEvent { pad: [0; 24] };
        loop {
            (api.x_next_event)(display, &mut event);
            if event.event_type == CLIENT_MESSAGE
                && event.client_message.data[0] as c_ulong == wm_delete
            {
                break;
            }
        }

        (api.x_destroy_window)(display, window);
        (api.x_close_display)(display);
    }

    Ok(())
}
