//! Translates the shared `UiApplication` theme and palette into GTK CSS.

use std::fmt::Write;
use wl_ui_core::{UiApplication, UiColor};

fn format_rgba(color: UiColor) -> String {
    if color.alpha == 255 {
        format!("#{:02x}{:02x}{:02x}", color.red, color.green, color.blue)
    } else {
        let alpha = f64::from(color.alpha) / 255.0;
        format!(
            "rgba({}, {}, {}, {:.3})",
            color.red, color.green, color.blue, alpha
        )
    }
}

/// Builds a GTK3/GTK4-compatible stylesheet from `application.theme_ref()` and
/// its resolved `UiPalette`.
pub(crate) fn build_gtk_css(application: &UiApplication) -> String {
    let theme = application.theme_ref();
    let palette = theme.palette();
    let metrics = theme.metrics_tokens();
    let typography = theme.typography_tokens();

    let bg = format_rgba(palette.window);
    let surface = format_rgba(palette.surface);
    let surface_alt = format_rgba(palette.surface_alt);
    let text = format_rgba(palette.text_primary);
    let muted = format_rgba(palette.text_secondary);
    let accent = format_rgba(palette.accent);
    let accent_text = format_rgba(palette.accent_text);
    let border = format_rgba(palette.border);

    let pad_sm = (metrics.spacing_unit * 2.0).round() as i32;
    let pad_md = (metrics.spacing_unit * 3.0).round() as i32;
    let pad_lg = metrics.content_padding.round() as i32;
    let radius = metrics.radius_md.round() as i32;

    let mut css = String::with_capacity(1024);
    let _ = writeln!(
		css,
		"window.wl-window {{\n\tbackground-color: {bg};\n\tcolor: {text};\n\tfont-size: {:.0}px;\n}}",
		typography.size_md
	);
    let _ = writeln!(
		css,
		".wl-sidebar {{\n\tbackground-color: {surface};\n\tborder-right: 1px solid {border};\n\tpadding: {pad_sm}px;\n}}"
	);
    let _ = writeln!(
        css,
        ".wl-brand {{\n\tpadding: {pad_sm}px;\n\tborder-bottom: 1px solid {border};\n}}"
    );
    let _ = writeln!(
		css,
		".wl-brand-mark {{\n\tbackground-color: {accent};\n\tcolor: {accent_text};\n\tborder-radius: {radius}px;\n\tpadding: 6px 10px;\n\tfont-weight: 700;\n}}"
	);
    let _ = writeln!(
        css,
        ".wl-brand-title {{\n\tcolor: {text};\n\tfont-weight: 700;\n\tfont-size: {:.0}px;\n}}",
        typography.size_lg
    );
    let _ = writeln!(
        css,
        ".wl-brand-tagline, .wl-page-description, .wl-muted {{\n\tcolor: {muted};\n}}"
    );
    let _ = writeln!(
		css,
		".wl-nav-list row {{\n\tborder-radius: {radius}px;\n\tpadding: 6px 10px;\n\tmargin-bottom: 2px;\n}}"
	);
    let _ = writeln!(
        css,
        ".wl-nav-list row:selected {{\n\tbackground-color: {accent};\n\tcolor: {accent_text};\n}}"
    );
    let _ = writeln!(
        css,
        ".wl-content {{\n\tbackground-color: {bg};\n\tpadding: {pad_lg}px;\n}}"
    );
    let _ = writeln!(
        css,
        ".wl-page-title {{\n\tcolor: {text};\n\tfont-size: {:.0}px;\n\tfont-weight: 700;\n}}",
        typography.size_xl
    );
    let _ = writeln!(
		css,
		".wl-card, .wl-tile {{\n\tbackground-color: {surface_alt};\n\tborder: 1px solid {border};\n\tborder-radius: {radius}px;\n\tpadding: {pad_md}px;\n}}"
	);
    css
}
