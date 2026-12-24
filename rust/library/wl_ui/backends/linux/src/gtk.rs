//! Dynamic-loading GTK 4 and GTK 3 native renderers.
//!
//! Uses `dlopen`/`dlsym` so binaries compile without `-dev` headers and select
//! the newest installed GTK runtime at launch.

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_uint, c_ulong, c_void};
use std::ptr;

use wl_ui_core::{UiApplication, UiError};

use crate::css::build_gtk_css;
use crate::dynlib::DynamicLibrary;

const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
const GTK_ORIENTATION_VERTICAL: c_int = 1;
const GTK_ALIGN_START: c_int = 1;
const GTK_POLICY_AUTOMATIC: c_int = 1;
const GTK_POLICY_NEVER: c_int = 2;
const GTK_STACK_TRANSITION_TYPE_CROSSFADE: c_int = 1;
const GTK_STYLE_PROVIDER_PRIORITY_APPLICATION: c_uint = 600;
const GTK_WINDOW_TOPLEVEL: c_int = 0;

type GCallback = unsafe extern "C" fn();

struct Gtk4Api {
    _gtk: DynamicLibrary,
    _gio: DynamicLibrary,
    _gobject: DynamicLibrary,
    _glib: DynamicLibrary,
    g_application_run: unsafe extern "C" fn(*mut c_void, c_int, *mut *mut c_char) -> c_int,
    g_object_unref: unsafe extern "C" fn(*mut c_void),
    g_signal_connect_data: unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        GCallback,
        *mut c_void,
        *mut c_void,
        c_int,
    ) -> c_ulong,
    gtk_application_new: unsafe extern "C" fn(*const c_char, c_uint) -> *mut c_void,
    gtk_application_window_new: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    gtk_window_set_title: unsafe extern "C" fn(*mut c_void, *const c_char),
    gtk_window_set_default_size: unsafe extern "C" fn(*mut c_void, c_int, c_int),
    gtk_window_set_child: unsafe extern "C" fn(*mut c_void, *mut c_void),
    gtk_window_present: unsafe extern "C" fn(*mut c_void),
    gtk_box_new: unsafe extern "C" fn(c_int, c_int) -> *mut c_void,
    gtk_box_append: unsafe extern "C" fn(*mut c_void, *mut c_void),
    gtk_scrolled_window_new: unsafe extern "C" fn() -> *mut c_void,
    gtk_scrolled_window_set_policy: unsafe extern "C" fn(*mut c_void, c_int, c_int),
    gtk_scrolled_window_set_child: unsafe extern "C" fn(*mut c_void, *mut c_void),
    gtk_list_box_new: unsafe extern "C" fn() -> *mut c_void,
    gtk_list_box_append: unsafe extern "C" fn(*mut c_void, *mut c_void),
    gtk_list_box_row_get_index: unsafe extern "C" fn(*mut c_void) -> c_int,
    gtk_list_box_select_row: unsafe extern "C" fn(*mut c_void, *mut c_void),
    gtk_list_box_get_row_at_index: unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void,
    gtk_stack_new: unsafe extern "C" fn() -> *mut c_void,
    gtk_stack_set_transition_type: unsafe extern "C" fn(*mut c_void, c_int),
    gtk_stack_add_named:
        unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char) -> *mut c_void,
    gtk_stack_set_visible_child_name: unsafe extern "C" fn(*mut c_void, *const c_char),
    gtk_label_new: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    gtk_label_set_wrap: unsafe extern "C" fn(*mut c_void, c_int),
    gtk_label_set_xalign: unsafe extern "C" fn(*mut c_void, f32),
    gtk_widget_add_css_class: unsafe extern "C" fn(*mut c_void, *const c_char),
    gtk_widget_set_size_request: unsafe extern "C" fn(*mut c_void, c_int, c_int),
    gtk_widget_set_hexpand: unsafe extern "C" fn(*mut c_void, c_int),
    gtk_widget_set_vexpand: unsafe extern "C" fn(*mut c_void, c_int),
    gtk_widget_set_halign: unsafe extern "C" fn(*mut c_void, c_int),
    gtk_css_provider_new: unsafe extern "C" fn() -> *mut c_void,
    gtk_css_provider_load_from_string: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
    gtk_css_provider_load_from_data: unsafe extern "C" fn(*mut c_void, *const c_char, isize),
    gdk_display_get_default: unsafe extern "C" fn() -> *mut c_void,
    gtk_style_context_add_provider_for_display:
        unsafe extern "C" fn(*mut c_void, *mut c_void, c_uint),
}

