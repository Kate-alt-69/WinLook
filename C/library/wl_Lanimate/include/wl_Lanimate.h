#ifndef WL_LANIMATE_H
#define WL_LANIMATE_H

/*
 * Portable animation primitives for WinLook.
 * Keep the public header and implementation compatible with C89.
 * OS drawing, scheduling and window APIs belong in separate adapters.
 */

#define WL_LANIMATE_VERSION_MAJOR 0
#define WL_LANIMATE_VERSION_MINOR 1
#define WL_LANIMATE_VERSION_PATCH 0
#define WL_LANIMATE_VERSION_PRERELEASE "alpha.2"
#define WL_LANIMATE_MAX_KEYFRAMES 64U

typedef enum wl_Lanimate_easing {
    WL_LANIMATE_LINEAR = 0,
    WL_LANIMATE_EASE_IN_QUAD = 1,
    WL_LANIMATE_EASE_OUT_QUAD = 2,
    WL_LANIMATE_EASE_IN_OUT_QUAD = 3,
    WL_LANIMATE_EASE_IN_CUBIC = 4,
    WL_LANIMATE_EASE_OUT_CUBIC = 5,
    WL_LANIMATE_EASE_IN_OUT_CUBIC = 6,
    WL_LANIMATE_EASE_IN_SINE = 7,
    WL_LANIMATE_EASE_OUT_SINE = 8,
    WL_LANIMATE_EASE_IN_OUT_SINE = 9,
    WL_LANIMATE_EASE_IN_QUART = 10,
    WL_LANIMATE_EASE_OUT_QUART = 11,
    WL_LANIMATE_EASE_IN_OUT_QUART = 12
} wl_Lanimate_easing;

typedef enum wl_Lanimate_state {
    WL_LANIMATE_PENDING = 0,
    WL_LANIMATE_RUNNING = 1,
    WL_LANIMATE_PAUSED = 2,
    WL_LANIMATE_FINISHED = 3,
    WL_LANIMATE_CANCELLED = 4
} wl_Lanimate_state;

typedef struct wl_Lanimate_tween {
    double from_value;
    double to_value;
    double duration_ms;
    double delay_ms;
    double elapsed_ms;
    wl_Lanimate_easing easing;
    wl_Lanimate_state state;
} wl_Lanimate_tween;

typedef struct wl_Lanimate_point2 {
    double x;
    double y;
} wl_Lanimate_point2;

typedef struct wl_Lanimate_rgba {
    double r;
    double g;
    double b;
    double a;
} wl_Lanimate_rgba;

typedef struct wl_Lanimate_vector3 { double x; double y; double z; } wl_Lanimate_vector3;
typedef struct wl_Lanimate_vector4 { double x; double y; double z; double w; } wl_Lanimate_vector4;
typedef struct wl_Lanimate_rect { double x; double y; double width; double height; } wl_Lanimate_rect;
typedef struct wl_Lanimate_matrix3x2 {
    double m11; double m12; double m21; double m22; double dx; double dy;
} wl_Lanimate_matrix3x2;
typedef struct wl_Lanimate_transform2d {
    wl_Lanimate_point2 translation;
    wl_Lanimate_point2 scale;
    double rotation_radians;
} wl_Lanimate_transform2d;

typedef struct wl_Lanimate_opacity { double value; } wl_Lanimate_opacity;

typedef struct wl_Lanimate_keyframe {
    double at_ms;
    double value;
    wl_Lanimate_easing easing_to_next;
} wl_Lanimate_keyframe;

typedef struct wl_Lanimate_track {
    const wl_Lanimate_keyframe *keyframes;
    unsigned int count;
} wl_Lanimate_track;

/* Per-playback lookup state; one cursor for each animated track. */
typedef struct wl_Lanimate_track_cursor {
    unsigned int segment_index;
} wl_Lanimate_track_cursor;

typedef enum wl_Lanimate_direction {
    WL_LANIMATE_DIRECTION_NORMAL = 0,
    WL_LANIMATE_DIRECTION_REVERSE = 1,
    WL_LANIMATE_DIRECTION_ALTERNATE = 2,
    WL_LANIMATE_DIRECTION_ALTERNATE_REVERSE = 3
} wl_Lanimate_direction;

