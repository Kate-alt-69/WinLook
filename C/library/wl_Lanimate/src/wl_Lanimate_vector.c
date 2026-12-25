#include "wl_Lanimate.h"

#include <math.h>
#include <stddef.h>
#include <string.h>

static double wl_Lanimate_vec_clamp01(double value)
{
    if (value != value) return 0.0;
    if (value < 0.0) return 0.0;
    if (value > 1.0) return 1.0;
    return value;
}

wl_Lanimate_rgba wl_Lanimate_rgba_premultiply(wl_Lanimate_rgba color)
{
    double alpha;
    wl_Lanimate_rgba out;

    alpha = wl_Lanimate_vec_clamp01(color.a);
    out.r = color.r * alpha;
    out.g = color.g * alpha;
    out.b = color.b * alpha;
    out.a = alpha;
    return out;
}

wl_Lanimate_rgba wl_Lanimate_rgba_unpremultiply(wl_Lanimate_rgba color)
{
    double alpha;
    wl_Lanimate_rgba out;

    alpha = wl_Lanimate_vec_clamp01(color.a);
    if (alpha <= 1e-12) {
        out.r = 0.0;
        out.g = 0.0;
        out.b = 0.0;
        out.a = 0.0;
        return out;
    }
    out.r = color.r / alpha;
    out.g = color.g / alpha;
    out.b = color.b / alpha;
    out.a = alpha;
    return out;
}

wl_Lanimate_matrix3x2 wl_Lanimate_matrix3x2_translation(double dx, double dy)
{
    wl_Lanimate_matrix3x2 matrix;

    matrix = wl_Lanimate_matrix3x2_identity();
    matrix.dx = dx;
    matrix.dy = dy;
    return matrix;
}

wl_Lanimate_matrix3x2 wl_Lanimate_matrix3x2_scale(double sx, double sy)
{
    wl_Lanimate_matrix3x2 matrix;

    matrix = wl_Lanimate_matrix3x2_identity();
    matrix.m11 = sx;
    matrix.m22 = sy;
    return matrix;
}

wl_Lanimate_matrix3x2 wl_Lanimate_matrix3x2_rotation(double radians)
{
    double c;
    double s;
    wl_Lanimate_matrix3x2 matrix;

    c = cos(radians);
    s = sin(radians);
    matrix.m11 = c;
    matrix.m12 = s;
    matrix.m21 = -s;
    matrix.m22 = c;
    matrix.dx = 0.0;
    matrix.dy = 0.0;
    return matrix;
}

wl_Lanimate_matrix3x2 wl_Lanimate_transform2d_to_matrix(wl_Lanimate_transform2d transform)
{
    wl_Lanimate_matrix3x2 t;
    wl_Lanimate_matrix3x2 r;
    wl_Lanimate_matrix3x2 s;

    t = wl_Lanimate_matrix3x2_translation(transform.translation.x, transform.translation.y);
    r = wl_Lanimate_matrix3x2_rotation(transform.rotation_radians);
    s = wl_Lanimate_matrix3x2_scale(transform.scale.x, transform.scale.y);
    return wl_Lanimate_matrix3x2_compose(t, wl_Lanimate_matrix3x2_compose(r, s));
}

wl_Lanimate_vector_style wl_Lanimate_vector_style_default(void)
{
    wl_Lanimate_vector_style style;

    memset(&style, 0, sizeof(style));
    style.fill.kind = WL_LANIMATE_PAINT_NONE;
    style.stroke.kind = WL_LANIMATE_PAINT_NONE;
    style.stroke_width = 1.0;
    style.stroke_cap = WL_LANIMATE_STROKE_CAP_BUTT;
    style.stroke_join = WL_LANIMATE_STROKE_JOIN_MITER;
    style.miter_limit = 4.0;
    style.fill_rule = WL_LANIMATE_FILL_NON_ZERO;
    style.alpha_mode = WL_LANIMATE_ALPHA_STRAIGHT;
    style.opacity = wl_Lanimate_opacity_make(1.0);
    return style;
}