impl Gtk4Api {
    fn load() -> Result<Self, String> {
        let gtk = DynamicLibrary::open_any(&["libgtk-4.so.1", "libgtk-4.so"])?;
        let gio = DynamicLibrary::open_any(&["libgio-2.0.so.0", "libgio-2.0.so"])?;
        let gobject = DynamicLibrary::open_any(&["libgobject-2.0.so.0", "libgobject-2.0.so"])?;
        let glib = DynamicLibrary::open_any(&["libglib-2.0.so.0", "libglib-2.0.so"])?;

        unsafe {
            Ok(Self {
                g_application_run: gio.symbol("g_application_run")?,
                g_object_unref: gobject.symbol("g_object_unref")?,
                g_signal_connect_data: gobject.symbol("g_signal_connect_data")?,
                gtk_application_new: gtk.symbol("gtk_application_new")?,
                gtk_application_window_new: gtk.symbol("gtk_application_window_new")?,
                gtk_window_set_title: gtk.symbol("gtk_window_set_title")?,
                gtk_window_set_default_size: gtk.symbol("gtk_window_set_default_size")?,
                gtk_window_set_child: gtk.symbol("gtk_window_set_child")?,
                gtk_window_present: gtk.symbol("gtk_window_present")?,
                gtk_box_new: gtk.symbol("gtk_box_new")?,
                gtk_box_append: gtk.symbol("gtk_box_append")?,
                gtk_scrolled_window_new: gtk.symbol("gtk_scrolled_window_new")?,
                gtk_scrolled_window_set_policy: gtk.symbol("gtk_scrolled_window_set_policy")?,
                gtk_scrolled_window_set_child: gtk.symbol("gtk_scrolled_window_set_child")?,
                gtk_list_box_new: gtk.symbol("gtk_list_box_new")?,
                gtk_list_box_append: gtk.symbol("gtk_list_box_append")?,
                gtk_list_box_row_get_index: gtk.symbol("gtk_list_box_row_get_index")?,
                gtk_list_box_select_row: gtk.symbol("gtk_list_box_select_row")?,
                gtk_list_box_get_row_at_index: gtk.symbol("gtk_list_box_get_row_at_index")?,
                gtk_stack_new: gtk.symbol("gtk_stack_new")?,
                gtk_stack_set_transition_type: gtk.symbol("gtk_stack_set_transition_type")?,
                gtk_stack_add_named: gtk.symbol("gtk_stack_add_named")?,
                gtk_stack_set_visible_child_name: gtk.symbol("gtk_stack_set_visible_child_name")?,
                gtk_label_new: gtk.symbol("gtk_label_new")?,
                gtk_label_set_wrap: gtk.symbol("gtk_label_set_wrap")?,
                gtk_label_set_xalign: gtk.symbol("gtk_label_set_xalign")?,
                gtk_widget_add_css_class: gtk.symbol("gtk_widget_add_css_class")?,
                gtk_widget_set_size_request: gtk.symbol("gtk_widget_set_size_request")?,
                gtk_widget_set_hexpand: gtk.symbol("gtk_widget_set_hexpand")?,
                gtk_widget_set_vexpand: gtk.symbol("gtk_widget_set_vexpand")?,
                gtk_widget_set_halign: gtk.symbol("gtk_widget_set_halign")?,
                gtk_css_provider_new: gtk.symbol("gtk_css_provider_new")?,
                gtk_css_provider_load_from_string: gtk
                    .symbol("gtk_css_provider_load_from_string")
                    .ok(),
                gtk_css_provider_load_from_data: gtk.symbol("gtk_css_provider_load_from_data")?,
                gdk_display_get_default: gtk.symbol("gdk_display_get_default")?,
                gtk_style_context_add_provider_for_display: gtk
                    .symbol("gtk_style_context_add_provider_for_display")?,
                _gtk: gtk,
                _gio: gio,
                _gobject: gobject,
                _glib: glib,
            })
        }
    }
}