typedef enum wl_Lanimate_fill_mode {
    WL_LANIMATE_FILL_NONE = 0,
    WL_LANIMATE_FILL_FORWARDS = 1,
    WL_LANIMATE_FILL_BACKWARDS = 2,
    WL_LANIMATE_FILL_BOTH = 3
} wl_Lanimate_fill_mode;

/* Caller-owned animation controller; the borrowed track must outlive it.
 * iterations==0 means infinite; no heap allocation or scheduler is used. */
typedef struct wl_Lanimate_animation {
    wl_Lanimate_track track;
    wl_Lanimate_track_cursor cursor;
    double duration_ms;
    double delay_ms;
    double elapsed_ms;
    unsigned int iterations;
    wl_Lanimate_direction direction;
    wl_Lanimate_fill_mode fill_mode;
    wl_Lanimate_state state;
} wl_Lanimate_animation;

typedef enum wl_Lanimate_result {
    WL_LANIMATE_OK = 0,
    WL_LANIMATE_INVALID_ARGUMENT = 1,
    WL_LANIMATE_INVALID_KEYFRAME_ORDER = 2,
    WL_LANIMATE_INVALID_KEYFRAME_TIME = 3,
    WL_LANIMATE_NO_VALUE = 4,
    WL_LANIMATE_NO_FRAME = 5,
    WL_LANIMATE_INVALID_KEYFRAME_COUNT = 6
} wl_Lanimate_result;

/* One host-owned frame clock shared by every animation in a scene. */
typedef struct wl_Lanimate_frame_clock {
    double target_interval_ms;
    double maximum_delta_ms;
    double last_timestamp_ms;
    double last_frame_timestamp_ms;
    double phase_elapsed_ms;
    unsigned long frame_index;
    unsigned int has_last_timestamp;
    unsigned int paused;
} wl_Lanimate_frame_clock;

typedef struct wl_Lanimate_frame_tick {
    double timestamp_ms;
    double delta_ms;
    unsigned long frame_index;
} wl_Lanimate_frame_tick;

#define WL_LANIMATE_FRAME_60_FPS_INTERVAL_MS 16.666665
#define WL_LANIMATE_FRAME_DEFAULT_MAXIMUM_DELTA_MS 100.0


/* Vector/geometry helpers. Matrix composition applies rhs, then self. */
wl_Lanimate_vector3 wl_Lanimate_vector3_lerp(wl_Lanimate_vector3 from_value, wl_Lanimate_vector3 to_value, double progress);
wl_Lanimate_vector4 wl_Lanimate_vector4_lerp(wl_Lanimate_vector4 from_value, wl_Lanimate_vector4 to_value, double progress);
wl_Lanimate_rect wl_Lanimate_rect_lerp(wl_Lanimate_rect from_value, wl_Lanimate_rect to_value, double progress);
wl_Lanimate_matrix3x2 wl_Lanimate_matrix3x2_identity(void);
wl_Lanimate_matrix3x2 wl_Lanimate_matrix3x2_compose(wl_Lanimate_matrix3x2 self, wl_Lanimate_matrix3x2 rhs);
wl_Lanimate_point2 wl_Lanimate_matrix3x2_transform_point(wl_Lanimate_matrix3x2 matrix, wl_Lanimate_point2 point);
wl_Lanimate_opacity wl_Lanimate_opacity_make(double value);
wl_Lanimate_transform2d wl_Lanimate_transform2d_lerp(wl_Lanimate_transform2d from_value, wl_Lanimate_transform2d to_value, double progress);

/* Returns eased progress. Input is clamped to [0, 1]; NaN maps to zero. */
double wl_Lanimate_ease(wl_Lanimate_easing easing, double progress);

/* Value helpers interpolate all fields; RGBA channels are not clamped. */
wl_Lanimate_point2 wl_Lanimate_point2_lerp(wl_Lanimate_point2 from_value,
                                            wl_Lanimate_point2 to_value,
                                            double progress);
wl_Lanimate_rgba wl_Lanimate_rgba_lerp(wl_Lanimate_rgba from_value,
                                        wl_Lanimate_rgba to_value,
                                        double progress);

