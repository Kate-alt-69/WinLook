#include <assert.h>
#include <math.h>
#include <string.h>

#include "wl_Lanimate.h"

static int near_value(double actual, double expected)
{
    return fabs(actual - expected) < 0.000001;
}

static void test_tween_lifecycle(void)
{
    wl_Lanimate_tween tween;
    wl_Lanimate_tween_init(&tween, 0.0, 10.0, 100.0, WL_LANIMATE_LINEAR);
    assert(tween.state == WL_LANIMATE_PENDING);
    assert(near_value(wl_Lanimate_tween_progress(&tween), 0.0));
    assert(near_value(wl_Lanimate_tween_advance(&tween, 25.0), 2.5));
    assert(tween.state == WL_LANIMATE_RUNNING);
    wl_Lanimate_tween_pause(&tween);
    assert(tween.state == WL_LANIMATE_PAUSED);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 50.0), 2.5));
    wl_Lanimate_tween_resume(&tween);
    assert(tween.state == WL_LANIMATE_RUNNING);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 75.0), 10.0));
    assert(tween.state == WL_LANIMATE_FINISHED);
    assert(near_value(wl_Lanimate_tween_progress(&tween), 1.0));

    wl_Lanimate_tween_init(&tween, 0.0, 1.0, 100.0, WL_LANIMATE_LINEAR);
    wl_Lanimate_tween_advance(&tween, 10.0);
    wl_Lanimate_tween_cancel(&tween);
    assert(tween.state == WL_LANIMATE_CANCELLED);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 90.0), 0.1));
    wl_Lanimate_tween_restart(&tween);
    assert(tween.state == WL_LANIMATE_PENDING);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 50.0), 0.5));
}

static void test_tween_delay(void)
{
    wl_Lanimate_tween tween;
    wl_Lanimate_tween_init_delayed(&tween, 0.0, 10.0, 100.0, 50.0,
                                   WL_LANIMATE_LINEAR);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 25.0), 0.0));
    assert(tween.state == WL_LANIMATE_PENDING);
    wl_Lanimate_tween_pause(&tween);
    assert(tween.state == WL_LANIMATE_PAUSED);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 500.0), 0.0));
    wl_Lanimate_tween_resume(&tween);
    assert(tween.state == WL_LANIMATE_PENDING);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 25.0), 0.0));
    assert(tween.state == WL_LANIMATE_RUNNING);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 50.0), 5.0));
    assert(near_value(wl_Lanimate_tween_advance(&tween, 50.0), 10.0));
    assert(tween.state == WL_LANIMATE_FINISHED);

    wl_Lanimate_tween_init_delayed(&tween, 1.0, 4.0, 0.0, 25.0,
                                   WL_LANIMATE_LINEAR);
    assert(near_value(wl_Lanimate_tween_value(&tween), 1.0));
    assert(near_value(wl_Lanimate_tween_advance(&tween, 24.0), 1.0));
    assert(tween.state == WL_LANIMATE_PENDING);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 1.0), 4.0));
    assert(tween.state == WL_LANIMATE_FINISHED);
}