struct Gtk4ActivationContext {
    api: *const Gtk4Api,
    app: *const UiApplication,
    page_names: Vec<CString>,
    stack: *mut c_void,
}

unsafe extern "C" fn on_gtk4_row_selected(
    _list_box: *mut c_void,
    row: *mut c_void,
    user_data: *mut c_void,
) {
    if row.is_null() || user_data.is_null() {
        return;
    }
    let ctx = unsafe { &*(user_data as *const Gtk4ActivationContext) };
    let api = unsafe { &*ctx.api };
    let index = unsafe { (api.gtk_list_box_row_get_index)(row) };
    if index >= 0 {
        if let Some(name) = ctx.page_names.get(index as usize) {
            unsafe {
                (api.gtk_stack_set_visible_child_name)(ctx.stack, name.as_ptr());
            }
        }
    }
}

unsafe extern "C" fn on_gtk4_activate(gtk_app: *mut c_void, user_data: *mut c_void) {
    if user_data.is_null() {
        return;
    }
    let ctx = unsafe { &mut *(user_data as *mut Gtk4ActivationContext) };
    let api = unsafe { &*ctx.api };
    let application = unsafe { &*ctx.app };

    let css_text = build_gtk_css(application);
    if let Ok(c_css) = CString::new(css_text) {
        unsafe {
            let provider = (api.gtk_css_provider_new)();
            if !provider.is_null() {
                if let Some(load_from_string) = api.gtk_css_provider_load_from_string {
                    load_from_string(provider, c_css.as_ptr());
                } else {
                    (api.gtk_css_provider_load_from_data)(provider, c_css.as_ptr(), -1);
                }
                let display = (api.gdk_display_get_default)();
                if !display.is_null() {
                    (api.gtk_style_context_add_provider_for_display)(
                        display,
                        provider,
                        GTK_STYLE_PROVIDER_PRIORITY_APPLICATION,
                    );
                }
                (api.g_object_unref)(provider);
            }
        }
    }

    let window = unsafe { (api.gtk_application_window_new)(gtk_app) };
    if window.is_null() {
        return;
    }

    let c_title = CString::new(application.window_config().title())
        .unwrap_or_else(|_| CString::new("WinLook").expect("static string"));
    unsafe {
        (api.gtk_window_set_title)(window, c_title.as_ptr());
        (api.gtk_window_set_default_size)(
            window,
            application.window_config().width() as c_int,
            application.window_config().height() as c_int,
        );
        add_css_class_4(api, window, "wl-window");
    }

    let root = unsafe { (api.gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 0) };
    let sidebar = unsafe { (api.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 8) };
    unsafe {
        (api.gtk_widget_set_size_request)(sidebar, 250, -1);
        add_css_class_4(api, sidebar, "wl-sidebar");
    }

    if let Some(branding) = application.branding_ref() {
        let brand_box = unsafe { (api.gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 10) };
        unsafe { add_css_class_4(api, brand_box, "wl-brand") };

        if !branding.mark_text().is_empty() {
            if let Ok(c_mark) = CString::new(branding.mark_text()) {
                unsafe {
                    let mark_label = (api.gtk_label_new)(c_mark.as_ptr());
                    add_css_class_4(api, mark_label, "wl-brand-mark");
                    (api.gtk_widget_set_halign)(mark_label, GTK_ALIGN_START);
                    (api.gtk_box_append)(brand_box, mark_label);
                }
            }
        }

        let brand_text = unsafe { (api.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 2) };
        if let Ok(c_brand_title) = CString::new(branding.title()) {
            unsafe {
                let title_label = (api.gtk_label_new)(c_brand_title.as_ptr());
                (api.gtk_label_set_xalign)(title_label, 0.0);
                add_css_class_4(api, title_label, "wl-brand-title");
                (api.gtk_box_append)(brand_text, title_label);
            }
        }
        if !branding.tagline_text().is_empty() {
            if let Ok(c_tagline) = CString::new(branding.tagline_text()) {
                unsafe {
                    let tagline_label = (api.gtk_label_new)(c_tagline.as_ptr());
                    (api.gtk_label_set_xalign)(tagline_label, 0.0);
                    (api.gtk_label_set_wrap)(tagline_label, 1);
                    add_css_class_4(api, tagline_label, "wl-brand-tagline");
                    (api.gtk_box_append)(brand_text, tagline_label);
                }
            }
        }
        unsafe {
            (api.gtk_box_append)(brand_box, brand_text);
            (api.gtk_box_append)(sidebar, brand_box);
        }
    }

    let nav_scroll = unsafe { (api.gtk_scrolled_window_new)() };
    unsafe {
        (api.gtk_scrolled_window_set_policy)(nav_scroll, GTK_POLICY_NEVER, GTK_POLICY_AUTOMATIC);
        (api.gtk_widget_set_vexpand)(nav_scroll, 1);
    }
    let nav_list = unsafe { (api.gtk_list_box_new)() };
    unsafe { add_css_class_4(api, nav_list, "wl-nav-list") };

    let stack = unsafe { (api.gtk_stack_new)() };
    unsafe {
        (api.gtk_stack_set_transition_type)(stack, GTK_STACK_TRANSITION_TYPE_CROSSFADE);
        (api.gtk_widget_set_hexpand)(stack, 1);
        (api.gtk_widget_set_vexpand)(stack, 1);
        add_css_class_4(api, stack, "wl-content");
    }
    ctx.stack = stack;
    ctx.page_names.clear();

    let mut initial_index = 0usize;
    let initial_id = application.initial_page_id();

    for (idx, page) in application.pages().iter().enumerate() {
        if page.id() == initial_id {
            initial_index = idx;
        }
        let c_id = CString::new(page.id())
            .unwrap_or_else(|_| CString::new("page").expect("static string"));
        ctx.page_names.push(c_id.clone());

        if let Ok(c_nav) = CString::new(page.title()) {
            unsafe {
                let nav_label = (api.gtk_label_new)(c_nav.as_ptr());
                (api.gtk_label_set_xalign)(nav_label, 0.0);
                (api.gtk_list_box_append)(nav_list, nav_label);
            }
        }

        let page_box = unsafe { (api.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 12) };
        if let Ok(c_page_title) = CString::new(page.title()) {
            unsafe {
                let title_lbl = (api.gtk_label_new)(c_page_title.as_ptr());
                (api.gtk_label_set_xalign)(title_lbl, 0.0);
                add_css_class_4(api, title_lbl, "wl-page-title");
                (api.gtk_box_append)(page_box, title_lbl);
            }
        }
        if let Ok(c_desc) = CString::new(page.description()) {
            unsafe {
                let desc_lbl = (api.gtk_label_new)(c_desc.as_ptr());
                (api.gtk_label_set_xalign)(desc_lbl, 0.0);
                (api.gtk_label_set_wrap)(desc_lbl, 1);
                add_css_class_4(api, desc_lbl, "wl-page-description");
                (api.gtk_box_append)(page_box, desc_lbl);
            }
        }

        if page.id() == "wallpaper-library" {
            unsafe {
                append_library_cards_gtk4(api, page_box);
            }
        }

        unsafe {
            (api.gtk_stack_add_named)(stack, page_box, c_id.as_ptr());
        }
    }

    unsafe {
        (api.gtk_scrolled_window_set_child)(nav_scroll, nav_list);
        (api.gtk_box_append)(sidebar, nav_scroll);
        (api.gtk_box_append)(root, sidebar);
        (api.gtk_box_append)(root, stack);
        (api.gtk_window_set_child)(window, root);

        let signal_name = CString::new("row-selected").expect("static string");
        let callback: GCallback = std::mem::transmute(on_gtk4_row_selected as *const ());
        (api.g_signal_connect_data)(
            nav_list,
            signal_name.as_ptr(),
            callback,
            user_data,
            ptr::null_mut(),
            0,
        );

        let initial_row = (api.gtk_list_box_get_row_at_index)(nav_list, initial_index as c_int);
        if !initial_row.is_null() {
            (api.gtk_list_box_select_row)(nav_list, initial_row);
        }
        if let Some(name) = ctx.page_names.get(initial_index) {
            (api.gtk_stack_set_visible_child_name)(stack, name.as_ptr());
        }

        (api.gtk_window_present)(window);
    }
}