/* Caller owns the struct; no heap allocation is performed. elapsed_ms includes delay_ms. */
void wl_Lanimate_tween_init(wl_Lanimate_tween *tween,
                            double from_value,
                            double to_value,
                            double duration_ms,
                            wl_Lanimate_easing easing);
void wl_Lanimate_tween_init_delayed(wl_Lanimate_tween *tween,
                                    double from_value,
                                    double to_value,
                                    double duration_ms,
                                    double delay_ms,
                                    wl_Lanimate_easing easing);
double wl_Lanimate_tween_progress(const wl_Lanimate_tween *tween);
double wl_Lanimate_tween_value(const wl_Lanimate_tween *tween);
double wl_Lanimate_tween_advance(wl_Lanimate_tween *tween, double delta_ms);
void wl_Lanimate_tween_pause(wl_Lanimate_tween *tween);
void wl_Lanimate_tween_resume(wl_Lanimate_tween *tween);
void wl_Lanimate_tween_cancel(wl_Lanimate_tween *tween);
void wl_Lanimate_tween_restart(wl_Lanimate_tween *tween);

/*
 * A track references caller-owned, strictly increasing, non-negative keyframes.
 * The caller must keep the array alive while the track is used. Sampling is
 * allocation-free. A failed initialization clears the output track when possible.
 */
wl_Lanimate_result wl_Lanimate_track_init(wl_Lanimate_track *track,
                                           const wl_Lanimate_keyframe *keyframes,
                                           unsigned int count);
double wl_Lanimate_track_sample(const wl_Lanimate_track *track, double at_ms);
void wl_Lanimate_track_cursor_reset(wl_Lanimate_track_cursor *cursor);
double wl_Lanimate_track_sample_cached(
    const wl_Lanimate_track *track,
    wl_Lanimate_track_cursor *cursor,
    double at_ms
);

/* One application frame loop should advance all active animations. */
wl_Lanimate_result wl_Lanimate_animation_init(
    wl_Lanimate_animation *animation,
    const wl_Lanimate_track *track,
    double duration_ms,
    double delay_ms,
    unsigned int iterations,
    wl_Lanimate_direction direction,
    wl_Lanimate_fill_mode fill_mode
);
wl_Lanimate_result wl_Lanimate_animation_sample(
    wl_Lanimate_animation *animation,
    double *value_out
);
wl_Lanimate_result wl_Lanimate_animation_advance(
    wl_Lanimate_animation *animation,
    double delta_ms,
    double *value_out
);
void wl_Lanimate_animation_pause(wl_Lanimate_animation *animation);
void wl_Lanimate_animation_resume(wl_Lanimate_animation *animation);
void wl_Lanimate_animation_cancel(wl_Lanimate_animation *animation);
void wl_Lanimate_animation_restart(wl_Lanimate_animation *animation);

/*
 * Host-driven frame clock. It creates no timer or worker. The host passes
 * monotonic milliseconds from one application clock and shares each emitted
 * delta across every active animation. First tick emits a zero delta.
 */
wl_Lanimate_result wl_Lanimate_frame_clock_init(
    wl_Lanimate_frame_clock *clock,
    double target_interval_ms,
    double maximum_delta_ms
);
wl_Lanimate_result wl_Lanimate_frame_clock_tick(
    wl_Lanimate_frame_clock *clock,
    double now_ms,
    wl_Lanimate_frame_tick *tick_out
);
void wl_Lanimate_frame_clock_pause(wl_Lanimate_frame_clock *clock);
wl_Lanimate_result wl_Lanimate_frame_clock_resume(
    wl_Lanimate_frame_clock *clock,
    double now_ms
);
void wl_Lanimate_frame_clock_reset(wl_Lanimate_frame_clock *clock);

/* Vector paint, alpha-mode, SVG path, and trigger/stagger extensions. */
typedef wl_Lanimate_point2 wl_Lanimate_vector2;

#define WL_LANIMATE_MAX_GRADIENT_STOPS 16U
#define WL_LANIMATE_MAX_SVG_INPUT_BYTES 65536U
#define WL_LANIMATE_MAX_SVG_COMMANDS 4096U