static void test_easing_and_values(void)
{
    wl_Lanimate_point2 p0;
    wl_Lanimate_point2 p1;
    wl_Lanimate_point2 p;
    wl_Lanimate_rgba c0;
    wl_Lanimate_rgba c1;
    wl_Lanimate_rgba c;
    unsigned int step;
    double t;
    double reference;

    assert(near_value(wl_Lanimate_ease(WL_LANIMATE_EASE_IN_OUT_CUBIC, -1.0), 0.0));
    assert(near_value(wl_Lanimate_ease(WL_LANIMATE_EASE_IN_OUT_CUBIC, 2.0), 1.0));
    assert(near_value(wl_Lanimate_ease(WL_LANIMATE_LINEAR, 0.5), 0.5));
    assert(near_value(wl_Lanimate_ease(WL_LANIMATE_EASE_OUT_QUART, 0.5), 0.9375));
    assert(near_value(wl_Lanimate_ease(WL_LANIMATE_EASE_IN_OUT_SINE, 0.5), 0.5));
    assert(near_value(wl_Lanimate_ease(WL_LANIMATE_EASE_IN_SINE, 1.0), 1.0));
    assert(near_value(wl_Lanimate_ease(WL_LANIMATE_EASE_OUT_SINE, 1.0), 1.0));

    for (step = 0U; step <= 1000U; ++step) {
        t = (double)step / 1000.0;
        reference = 1.0 - cos(t * 3.14159265358979323846 / 2.0);
        assert(fabs(wl_Lanimate_ease(WL_LANIMATE_EASE_IN_SINE, t) - reference) < 1.0e-9);
        reference = sin(t * 3.14159265358979323846 / 2.0);
        assert(fabs(wl_Lanimate_ease(WL_LANIMATE_EASE_OUT_SINE, t) - reference) < 1.0e-9);
        reference = (1.0 - cos(t * 3.14159265358979323846)) / 2.0;
        assert(fabs(wl_Lanimate_ease(WL_LANIMATE_EASE_IN_OUT_SINE, t) - reference) < 1.0e-9);
    }

    p0.x = 0.0; p0.y = 10.0;
    p1.x = 100.0; p1.y = 30.0;
    p = wl_Lanimate_point2_lerp(p0, p1, 0.5);
    assert(near_value(p.x, 50.0));
    assert(near_value(p.y, 20.0));

    c0.r = 0.0; c0.g = 10.0; c0.b = 20.0; c0.a = 30.0;
    c1.r = 100.0; c1.g = 110.0; c1.b = 120.0; c1.a = 130.0;
    c = wl_Lanimate_rgba_lerp(c0, c1, 0.5);
    assert(near_value(c.r, 50.0));
    assert(near_value(c.g, 60.0));
    assert(near_value(c.b, 70.0));
    assert(near_value(c.a, 80.0));
}

static void test_keyframe_track(void)
{
    wl_Lanimate_keyframe frames[3];
    wl_Lanimate_track track;
    wl_Lanimate_result result;

    frames[0].at_ms = 0.0;
    frames[0].value = 0.0;
    frames[0].easing_to_next = WL_LANIMATE_LINEAR;
    frames[1].at_ms = 100.0;
    frames[1].value = 20.0;
    frames[1].easing_to_next = WL_LANIMATE_EASE_IN_QUAD;
    frames[2].at_ms = 200.0;
    frames[2].value = 40.0;
    frames[2].easing_to_next = WL_LANIMATE_LINEAR;

    result = wl_Lanimate_track_init(&track, frames, 3);
    assert(result == WL_LANIMATE_OK);
    assert(near_value(wl_Lanimate_track_sample(&track, -1.0), 0.0));
    assert(near_value(wl_Lanimate_track_sample(&track, 50.0), 10.0));
    assert(near_value(wl_Lanimate_track_sample(&track, 150.0), 25.0));
    assert(near_value(wl_Lanimate_track_sample(&track, 250.0), 40.0));

    frames[1].at_ms = 0.0;
    result = wl_Lanimate_track_init(&track, frames, 3);
    assert(result == WL_LANIMATE_INVALID_KEYFRAME_ORDER);
    assert(track.keyframes == 0);

    frames[1].at_ms = -1.0;
    result = wl_Lanimate_track_init(&track, frames, 3);
    assert(result == WL_LANIMATE_INVALID_KEYFRAME_TIME);
    assert(track.keyframes == 0);

    assert(wl_Lanimate_track_init(&track, frames, 0) == WL_LANIMATE_INVALID_ARGUMENT);
    assert(wl_Lanimate_track_init(&track, 0, 2) == WL_LANIMATE_INVALID_ARGUMENT);
    assert(wl_Lanimate_track_sample(&track, 10.0) == 0.0);
}

static void test_track_keyframe_limit(void)
{
    wl_Lanimate_keyframe frames[WL_LANIMATE_MAX_KEYFRAMES + 1U];
    wl_Lanimate_track track;
    unsigned int i;

    for (i = 0U; i < WL_LANIMATE_MAX_KEYFRAMES + 1U; ++i) {
        frames[i].at_ms = (double)i;
        frames[i].value = (double)i;
        frames[i].easing_to_next = WL_LANIMATE_LINEAR;
    }
    assert(wl_Lanimate_track_init(
        &track, frames, WL_LANIMATE_MAX_KEYFRAMES + 1U
    ) == WL_LANIMATE_INVALID_KEYFRAME_COUNT);
    assert(track.keyframes == 0);
    assert(track.count == 0U);
}