unsafe fn add_css_class_4(api: &Gtk4Api, widget: *mut c_void, class_name: &str) {
    if let Ok(c_class) = CString::new(class_name) {
        unsafe {
            (api.gtk_widget_add_css_class)(widget, c_class.as_ptr());
        }
    }
}

unsafe fn append_library_cards_gtk4(api: &Gtk4Api, page_box: *mut c_void) {
    let panels = [
		(
			"Collections",
			"Organize local wallpapers into curated collections (scaffold — local indexing pending).",
		),
		(
			"Recently Added",
			"Imported wallpapers and local packages will appear here once indexed.",
		),
		(
			"Storage & Backup",
			"Manage local wallpaper cache location, storage usage and backup snapshots.",
		),
	];
    for (heading, body) in panels {
        unsafe {
            let card = (api.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 4);
            add_css_class_4(api, card, "wl-card");
            if let Ok(c_h) = CString::new(heading) {
                let lbl = (api.gtk_label_new)(c_h.as_ptr());
                (api.gtk_label_set_xalign)(lbl, 0.0);
                add_css_class_4(api, lbl, "wl-brand-title");
                (api.gtk_box_append)(card, lbl);
            }
            if let Ok(c_b) = CString::new(body) {
                let lbl = (api.gtk_label_new)(c_b.as_ptr());
                (api.gtk_label_set_xalign)(lbl, 0.0);
                (api.gtk_label_set_wrap)(lbl, 1);
                add_css_class_4(api, lbl, "wl-muted");
                (api.gtk_box_append)(card, lbl);
            }
            (api.gtk_box_append)(page_box, card);
        }
    }
}