typedef enum wl_Lanimate_alpha_mode {
    WL_LANIMATE_ALPHA_STRAIGHT = 0,
    WL_LANIMATE_ALPHA_PREMULTIPLIED = 1
} wl_Lanimate_alpha_mode;

typedef enum wl_Lanimate_fill_rule {
    WL_LANIMATE_FILL_NON_ZERO = 0,
    WL_LANIMATE_FILL_EVEN_ODD = 1
} wl_Lanimate_fill_rule;

typedef enum wl_Lanimate_stroke_cap {
    WL_LANIMATE_STROKE_CAP_BUTT = 0,
    WL_LANIMATE_STROKE_CAP_ROUND = 1,
    WL_LANIMATE_STROKE_CAP_SQUARE = 2
} wl_Lanimate_stroke_cap;

typedef enum wl_Lanimate_stroke_join {
    WL_LANIMATE_STROKE_JOIN_MITER = 0,
    WL_LANIMATE_STROKE_JOIN_ROUND = 1,
    WL_LANIMATE_STROKE_JOIN_BEVEL = 2
} wl_Lanimate_stroke_join;

typedef struct wl_Lanimate_gradient_stop {
    double offset;
    wl_Lanimate_rgba color;
} wl_Lanimate_gradient_stop;

typedef struct wl_Lanimate_linear_gradient {
    wl_Lanimate_point2 start;
    wl_Lanimate_point2 end;
    wl_Lanimate_gradient_stop stops[WL_LANIMATE_MAX_GRADIENT_STOPS];
    unsigned int stop_count;
} wl_Lanimate_linear_gradient;

typedef struct wl_Lanimate_radial_gradient {
    wl_Lanimate_point2 center;
    double radius;
    wl_Lanimate_gradient_stop stops[WL_LANIMATE_MAX_GRADIENT_STOPS];
    unsigned int stop_count;
} wl_Lanimate_radial_gradient;

typedef enum wl_Lanimate_paint_kind {
    WL_LANIMATE_PAINT_NONE = 0,
    WL_LANIMATE_PAINT_SOLID = 1,
    WL_LANIMATE_PAINT_LINEAR_GRADIENT = 2,
    WL_LANIMATE_PAINT_RADIAL_GRADIENT = 3
} wl_Lanimate_paint_kind;

typedef struct wl_Lanimate_paint {
    wl_Lanimate_paint_kind kind;
    wl_Lanimate_rgba solid;
    wl_Lanimate_linear_gradient linear;
    wl_Lanimate_radial_gradient radial;
} wl_Lanimate_paint;

typedef struct wl_Lanimate_vector_style {
    wl_Lanimate_paint fill;
    wl_Lanimate_paint stroke;
    double stroke_width;
    wl_Lanimate_stroke_cap stroke_cap;
    wl_Lanimate_stroke_join stroke_join;
    double miter_limit;
    wl_Lanimate_fill_rule fill_rule;
    wl_Lanimate_alpha_mode alpha_mode;
    wl_Lanimate_opacity opacity;
} wl_Lanimate_vector_style;

typedef enum wl_Lanimate_path_command_kind {
    WL_LANIMATE_PATH_MOVE_TO = 0,
    WL_LANIMATE_PATH_LINE_TO = 1,
    WL_LANIMATE_PATH_CUBIC_TO = 2,
    WL_LANIMATE_PATH_QUAD_TO = 3,
    WL_LANIMATE_PATH_ARC_TO = 4,
    WL_LANIMATE_PATH_CLOSE = 5
} wl_Lanimate_path_command_kind;

typedef struct wl_Lanimate_path_command {
    wl_Lanimate_path_command_kind kind;
    wl_Lanimate_point2 p1;
    wl_Lanimate_point2 p2;
    wl_Lanimate_point2 p3;
    double rx;
    double ry;
    double x_axis_rotation_deg;
    unsigned int large_arc;
    unsigned int sweep;
} wl_Lanimate_path_command;

typedef struct wl_Lanimate_vector_path {
    const wl_Lanimate_path_command *commands;
    unsigned int count;
} wl_Lanimate_vector_path;