static void test_single_keyframe_track(void)
{
    wl_Lanimate_keyframe frame;
    wl_Lanimate_track track;
    wl_Lanimate_track_cursor cursor;

    frame.at_ms = 12.0;
    frame.value = 42.0;
    frame.easing_to_next = WL_LANIMATE_LINEAR;
    assert(wl_Lanimate_track_init(&track, &frame, 1U) == WL_LANIMATE_OK);
    cursor.segment_index = 99U;
    assert(near_value(wl_Lanimate_track_sample_cached(&track, &cursor, 0.0), 42.0));
    assert(cursor.segment_index == 0U);
    assert(near_value(wl_Lanimate_track_sample_cached(&track, &cursor, 100.0), 42.0));
    assert(cursor.segment_index == 0U);
}

static void test_shared_frame_clock(void)
{
    wl_Lanimate_frame_clock clock;
    wl_Lanimate_frame_tick tick;
    unsigned int i;
    unsigned int emitted;
    double now_ms;

    assert(wl_Lanimate_frame_clock_init(&clock, 16.0, 100.0) == WL_LANIMATE_OK);
    assert(wl_Lanimate_frame_clock_tick(&clock, 1000.0, &tick) == WL_LANIMATE_OK);
    assert(tick.delta_ms == 0.0);
    assert(tick.frame_index == 0UL);
    assert(wl_Lanimate_frame_clock_tick(&clock, 1010.0, &tick) == WL_LANIMATE_NO_FRAME);
    assert(wl_Lanimate_frame_clock_tick(&clock, 1017.0, &tick) == WL_LANIMATE_OK);
    assert(near_value(tick.delta_ms, 17.0));
    assert(tick.frame_index == 1UL);

    wl_Lanimate_frame_clock_pause(&clock);
    assert(wl_Lanimate_frame_clock_tick(&clock, 1034.0, &tick) == WL_LANIMATE_NO_FRAME);
    assert(wl_Lanimate_frame_clock_resume(&clock, 5000.0) == WL_LANIMATE_OK);
    assert(wl_Lanimate_frame_clock_tick(&clock, 5005.0, &tick) == WL_LANIMATE_NO_FRAME);
    assert(wl_Lanimate_frame_clock_tick(&clock, 5017.0, &tick) == WL_LANIMATE_OK);
    assert(near_value(tick.delta_ms, 17.0));
    assert(wl_Lanimate_frame_clock_tick(&clock, 6000.0, &tick) == WL_LANIMATE_OK);
    assert(near_value(tick.delta_ms, 100.0));

    wl_Lanimate_frame_clock_reset(&clock);
    assert(wl_Lanimate_frame_clock_tick(&clock, 10.0, &tick) == WL_LANIMATE_OK);
    assert(tick.frame_index == 0UL);
    assert(wl_Lanimate_frame_clock_init(&clock, 16.0, 0.0) == WL_LANIMATE_INVALID_ARGUMENT);
    assert(wl_Lanimate_frame_clock_tick(&clock, -1.0, &tick) == WL_LANIMATE_INVALID_ARGUMENT);

    assert(wl_Lanimate_frame_clock_init(&clock, 16.666665, 100.0) == WL_LANIMATE_OK);
    now_ms = 0.0;
    emitted = 0U;
    assert(wl_Lanimate_frame_clock_tick(&clock, now_ms, &tick) == WL_LANIMATE_OK);
    for (i = 0U; i < 90U; ++i) {
        now_ms += 1000.0 / 90.0;
        if (wl_Lanimate_frame_clock_tick(&clock, now_ms, &tick) == WL_LANIMATE_OK) {
            emitted++;
        }
    }
    assert(emitted == 60U);

    assert(wl_Lanimate_frame_clock_init(&clock, 16.666665, 100.0) == WL_LANIMATE_OK);
    now_ms = 0.0;
    emitted = 0U;
    assert(wl_Lanimate_frame_clock_tick(&clock, now_ms, &tick) == WL_LANIMATE_OK);
    for (i = 0U; i < 144U; ++i) {
        now_ms += 1000.0 / 144.0;
        if (wl_Lanimate_frame_clock_tick(&clock, now_ms, &tick) == WL_LANIMATE_OK) {
            emitted++;
        }
    }
    assert(emitted == 60U);

    assert(wl_Lanimate_frame_clock_init(&clock, 16.0, 5.0) == WL_LANIMATE_OK);
    assert(wl_Lanimate_frame_clock_tick(&clock, 0.0, &tick) == WL_LANIMATE_OK);
    assert(wl_Lanimate_frame_clock_tick(&clock, 10.0, &tick) == WL_LANIMATE_NO_FRAME);
    assert(wl_Lanimate_frame_clock_tick(&clock, 20.0, &tick) == WL_LANIMATE_OK);
    assert(near_value(tick.delta_ms, 5.0));
    assert(wl_Lanimate_frame_clock_tick(&clock, 30.0, &tick) == WL_LANIMATE_NO_FRAME);
    assert(wl_Lanimate_frame_clock_tick(&clock, 40.0, &tick) == WL_LANIMATE_OK);
    assert(near_value(tick.delta_ms, 5.0));
}

