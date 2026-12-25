#include "wl_Lanimate.h"

#include <limits.h>
#include <stddef.h>

void wl_Lanimate_trigger_apply_tween(
    wl_Lanimate_trigger_reaction reaction,
    wl_Lanimate_tween *tween
)
{
    if (tween == NULL) return;

    switch (reaction) {
    case WL_LANIMATE_REACTION_PLAY:
        if (tween->state == WL_LANIMATE_PENDING ||
            tween->state == WL_LANIMATE_FINISHED ||
            tween->state == WL_LANIMATE_CANCELLED) {
            wl_Lanimate_tween_restart(tween);
        } else if (tween->state == WL_LANIMATE_PAUSED) {
            wl_Lanimate_tween_resume(tween);
        }
        break;
    case WL_LANIMATE_REACTION_PAUSE:
        wl_Lanimate_tween_pause(tween);
        break;
    case WL_LANIMATE_REACTION_RESUME:
        wl_Lanimate_tween_resume(tween);
        break;
    case WL_LANIMATE_REACTION_CANCEL:
        wl_Lanimate_tween_cancel(tween);
        break;
    case WL_LANIMATE_REACTION_RESTART:
        wl_Lanimate_tween_restart(tween);
        break;
    default:
        break;
    }
}

void wl_Lanimate_trigger_apply_animation(
    wl_Lanimate_trigger_reaction reaction,
    wl_Lanimate_animation *animation
)
{
    if (animation == NULL) return;

    switch (reaction) {
    case WL_LANIMATE_REACTION_PLAY:
        if (animation->state == WL_LANIMATE_PENDING ||
            animation->state == WL_LANIMATE_FINISHED ||
            animation->state == WL_LANIMATE_CANCELLED) {
            wl_Lanimate_animation_restart(animation);
        } else if (animation->state == WL_LANIMATE_PAUSED) {
            wl_Lanimate_animation_resume(animation);
        }
        break;
    case WL_LANIMATE_REACTION_PAUSE:
        wl_Lanimate_animation_pause(animation);
        break;
    case WL_LANIMATE_REACTION_RESUME:
        wl_Lanimate_animation_resume(animation);
        break;
    case WL_LANIMATE_REACTION_CANCEL:
        wl_Lanimate_animation_cancel(animation);
        break;
    case WL_LANIMATE_REACTION_RESTART:
        wl_Lanimate_animation_restart(animation);
        break;
    default:
        break;
    }
}

int wl_Lanimate_trigger_rule_evaluate(
    wl_Lanimate_trigger_rule rule,
    wl_Lanimate_trigger_source source,
    unsigned int custom_id,
    wl_Lanimate_trigger_reaction *reaction_out
)
{
    if (rule.source != source) return 0;
    if (source == WL_LANIMATE_TRIGGER_CUSTOM && rule.custom_id != custom_id) return 0;
    if (reaction_out != NULL) *reaction_out = rule.reaction;
    return 1;
}

double wl_Lanimate_stagger_delay_ms(
    wl_Lanimate_stagger_schedule schedule,
    unsigned int index
)
{
    double base;
    double step;

    base = (schedule.base_delay_ms < 0.0 || schedule.base_delay_ms != schedule.base_delay_ms)
        ? 0.0
        : schedule.base_delay_ms;
    step = (schedule.step_delay_ms < 0.0 || schedule.step_delay_ms != schedule.step_delay_ms)
        ? 0.0
        : schedule.step_delay_ms;
    return base + step * (double)index;
}