typedef struct wl_Lanimate_vector_item {
    wl_Lanimate_vector_path path;
    wl_Lanimate_transform2d transform;
    wl_Lanimate_vector_style style;
    wl_Lanimate_rect clip_rect;
    unsigned int has_clip_rect;
} wl_Lanimate_vector_item;

typedef struct wl_Lanimate_vector_document {
    double width;
    double height;
    wl_Lanimate_rect view_box;
    unsigned int has_view_box;
    const wl_Lanimate_vector_item *items;
    unsigned int item_count;
} wl_Lanimate_vector_document;

typedef enum wl_Lanimate_trigger_source {
    WL_LANIMATE_TRIGGER_WINDOW_ACTIVATED = 0,
    WL_LANIMATE_TRIGGER_WINDOW_CREATED = 1,
    WL_LANIMATE_TRIGGER_WINDOW_DESTROYED = 2,
    WL_LANIMATE_TRIGGER_WINDOW_SHOWN = 3,
    WL_LANIMATE_TRIGGER_WINDOW_GEOMETRY_CHANGED = 4,
    WL_LANIMATE_TRIGGER_WINDOW_MINIMIZED = 5,
    WL_LANIMATE_TRIGGER_WINDOW_RESTORED = 6,
    WL_LANIMATE_TRIGGER_POINTER_ENTER = 7,
    WL_LANIMATE_TRIGGER_POINTER_LEAVE = 8,
    WL_LANIMATE_TRIGGER_PRESS = 9,
    WL_LANIMATE_TRIGGER_FOCUS = 10,
    WL_LANIMATE_TRIGGER_CUSTOM = 11
} wl_Lanimate_trigger_source;

typedef enum wl_Lanimate_trigger_reaction {
    WL_LANIMATE_REACTION_PLAY = 0,
    WL_LANIMATE_REACTION_PAUSE = 1,
    WL_LANIMATE_REACTION_RESUME = 2,
    WL_LANIMATE_REACTION_CANCEL = 3,
    WL_LANIMATE_REACTION_RESTART = 4
} wl_Lanimate_trigger_reaction;

typedef struct wl_Lanimate_trigger_rule {
    wl_Lanimate_trigger_source source;
    unsigned int custom_id;
    wl_Lanimate_trigger_reaction reaction;
} wl_Lanimate_trigger_rule;

typedef struct wl_Lanimate_stagger_schedule {
    double base_delay_ms;
    double step_delay_ms;
} wl_Lanimate_stagger_schedule;

wl_Lanimate_rgba wl_Lanimate_rgba_premultiply(wl_Lanimate_rgba color);
wl_Lanimate_rgba wl_Lanimate_rgba_unpremultiply(wl_Lanimate_rgba color);
wl_Lanimate_matrix3x2 wl_Lanimate_matrix3x2_translation(double dx, double dy);
wl_Lanimate_matrix3x2 wl_Lanimate_matrix3x2_scale(double sx, double sy);
wl_Lanimate_matrix3x2 wl_Lanimate_matrix3x2_rotation(double radians);
wl_Lanimate_matrix3x2 wl_Lanimate_transform2d_to_matrix(wl_Lanimate_transform2d transform);
wl_Lanimate_vector_style wl_Lanimate_vector_style_default(void);

/* Parses an SVG `d` path string into caller-owned commands without heap allocation. */
wl_Lanimate_result wl_Lanimate_svg_parse_path(
    const char *path_data,
    unsigned int path_len,
    wl_Lanimate_path_command *out_commands,
    unsigned int max_commands,
    unsigned int *out_count
);

void wl_Lanimate_trigger_apply_tween(
    wl_Lanimate_trigger_reaction reaction,
    wl_Lanimate_tween *tween
);
void wl_Lanimate_trigger_apply_animation(
    wl_Lanimate_trigger_reaction reaction,
    wl_Lanimate_animation *animation
);
int wl_Lanimate_trigger_rule_evaluate(
    wl_Lanimate_trigger_rule rule,
    wl_Lanimate_trigger_source source,
    unsigned int custom_id,
    wl_Lanimate_trigger_reaction *reaction_out
);
double wl_Lanimate_stagger_delay_ms(
    wl_Lanimate_stagger_schedule schedule,
    unsigned int index
);

#endif /* WL_LANIMATE_H */