static void test_animation_runtime(void)
{
    wl_Lanimate_keyframe frames[3];
    wl_Lanimate_track track;
    wl_Lanimate_track_cursor cursor;
    wl_Lanimate_animation animation;
    double value;

    frames[0].at_ms = 0.0; frames[0].value = 0.0; frames[0].easing_to_next = WL_LANIMATE_LINEAR;
    frames[1].at_ms = 100.0; frames[1].value = 10.0; frames[1].easing_to_next = WL_LANIMATE_LINEAR;
    frames[2].at_ms = 200.0; frames[2].value = 20.0; frames[2].easing_to_next = WL_LANIMATE_LINEAR;
    assert(wl_Lanimate_track_init(&track, frames, 3U) == WL_LANIMATE_OK);

    cursor.segment_index = 0U;
    assert(near_value(wl_Lanimate_track_sample_cached(&track, &cursor, 25.0), 2.5));
    assert(near_value(wl_Lanimate_track_sample_cached(&track, &cursor, 75.0), 7.5));
    assert(cursor.segment_index == 0U);
    assert(near_value(wl_Lanimate_track_sample_cached(&track, &cursor, 100.0), 10.0));
    assert(cursor.segment_index == 1U);
    assert(near_value(wl_Lanimate_track_sample_cached(&track, &cursor, 125.0), 12.5));
    assert(cursor.segment_index == 1U);
    assert(near_value(wl_Lanimate_track_sample_cached(&track, &cursor, 50.0), 5.0));
    assert(cursor.segment_index == 0U);

    assert(wl_Lanimate_animation_init(
        &animation, &track, 100.0, 20.0, 2U,
        WL_LANIMATE_DIRECTION_ALTERNATE, WL_LANIMATE_FILL_BOTH
    ) == WL_LANIMATE_OK);
    assert(wl_Lanimate_animation_sample(&animation, &value) == WL_LANIMATE_OK);
    assert(near_value(value, 0.0));
    assert(wl_Lanimate_animation_advance(&animation, 70.0, &value) == WL_LANIMATE_OK);
    assert(near_value(value, 10.0));
    assert(wl_Lanimate_animation_advance(&animation, 50.0, &value) == WL_LANIMATE_OK);
    assert(near_value(value, 20.0));
    assert(wl_Lanimate_animation_advance(&animation, 100.0, &value) == WL_LANIMATE_OK);
    assert(animation.state == WL_LANIMATE_FINISHED);
    assert(near_value(value, 0.0));

    assert(wl_Lanimate_animation_init(
        &animation, &track, 100.0, 30.0, 1U,
        WL_LANIMATE_DIRECTION_REVERSE, WL_LANIMATE_FILL_NONE
    ) == WL_LANIMATE_OK);
    assert(wl_Lanimate_animation_advance(&animation, -1.0, &value) == WL_LANIMATE_INVALID_ARGUMENT);
    assert(wl_Lanimate_animation_advance(&animation, 80.0, &value) == WL_LANIMATE_OK);
    assert(near_value(value, 10.0));
    assert(wl_Lanimate_animation_advance(&animation, 50.0, &value) == WL_LANIMATE_NO_VALUE);
    assert(animation.state == WL_LANIMATE_FINISHED);
    wl_Lanimate_animation_restart(&animation);
    assert(animation.state == WL_LANIMATE_PENDING);
    assert(wl_Lanimate_animation_sample(&animation, &value) == WL_LANIMATE_NO_VALUE);
    assert(wl_Lanimate_animation_advance(&animation, 30.0, &value) == WL_LANIMATE_OK);
    assert(near_value(value, 20.0));
    wl_Lanimate_animation_pause(&animation);
    assert(animation.state == WL_LANIMATE_PAUSED);
    assert(wl_Lanimate_animation_advance(&animation, 50.0, &value) == WL_LANIMATE_OK);
    assert(near_value(value, 20.0));
    wl_Lanimate_animation_resume(&animation);
    assert(animation.state == WL_LANIMATE_RUNNING);
    wl_Lanimate_animation_cancel(&animation);
    assert(animation.state == WL_LANIMATE_CANCELLED);
    wl_Lanimate_animation_restart(&animation);
    assert(animation.state == WL_LANIMATE_PENDING);
    assert(animation.elapsed_ms == 0.0);
    assert(animation.cursor.segment_index == 0U);

    assert(wl_Lanimate_animation_init(
        &animation, &track, 0.0, 0.0, 1U,
        WL_LANIMATE_DIRECTION_NORMAL, WL_LANIMATE_FILL_BOTH
    ) == WL_LANIMATE_INVALID_ARGUMENT);
    assert(wl_Lanimate_animation_init(
        &animation, &track, 10.0, 0.0, 1001U,
        WL_LANIMATE_DIRECTION_NORMAL, WL_LANIMATE_FILL_BOTH
    ) == WL_LANIMATE_INVALID_ARGUMENT);
}