/// Runs `application` using dynamically loaded GTK 4.
pub(crate) fn run_gtk4(application: UiApplication) -> Result<(), UiError> {
    let api = Gtk4Api::load().map_err(UiError::Backend)?;
    let app_id = CString::new("io.winlook.Manager").expect("static string");
    let gtk_app = unsafe { (api.gtk_application_new)(app_id.as_ptr(), 0) };
    if gtk_app.is_null() {
        return Err(UiError::Backend(
            "gtk_application_new returned null".to_string(),
        ));
    }

    let mut ctx = Box::new(Gtk4ActivationContext {
        api: &api,
        app: &application,
        page_names: Vec::new(),
        stack: ptr::null_mut(),
    });

    let status = unsafe {
        let signal = CString::new("activate").expect("static string");
        let callback: GCallback = std::mem::transmute(on_gtk4_activate as *const ());
        (api.g_signal_connect_data)(
            gtk_app,
            signal.as_ptr(),
            callback,
            (&mut *ctx as *mut Gtk4ActivationContext).cast(),
            ptr::null_mut(),
            0,
        );
        let status = (api.g_application_run)(gtk_app, 0, ptr::null_mut());
        (api.g_object_unref)(gtk_app);
        status
    };

    if status != 0 {
        return Err(UiError::Backend(format!(
            "GTK4 application exited with status {status}"
        )));
    }
    Ok(())
}