static void test_vector_geometry(void)
{
    wl_Lanimate_vector3 a3, b3, c3;
    wl_Lanimate_matrix3x2 translation, scale, combined;
    wl_Lanimate_point2 point, transformed;
    wl_Lanimate_transform2d from_value, to_value, middle;
    wl_Lanimate_opacity opacity;

    a3.x = 1.0; a3.y = 2.0; a3.z = 3.0;
    b3.x = 3.0; b3.y = 4.0; b3.z = 5.0;
    c3 = wl_Lanimate_vector3_lerp(a3, b3, 0.5);
    assert(near_value(c3.x, 2.0) && near_value(c3.y, 3.0) && near_value(c3.z, 4.0));

    translation = wl_Lanimate_matrix3x2_identity();
    translation.dx = 10.0; translation.dy = 20.0;
    scale = wl_Lanimate_matrix3x2_identity();
    scale.m11 = 2.0; scale.m22 = 3.0;
    combined = wl_Lanimate_matrix3x2_compose(translation, scale);
    point.x = 3.0; point.y = 4.0;
    transformed = wl_Lanimate_matrix3x2_transform_point(combined, point);
    assert(near_value(transformed.x, 16.0) && near_value(transformed.y, 32.0));

    from_value.translation.x = 0.0; from_value.translation.y = 0.0;
    from_value.scale.x = 1.0; from_value.scale.y = 1.0;
    from_value.rotation_radians = 350.0 * 3.14159265358979323846 / 180.0;
    to_value = from_value;
    to_value.rotation_radians = 10.0 * 3.14159265358979323846 / 180.0;
    middle = wl_Lanimate_transform2d_lerp(from_value, to_value, 0.5);
    assert(near_value(middle.rotation_radians * 180.0 / 3.14159265358979323846, 360.0));
    opacity = wl_Lanimate_opacity_make(1.5);
    assert(near_value(opacity.value, 1.0));
    opacity = wl_Lanimate_opacity_make(-1.0);
    assert(near_value(opacity.value, 0.0));
}

static void test_vector_paint_and_style(void)
{
    wl_Lanimate_rgba straight;
    wl_Lanimate_rgba premul;
    wl_Lanimate_rgba unpremul;
    wl_Lanimate_vector_style style;
    wl_Lanimate_transform2d xform;
    wl_Lanimate_matrix3x2 m;
    wl_Lanimate_point2 pt;

    straight.r = 1.0; straight.g = 0.5; straight.b = 0.25; straight.a = 0.5;
    premul = wl_Lanimate_rgba_premultiply(straight);
    assert(near_value(premul.r, 0.5) && near_value(premul.g, 0.25) && near_value(premul.a, 0.5));
    unpremul = wl_Lanimate_rgba_unpremultiply(premul);
    assert(near_value(unpremul.r, 1.0) && near_value(unpremul.g, 0.5));

    style = wl_Lanimate_vector_style_default();
    assert(style.fill.kind == WL_LANIMATE_PAINT_NONE);
    assert(style.alpha_mode == WL_LANIMATE_ALPHA_STRAIGHT);
    assert(near_value(style.opacity.value, 1.0));

    xform.translation.x = 10.0; xform.translation.y = -4.0;
    xform.scale.x = 2.0; xform.scale.y = 3.0;
    xform.rotation_radians = 0.0;
    m = wl_Lanimate_transform2d_to_matrix(xform);
    pt.x = 3.0; pt.y = 4.0;
    pt = wl_Lanimate_matrix3x2_transform_point(m, pt);
    assert(near_value(pt.x, 16.0) && near_value(pt.y, 8.0));
}

static void test_svg_path_parser(void)
{
    const char *sample = "M10 20 l5 -5 h5 v10 C25 25 30 30 35 20 A5 5 0 0145 20 Z";
    wl_Lanimate_path_command cmds[32];
    unsigned int count = 0U;
    wl_Lanimate_result res;
    wl_Lanimate_path_command small_buf[2];

    res = wl_Lanimate_svg_parse_path(
        sample,
        (unsigned int)strlen(sample),
        cmds,
        32U,
        &count
    );
    assert(res == WL_LANIMATE_OK);
    assert(count == 7U);
    assert(cmds[0].kind == WL_LANIMATE_PATH_MOVE_TO && near_value(cmds[0].p1.x, 10.0));
    assert(cmds[1].kind == WL_LANIMATE_PATH_LINE_TO && near_value(cmds[1].p1.x, 15.0) && near_value(cmds[1].p1.y, 15.0));
    assert(cmds[2].kind == WL_LANIMATE_PATH_LINE_TO && near_value(cmds[2].p1.x, 20.0));
    assert(cmds[3].kind == WL_LANIMATE_PATH_LINE_TO && near_value(cmds[3].p1.y, 25.0));
    assert(cmds[4].kind == WL_LANIMATE_PATH_CUBIC_TO && near_value(cmds[4].p3.x, 35.0));
    assert(cmds[5].kind == WL_LANIMATE_PATH_ARC_TO && cmds[5].large_arc == 0U && cmds[5].sweep == 1U && near_value(cmds[5].p1.x, 45.0));
    assert(cmds[6].kind == WL_LANIMATE_PATH_CLOSE);

    assert(wl_Lanimate_svg_parse_path(
        sample,
        (unsigned int)strlen(sample),
        small_buf,
        2U,
        &count
    ) == WL_LANIMATE_INVALID_ARGUMENT);
}

static void test_triggers_and_stagger(void)
{
    wl_Lanimate_trigger_rule rule;
    wl_Lanimate_trigger_reaction reaction = WL_LANIMATE_REACTION_CANCEL;
    wl_Lanimate_tween tween;
    wl_Lanimate_stagger_schedule stagger;

    rule.source = WL_LANIMATE_TRIGGER_WINDOW_SHOWN;
    rule.custom_id = 0U;
    rule.reaction = WL_LANIMATE_REACTION_RESTART;

    assert(wl_Lanimate_trigger_rule_evaluate(rule, WL_LANIMATE_TRIGGER_PRESS, 0U, &reaction) == 0);
    assert(wl_Lanimate_trigger_rule_evaluate(rule, WL_LANIMATE_TRIGGER_WINDOW_SHOWN, 0U, &reaction) == 1);
    assert(reaction == WL_LANIMATE_REACTION_RESTART);

    wl_Lanimate_tween_init(&tween, 0.0, 100.0, 100.0, WL_LANIMATE_LINEAR);
    wl_Lanimate_trigger_apply_tween(reaction, &tween);
    assert(near_value(wl_Lanimate_tween_advance(&tween, 50.0), 50.0));
    wl_Lanimate_trigger_apply_tween(WL_LANIMATE_REACTION_PAUSE, &tween);
    assert(tween.state == WL_LANIMATE_PAUSED);
    wl_Lanimate_trigger_apply_tween(WL_LANIMATE_REACTION_PLAY, &tween);
    assert(tween.state == WL_LANIMATE_RUNNING);

    stagger.base_delay_ms = 20.0;
    stagger.step_delay_ms = 15.0;
    assert(near_value(wl_Lanimate_stagger_delay_ms(stagger, 3U), 65.0));
}

int main(void)
{
    test_tween_lifecycle();
    test_tween_delay();
    test_easing_and_values();
    test_keyframe_track();
    test_track_keyframe_limit();
    test_single_keyframe_track();
    test_animation_runtime();
    test_shared_frame_clock();
    test_vector_geometry();
    test_vector_paint_and_style();
    test_svg_path_parser();
    test_triggers_and_stagger();
    return 0;
}