struct Gtk3Api {
    _gtk: DynamicLibrary,
    _gobject: DynamicLibrary,
    gtk_init_check: unsafe extern "C" fn(*mut c_int, *mut *mut *mut c_char) -> c_int,
    gtk_window_new: unsafe extern "C" fn(c_int) -> *mut c_void,
    gtk_window_set_title: unsafe extern "C" fn(*mut c_void, *const c_char),
    gtk_window_set_default_size: unsafe extern "C" fn(*mut c_void, c_int, c_int),
    gtk_container_add: unsafe extern "C" fn(*mut c_void, *mut c_void),
    gtk_box_new: unsafe extern "C" fn(c_int, c_int) -> *mut c_void,
    gtk_box_pack_start: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, c_int, c_uint),
    gtk_stack_new: unsafe extern "C" fn() -> *mut c_void,
    gtk_stack_add_titled:
        unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char, *const c_char),
    gtk_stack_set_visible_child_name: unsafe extern "C" fn(*mut c_void, *const c_char),
    gtk_stack_sidebar_new: unsafe extern "C" fn() -> *mut c_void,
    gtk_stack_sidebar_set_stack: unsafe extern "C" fn(*mut c_void, *mut c_void),
    gtk_label_new: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    gtk_label_set_line_wrap: unsafe extern "C" fn(*mut c_void, c_int),
    gtk_widget_set_size_request: unsafe extern "C" fn(*mut c_void, c_int, c_int),
    gtk_widget_show_all: unsafe extern "C" fn(*mut c_void),
    gtk_main: unsafe extern "C" fn(),
    gtk_main_quit: unsafe extern "C" fn(),
    g_signal_connect_data: unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        GCallback,
        *mut c_void,
        *mut c_void,
        c_int,
    ) -> c_ulong,
}

impl Gtk3Api {
    fn load() -> Result<Self, String> {
        let gtk = DynamicLibrary::open_any(&["libgtk-3.so.0", "libgtk-3.so"])?;
        let gobject = DynamicLibrary::open_any(&["libgobject-2.0.so.0", "libgobject-2.0.so"])?;

        unsafe {
            Ok(Self {
                gtk_init_check: gtk.symbol("gtk_init_check")?,
                gtk_window_new: gtk.symbol("gtk_window_new")?,
                gtk_window_set_title: gtk.symbol("gtk_window_set_title")?,
                gtk_window_set_default_size: gtk.symbol("gtk_window_set_default_size")?,
                gtk_container_add: gtk.symbol("gtk_container_add")?,
                gtk_box_new: gtk.symbol("gtk_box_new")?,
                gtk_box_pack_start: gtk.symbol("gtk_box_pack_start")?,
                gtk_stack_new: gtk.symbol("gtk_stack_new")?,
                gtk_stack_add_titled: gtk.symbol("gtk_stack_add_titled")?,
                gtk_stack_set_visible_child_name: gtk.symbol("gtk_stack_set_visible_child_name")?,
                gtk_stack_sidebar_new: gtk.symbol("gtk_stack_sidebar_new")?,
                gtk_stack_sidebar_set_stack: gtk.symbol("gtk_stack_sidebar_set_stack")?,
                gtk_label_new: gtk.symbol("gtk_label_new")?,
                gtk_label_set_line_wrap: gtk.symbol("gtk_label_set_line_wrap")?,
                gtk_widget_set_size_request: gtk.symbol("gtk_widget_set_size_request")?,
                gtk_widget_show_all: gtk.symbol("gtk_widget_show_all")?,
                gtk_main: gtk.symbol("gtk_main")?,
                gtk_main_quit: gtk.symbol("gtk_main_quit")?,
                g_signal_connect_data: gobject.symbol("g_signal_connect_data")?,
                _gtk: gtk,
                _gobject: gobject,
            })
        }
    }
}

unsafe extern "C" fn on_gtk3_destroy(_widget: *mut c_void, user_data: *mut c_void) {
    if !user_data.is_null() {
        let quit: unsafe extern "C" fn() = unsafe { std::mem::transmute(user_data) };
        unsafe { quit() };
    }
}

/// Runs `application` using dynamically loaded GTK 3.
pub(crate) fn run_gtk3(application: UiApplication) -> Result<(), UiError> {
    let api = Gtk3Api::load().map_err(UiError::Backend)?;
    let mut argc: c_int = 0;
    let mut argv: *mut *mut c_char = ptr::null_mut();
    let ok = unsafe { (api.gtk_init_check)(&mut argc, &mut argv) };
    if ok == 0 {
        return Err(UiError::Backend(
            "gtk_init_check failed (is DISPLAY or WAYLAND_DISPLAY set?)".to_string(),
        ));
    }

    let window = unsafe { (api.gtk_window_new)(GTK_WINDOW_TOPLEVEL) };
    if window.is_null() {
        return Err(UiError::Backend("gtk_window_new returned null".to_string()));
    }

    let c_title = CString::new(application.window_config().title())
        .unwrap_or_else(|_| CString::new("WinLook").expect("static string"));
    unsafe {
        (api.gtk_window_set_title)(window, c_title.as_ptr());
        (api.gtk_window_set_default_size)(
            window,
            application.window_config().width() as c_int,
            application.window_config().height() as c_int,
        );
    }

    let root = unsafe { (api.gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 0) };
    let stack = unsafe { (api.gtk_stack_new)() };
    let sidebar = unsafe { (api.gtk_stack_sidebar_new)() };
    unsafe {
        (api.gtk_widget_set_size_request)(sidebar, 240, -1);
        (api.gtk_stack_sidebar_set_stack)(sidebar, stack);
    }

    for page in application.pages() {
        let page_box = unsafe { (api.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 10) };
        if let Ok(c_title) = CString::new(page.title()) {
            unsafe {
                let lbl = (api.gtk_label_new)(c_title.as_ptr());
                (api.gtk_box_pack_start)(page_box, lbl, 0, 0, 6);
            }
        }
        if let Ok(c_desc) = CString::new(page.description()) {
            unsafe {
                let lbl = (api.gtk_label_new)(c_desc.as_ptr());
                (api.gtk_label_set_line_wrap)(lbl, 1);
                (api.gtk_box_pack_start)(page_box, lbl, 0, 0, 6);
            }
        }
        let c_id = CString::new(page.id())
            .unwrap_or_else(|_| CString::new("page").expect("static string"));
        let c_label = CString::new(page.title())
            .unwrap_or_else(|_| CString::new("Page").expect("static string"));
        unsafe {
            (api.gtk_stack_add_titled)(stack, page_box, c_id.as_ptr(), c_label.as_ptr());
        }
    }

    let initial = application.initial_page_id();
    if !initial.is_empty() {
        if let Ok(c_init) = CString::new(initial) {
            unsafe {
                (api.gtk_stack_set_visible_child_name)(stack, c_init.as_ptr());
            }
        }
    }

    unsafe {
        (api.gtk_box_pack_start)(root, sidebar, 0, 1, 0);
        (api.gtk_box_pack_start)(root, stack, 1, 1, 12);
        (api.gtk_container_add)(window, root);

        let signal = CString::new("destroy").expect("static string");
        let callback: GCallback = std::mem::transmute(on_gtk3_destroy as *const ());
        let quit_ptr: *mut c_void = std::mem::transmute(api.gtk_main_quit);
        (api.g_signal_connect_data)(
            window,
            signal.as_ptr(),
            callback,
            quit_ptr,
            ptr::null_mut(),
            0,
        );

        (api.gtk_widget_show_all)(window);
        (api.gtk_main)();
    }

    Ok(())
}
