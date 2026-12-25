#include "wl_Lwlde.h"

#include <float.h>
#include <string.h>

static int wl_Lwlde_finite(double value)
{
    return value == value && value <= DBL_MAX && value >= -DBL_MAX;
}

static int wl_Lwlde_valid_rect(const wl_Lwlde_rect *rect)
{
    return rect != 0 && wl_Lwlde_finite(rect->x) && wl_Lwlde_finite(rect->y) &&
        wl_Lwlde_finite(rect->width) && wl_Lwlde_finite(rect->height) &&
        rect->width > 0.0 && rect->height > 0.0;
}

static int wl_Lwlde_valid_monitor(const wl_Lwlde_monitor *monitor)
{
    unsigned int i;
    int terminated;
    if (monitor == 0 || monitor->primary > 1U ||
        !wl_Lwlde_valid_rect(&monitor->bounds) ||
        !wl_Lwlde_valid_rect(&monitor->work_area)) return 0;
    terminated = 0;
    for (i = 0U; i < WL_LWDE_MONITOR_ID_CAPACITY; ++i) {
        if (monitor->id[i] == '\0') {
            terminated = i > 0U;
            break;
        }
    }
    return terminated;
}

wl_Lwlde_result wl_Lwlde_topology_init(wl_Lwlde_topology *topology,
    wl_Lwlde_monitor *storage, unsigned int capacity)
{
    unsigned int i;
    if (topology == 0 || storage == 0 || capacity == 0U) return WL_LWDE_INVALID_ARGUMENT;
    topology->monitors = storage;
    topology->count = 0U;
    topology->capacity = capacity < WL_LWDE_MAX_MONITORS ? capacity : WL_LWDE_MAX_MONITORS;
    for (i = 0U; i < topology->capacity; ++i) {
        storage[i].id[0] = '\0';
        storage[i].primary = 0U;
    }
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_topology_replace(wl_Lwlde_topology *topology,
    const wl_Lwlde_monitor *monitors, unsigned int count)
{
    unsigned int i;
    unsigned int j;
    unsigned int primary_count;
    if (topology == 0 || topology->monitors == 0 || (count > 0U && monitors == 0))
        return WL_LWDE_INVALID_ARGUMENT;
    if (count > topology->capacity || count > WL_LWDE_MAX_MONITORS)
        return WL_LWDE_TOO_MANY_MONITORS;
    primary_count = 0U;
    for (i = 0U; i < count; ++i) {
        if (!wl_Lwlde_valid_monitor(&monitors[i])) return WL_LWDE_INVALID_MONITOR;
        if (monitors[i].primary) ++primary_count;
        for (j = 0U; j < i; ++j) {
            if (strcmp(monitors[i].id, monitors[j].id) == 0)
                return WL_LWDE_DUPLICATE_MONITOR;
        }
    }
    if (primary_count > 1U) return WL_LWDE_INVALID_MONITOR;
    if (count > 0U) memcpy(topology->monitors, monitors, count * sizeof(*monitors));
    for (i = count; i < topology->count; ++i) topology->monitors[i].id[0] = '\0';
    topology->count = count;
    return WL_LWDE_OK;
}

const wl_Lwlde_monitor *wl_Lwlde_topology_get(const wl_Lwlde_topology *topology,
    unsigned int index)
{
    if (topology == 0 || topology->monitors == 0 || index >= topology->count) return 0;
    return &topology->monitors[index];
}

wl_Lwlde_result wl_Lwlde_compute_placement(const wl_Lwlde_size *source,
    const wl_Lwlde_rect *viewport, wl_Lwlde_scale_mode mode, wl_Lwlde_placement *out)
{
    double source_ratio;
    double viewport_ratio;
    double crop_ratio;
    double width;
    double height;
    if (source == 0 || out == 0 || !wl_Lwlde_finite(source->width) ||
        !wl_Lwlde_finite(source->height) || source->width <= 0.0 || source->height <= 0.0 ||
        !wl_Lwlde_valid_rect(viewport) || (int)mode < (int)WL_LWDE_SCALE_FILL ||
        (int)mode > (int)WL_LWDE_SCALE_CENTER) return WL_LWDE_INVALID_GEOMETRY;

    out->destination = *viewport;
    out->source_crop.x = 0.0;
    out->source_crop.y = 0.0;
    out->source_crop.width = 1.0;
    out->source_crop.height = 1.0;
    source_ratio = source->width / source->height;
    viewport_ratio = viewport->width / viewport->height;
    if (!wl_Lwlde_finite(source_ratio) || !wl_Lwlde_finite(viewport_ratio) ||
        source_ratio <= 0.0 || viewport_ratio <= 0.0) return WL_LWDE_INVALID_GEOMETRY;

    if (mode == WL_LWDE_SCALE_FILL) {
        if (source_ratio > viewport_ratio) {
            crop_ratio = viewport_ratio / source_ratio;
            out->source_crop.width = crop_ratio;
            out->source_crop.x = (1.0 - crop_ratio) / 2.0;
        } else if (source_ratio < viewport_ratio) {
            crop_ratio = source_ratio / viewport_ratio;
            out->source_crop.height = crop_ratio;
            out->source_crop.y = (1.0 - crop_ratio) / 2.0;
        }
    } else if (mode == WL_LWDE_SCALE_FIT) {
        if (source_ratio > viewport_ratio) {
            width = viewport->width;
            height = width / source_ratio;
        } else {
            height = viewport->height;
            width = height * source_ratio;
        }
        out->destination.x = viewport->x + (viewport->width - width) / 2.0;
        out->destination.y = viewport->y + (viewport->height - height) / 2.0;
        out->destination.width = width;
        out->destination.height = height;
    } else if (mode == WL_LWDE_SCALE_CENTER) {
        out->destination.x = viewport->x + (viewport->width - source->width) / 2.0;
        out->destination.y = viewport->y + (viewport->height - source->height) / 2.0;
        out->destination.width = source->width;
        out->destination.height = source->height;
    }
    if (!wl_Lwlde_valid_rect(&out->destination) ||
        !wl_Lwlde_valid_rect(&out->source_crop)) return WL_LWDE_INVALID_GEOMETRY;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_scene_init(wl_Lwlde_scene *scene)
{
    wl_Lanimate_result result;
    if (scene == 0) return WL_LWDE_INVALID_ARGUMENT;
    scene->visibility = WL_LWDE_VISIBILITY_UNKNOWN;
    scene->game_mode = WL_LWDE_GAME_NORMAL;
    scene->power_state = WL_LWDE_POWER_NORMAL;
    scene->active_animations = 0U;
    scene->resource_pressure = WL_LWDE_RESOURCE_NORMAL;
    scene->clock_paused = 0U;
    scene->initialized = 0U;
    result = wl_Lanimate_frame_clock_init(&scene->frame_clock,
        WL_LANIMATE_FRAME_60_FPS_INTERVAL_MS, WL_LANIMATE_FRAME_DEFAULT_MAXIMUM_DELTA_MS);
    if (result != WL_LANIMATE_OK) return WL_LWDE_INTERNAL_ERROR;
    scene->initialized = 1U;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_scene_set_conditions(wl_Lwlde_scene *scene,
    wl_Lwlde_visibility visibility, wl_Lwlde_game_mode game_mode,
    wl_Lwlde_power_state power_state, unsigned int active_animations)
{
    if (scene == 0 || !scene->initialized ||
        (int)visibility < (int)WL_LWDE_VISIBILITY_VISIBLE ||
        (int)visibility > (int)WL_LWDE_VISIBILITY_UNKNOWN ||
        (int)game_mode < (int)WL_LWDE_GAME_NORMAL ||
        (int)game_mode > (int)WL_LWDE_GAME_SUSPEND ||
        (int)power_state < (int)WL_LWDE_POWER_NORMAL ||
        (int)power_state > (int)WL_LWDE_POWER_SUSPENDED) return WL_LWDE_INVALID_ARGUMENT;
    scene->visibility = visibility;
    scene->game_mode = game_mode;
    scene->power_state = power_state;
    scene->active_animations = active_animations;
    return WL_LWDE_OK;
}

static int wl_Lwlde_valid_game_mode(wl_Lwlde_game_mode mode)
{
    return (int)mode >= (int)WL_LWDE_GAME_NORMAL &&
        (int)mode <= (int)WL_LWDE_GAME_SUSPEND;
}

wl_Lwlde_result wl_Lwlde_game_mode_resolve(
    const wl_Lwlde_game_mode_signals *signals,
    const wl_Lwlde_game_mode_policy *policy,
    const wl_Lwlde_game_mode_profile *profiles,
    unsigned int profile_count,
    wl_Lwlde_game_mode *mode_out)
{
    unsigned int i;
    unsigned int j;
    if (signals == 0 || policy == 0 || mode_out == 0 ||
        (profile_count > 0U && profiles == 0)) return WL_LWDE_INVALID_ARGUMENT;
    if (profile_count > WL_LWDE_MAX_GAME_MODE_PROFILES)
        return WL_LWDE_TOO_MANY_GAME_MODE_PROFILES;
    if (policy->fullscreen_enabled > 1U || policy->system_game_mode_enabled > 1U ||
        !wl_Lwlde_valid_game_mode(policy->fullscreen_mode) ||
        !wl_Lwlde_valid_game_mode(policy->system_game_mode))
        return WL_LWDE_INVALID_GAME_MODE_POLICY;
    if (signals->is_foreground > 1U || signals->is_fullscreen > 1U ||
        signals->system_game_mode_active > 1U)
        return WL_LWDE_INVALID_GAME_MODE_SIGNALS;

    for (i = 0U; i < profile_count; ++i) {
        if (!wl_Lwlde_valid_game_mode(profiles[i].mode))
            return WL_LWDE_INVALID_GAME_MODE_PROFILE;
        for (j = 0U; j < i; ++j) {
            if (memcmp(profiles[i].executable_sha256,
                profiles[j].executable_sha256,
                WL_LWDE_EXECUTABLE_SHA256_SIZE) == 0)
                return WL_LWDE_DUPLICATE_GAME_MODE_PROFILE;
        }
    }

    *mode_out = WL_LWDE_GAME_NORMAL;
    if (signals->is_foreground == 0U) return WL_LWDE_OK;

    for (i = 0U; i < profile_count; ++i) {
        if (memcmp(signals->executable_sha256, profiles[i].executable_sha256,
            WL_LWDE_EXECUTABLE_SHA256_SIZE) == 0) {
            *mode_out = profiles[i].mode;
            return WL_LWDE_OK;
        }
    }

    if (signals->system_game_mode_active != 0U &&
        policy->system_game_mode_enabled != 0U) {
        *mode_out = policy->system_game_mode;
        return WL_LWDE_OK;
    }
    if (signals->is_fullscreen != 0U && policy->fullscreen_enabled != 0U) {
        *mode_out = policy->fullscreen_mode;
        return WL_LWDE_OK;
    }
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_scene_set_game_mode(wl_Lwlde_scene *scene,
    wl_Lwlde_game_mode game_mode)
{
    if (scene == 0 || !scene->initialized || !wl_Lwlde_valid_game_mode(game_mode))
        return WL_LWDE_INVALID_ARGUMENT;
    scene->game_mode = game_mode;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_scene_set_resource_pressure(wl_Lwlde_scene *scene,
    wl_Lwlde_resource_pressure pressure)
{
    if (scene == 0 || !scene->initialized ||
        (int)pressure < (int)WL_LWDE_RESOURCE_NORMAL ||
        (int)pressure > (int)WL_LWDE_RESOURCE_SUSPEND) return WL_LWDE_INVALID_ARGUMENT;
    scene->resource_pressure = pressure;
    return WL_LWDE_OK;
}

wl_Lwlde_frame_action wl_Lwlde_scene_frame_action(const wl_Lwlde_scene *scene)
{
    if (scene == 0 || !scene->initialized) return WL_LWDE_FRAME_SUSPENDED;
    if (scene->resource_pressure == WL_LWDE_RESOURCE_SUSPEND ||
        scene->game_mode == WL_LWDE_GAME_SUSPEND ||
        scene->power_state == WL_LWDE_POWER_SUSPENDED) return WL_LWDE_FRAME_SUSPENDED;
    if (scene->visibility == WL_LWDE_VISIBILITY_OCCLUDED) return WL_LWDE_FRAME_HOLD_LAST;
    if (scene->active_animations == 0U) return WL_LWDE_FRAME_STATIC_ONLY;
    return WL_LWDE_FRAME_ANIMATE;
}

unsigned int wl_Lwlde_scene_recommended_fps(const wl_Lwlde_scene *scene)
{
    wl_Lwlde_frame_action action;
    if (scene == 0 || !scene->initialized) return 0U;
    action = wl_Lwlde_scene_frame_action(scene);
    if (action != WL_LWDE_FRAME_ANIMATE) return 0U;
    if (scene->resource_pressure == WL_LWDE_RESOURCE_OPTIMIZE ||
        scene->game_mode == WL_LWDE_GAME_OPTIMIZE ||
        scene->power_state == WL_LWDE_POWER_SAVER) return 30U;
    return 60U;
}

wl_Lwlde_result wl_Lwlde_scene_tick(wl_Lwlde_scene *scene,
    double now_ms, wl_Lanimate_frame_tick *tick)
{
    double target_interval;
    double interval_difference;
    unsigned int fps;
    wl_Lanimate_result result;
    if (scene == 0 || tick == 0 || !scene->initialized || !wl_Lwlde_finite(now_ms))
        return WL_LWDE_INVALID_ARGUMENT;
    fps = wl_Lwlde_scene_recommended_fps(scene);
    if (fps == 0U) {
        if (!scene->clock_paused) wl_Lanimate_frame_clock_pause(&scene->frame_clock);
        scene->clock_paused = 1U;
        return WL_LWDE_NO_FRAME;
    }
    target_interval = fps == 30U ? 33.333330 : WL_LANIMATE_FRAME_60_FPS_INTERVAL_MS;
    interval_difference = scene->frame_clock.target_interval_ms - target_interval;
    if (interval_difference < 0.0) interval_difference = -interval_difference;
    if (interval_difference > 0.001) {
        result = wl_Lanimate_frame_clock_init(&scene->frame_clock, target_interval,
            WL_LANIMATE_FRAME_DEFAULT_MAXIMUM_DELTA_MS);
        if (result != WL_LANIMATE_OK) return WL_LWDE_INTERNAL_ERROR;
        scene->clock_paused = 1U;
    }
    if (scene->clock_paused) {
        result = wl_Lanimate_frame_clock_resume(&scene->frame_clock, now_ms);
        if (result != WL_LANIMATE_OK) return WL_LWDE_INTERNAL_ERROR;
        scene->clock_paused = 0U;
        return WL_LWDE_NO_FRAME;
    }
    result = wl_Lanimate_frame_clock_tick(&scene->frame_clock, now_ms, tick);
    if (result == WL_LANIMATE_NO_FRAME) return WL_LWDE_NO_FRAME;
    return result == WL_LANIMATE_OK ? WL_LWDE_OK : WL_LWDE_INTERNAL_ERROR;
}

int wl_Lwlde_content_supported(const wl_Lwlde_presentation_capabilities *caps,
    wl_Lwlde_content_kind kind)
{
    if (caps == 0) return 0;
    if (kind == WL_LWDE_CONTENT_STATIC_IMAGE) return caps->static_wallpaper != 0U;
    if (kind == WL_LWDE_CONTENT_ANIMATED) return caps->animated_wallpaper != 0U;
    if (kind == WL_LWDE_CONTENT_INTERACTIVE) return caps->interactive_content != 0U;
    return 0;
}

int wl_Lwlde_groups_available(const wl_Lwlde_presentation_capabilities *caps)
{
    return caps != 0 && caps->virtual_groups != 0U &&
        caps->crash_safe_group_restore != 0U;
}

static const wl_Lwlde_store_provider wl_Lwlde_store_providers[WL_LWDE_STORE_PROVIDER_COUNT] = {
    {
        WL_LWDE_STORE_WALLPAPER_ENGINE,
        "Wallpaper Engine",
        "Browse Steam Workshop and use wallpapers already downloaded by Steam.",
        "https://steamcommunity.com/workshop/browse/?appid=431960",
        WL_LWDE_STORE_ACCESS_INSTALLED_APPLICATION,
        WL_LWDE_STORE_PRICE_MIXED,
        "Steam manages subscriptions and purchases. Follow each creator's license; do not unpack or redistribute protected packages."
    },
    {
        WL_LWDE_STORE_OPENVERSE,
        "Openverse",
        "Search openly licensed images from multiple sources.",
        "https://openverse.org/search/image?q=wallpaper",
        WL_LWDE_STORE_ACCESS_BROWSER,
        WL_LWDE_STORE_PRICE_FREE,
        "Check the individual result's license, creator, source and attribution requirements before importing or sharing."
    },
    {
        WL_LWDE_STORE_WIKIMEDIA_COMMONS,
        "Wikimedia Commons",
        "Browse freely licensed and public-domain media.",
        "https://commons.wikimedia.org/wiki/Special:MediaSearch?type=image&search=wallpaper",
        WL_LWDE_STORE_ACCESS_BROWSER,
        WL_LWDE_STORE_PRICE_FREE,
        "Licenses vary by file. Preserve attribution and follow the exact file page's license terms."
    },
    {
        WL_LWDE_STORE_NASA_IMAGES,
        "NASA Image and Video Library",
        "Explore NASA imagery and public science media.",
        "https://images.nasa.gov/search?q=wallpaper",
        WL_LWDE_STORE_ACCESS_BROWSER,
        WL_LWDE_STORE_PRICE_FREE,
        "NASA media is generally reusable, but check each item's credit and third-party rights notices; NASA endorsement is not implied."
    }
};

const wl_Lwlde_store_provider *wl_Lwlde_store_provider_get(unsigned int index)
{
    if (index >= WL_LWDE_STORE_PROVIDER_COUNT) return 0;
    return &wl_Lwlde_store_providers[index];
}

wl_Lwlde_result wl_Lwlde_resource_context_init(wl_Lwlde_resource_context *context,
    wl_Lcpuv_governor *cpu, wl_Lgpuv_governor *gpu)
{
    if (context == 0 || cpu == 0 || gpu == 0) return WL_LWDE_INVALID_ARGUMENT;
    context->cpu = cpu;
    context->gpu = gpu;
    return WL_LWDE_OK;
}

static unsigned int wl_Lwlde_resource_advance(unsigned int current, unsigned int required)
{
    return current < required ? current + 1U : required;
}

static unsigned int wl_Lwlde_resource_peak(const wl_Lwlde_resource_sample *sample)
{
    unsigned int peak;
    peak = sample->cpu_percent;
    if (sample->gpu_percent > peak) peak = sample->gpu_percent;
    if (sample->ram_percent > peak) peak = sample->ram_percent;
    if (sample->vram_percent > peak) peak = sample->vram_percent;
    return peak;
}

wl_Lwlde_result wl_Lwlde_resource_controller_init(
    wl_Lwlde_resource_controller *controller,
    const wl_Lwlde_resource_policy *policy)
{
    if (controller == 0 || policy == 0) return WL_LWDE_INVALID_ARGUMENT;
    if (policy->recovery_below_percent >= policy->optimize_at_percent ||
        policy->optimize_at_percent >= policy->suspend_at_percent ||
        policy->suspend_at_percent > 100U ||
        policy->enter_windows == 0U || policy->recovery_windows == 0U)
        return WL_LWDE_INVALID_RESOURCE_POLICY;

    controller->policy = *policy;
    controller->pressure = WL_LWDE_RESOURCE_NORMAL;
    controller->optimize_streak = 0U;
    controller->suspend_streak = 0U;
    controller->recovery_streak = 0U;
    controller->initialized = 1U;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_resource_controller_update(
    wl_Lwlde_resource_controller *controller,
    const wl_Lwlde_resource_sample *sample,
    wl_Lwlde_resource_pressure *pressure_out)
{
    unsigned int peak;
    if (controller == 0 || sample == 0 || pressure_out == 0 ||
        controller->initialized == 0U) return WL_LWDE_INVALID_ARGUMENT;
    if (sample->cpu_percent > 100U || sample->gpu_percent > 100U ||
        sample->ram_percent > 100U || sample->vram_percent > 100U)
        return WL_LWDE_INVALID_RESOURCE_SAMPLE;

    peak = wl_Lwlde_resource_peak(sample);
    if (controller->pressure == WL_LWDE_RESOURCE_SUSPEND) {
        if (peak < controller->policy.recovery_below_percent) {
            controller->recovery_streak = wl_Lwlde_resource_advance(
                controller->recovery_streak, controller->policy.recovery_windows);
            if (controller->recovery_streak >= controller->policy.recovery_windows) {
                controller->pressure = WL_LWDE_RESOURCE_NORMAL;
                controller->optimize_streak = 0U;
                controller->suspend_streak = 0U;
                controller->recovery_streak = 0U;
            }
        } else {
            controller->recovery_streak = 0U;
        }
        *pressure_out = controller->pressure;
        return WL_LWDE_OK;
    }

    if (controller->pressure == WL_LWDE_RESOURCE_OPTIMIZE) {
        if (peak < controller->policy.recovery_below_percent) {
            controller->recovery_streak = wl_Lwlde_resource_advance(
                controller->recovery_streak, controller->policy.recovery_windows);
            if (controller->recovery_streak >= controller->policy.recovery_windows) {
                controller->pressure = WL_LWDE_RESOURCE_NORMAL;
                controller->optimize_streak = 0U;
                controller->suspend_streak = 0U;
                controller->recovery_streak = 0U;
                *pressure_out = controller->pressure;
                return WL_LWDE_OK;
            }
        } else {
            controller->recovery_streak = 0U;
        }
    } else {
        controller->recovery_streak = 0U;
    }

    if (peak >= controller->policy.suspend_at_percent) {
        controller->suspend_streak = wl_Lwlde_resource_advance(
            controller->suspend_streak, controller->policy.enter_windows);
        controller->optimize_streak = 0U;
        if (controller->suspend_streak >= controller->policy.enter_windows) {
            controller->pressure = WL_LWDE_RESOURCE_SUSPEND;
            controller->optimize_streak = 0U;
            controller->suspend_streak = 0U;
            controller->recovery_streak = 0U;
        }
    } else if (peak >= controller->policy.optimize_at_percent) {
        controller->optimize_streak = wl_Lwlde_resource_advance(
            controller->optimize_streak, controller->policy.enter_windows);
        controller->suspend_streak = 0U;
        if (controller->optimize_streak >= controller->policy.enter_windows) {
            controller->pressure = WL_LWDE_RESOURCE_OPTIMIZE;
            controller->optimize_streak = 0U;
        }
    } else {
        controller->optimize_streak = 0U;
        controller->suspend_streak = 0U;
    }

    *pressure_out = controller->pressure;
    return WL_LWDE_OK;
}


static int wl_Lwlde_text_valid(const char *value, unsigned int capacity)
{
    unsigned int index;
    if (value == 0 || capacity == 0U) return 0;
    for (index = 0U; index < capacity; ++index) {
        if (value[index] == '\0') return index > 0U;
    }
    return 0;
}

static int wl_Lwlde_desktop_item_exists(
    const char *id,
    const wl_Lwlde_desktop_item_ref *items,
    unsigned int item_count
)
{
    unsigned int index;
    for (index = 0U; index < item_count; ++index) {
        if (strcmp(id, items[index].id) == 0) return 1;
    }
    return 0;
}

wl_Lwlde_result wl_Lwlde_desktop_groups_init(
    wl_Lwlde_desktop_groups *groups,
    wl_Lwlde_desktop_group *storage,
    unsigned int capacity
)
{
    if (groups == 0 || capacity > WL_LWDE_MAX_DESKTOP_GROUPS ||
        (capacity > 0U && storage == 0)) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    groups->groups = storage;
    groups->count = 0U;
    groups->capacity = capacity;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_desktop_groups_replace(
    wl_Lwlde_desktop_groups *groups,
    const wl_Lwlde_desktop_group *replacement,
    unsigned int replacement_count,
    const wl_Lwlde_desktop_item_ref *available_items,
    unsigned int available_item_count
)
{
    unsigned int group_index;
    unsigned int previous_group;
    unsigned int member_index;
    unsigned int previous_member;
    const wl_Lwlde_desktop_group *group;
    const char *member_id;
    if (groups == 0 || (replacement_count > 0U && replacement == 0) ||
        (available_item_count > 0U && available_items == 0)) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (replacement_count > WL_LWDE_MAX_DESKTOP_GROUPS) {
        return WL_LWDE_TOO_MANY_DESKTOP_GROUPS;
    }
    if (replacement_count > groups->capacity ||
        (replacement_count > 0U && groups->groups == 0)) {
        return WL_LWDE_TOO_MANY_DESKTOP_GROUPS;
    }

    for (group_index = 0U; group_index < available_item_count; ++group_index) {
        if (!wl_Lwlde_text_valid(available_items[group_index].id,
                WL_LWDE_DESKTOP_ID_CAPACITY) ||
            !wl_Lwlde_text_valid(available_items[group_index].label,
                WL_LWDE_DESKTOP_LABEL_CAPACITY) ||
            available_items[group_index].kind < WL_LWDE_DESKTOP_FILE ||
            available_items[group_index].kind > WL_LWDE_DESKTOP_APPLICATION) {
            return WL_LWDE_INVALID_DESKTOP_GROUP;
        }
        for (previous_group = 0U; previous_group < group_index; ++previous_group) {
            if (strcmp(available_items[group_index].id,
                    available_items[previous_group].id) == 0) {
                return WL_LWDE_INVALID_DESKTOP_GROUP;
            }
        }
    }

    for (group_index = 0U; group_index < replacement_count; ++group_index) {
        group = &replacement[group_index];
        if (!wl_Lwlde_text_valid(group->id, WL_LWDE_DESKTOP_ID_CAPACITY) ||
            !wl_Lwlde_text_valid(group->label, WL_LWDE_DESKTOP_LABEL_CAPACITY) ||
            group->member_count == 0U ||
            group->member_count > WL_LWDE_MAX_DESKTOP_GROUP_MEMBERS ||
            group->member_ids == 0) {
            return WL_LWDE_INVALID_DESKTOP_GROUP;
        }
        for (previous_group = 0U; previous_group < group_index; ++previous_group) {
            if (strcmp(group->id, replacement[previous_group].id) == 0) {
                return WL_LWDE_INVALID_DESKTOP_GROUP;
            }
        }
        for (member_index = 0U; member_index < group->member_count; ++member_index) {
            member_id = group->member_ids[member_index];
            if (!wl_Lwlde_text_valid(member_id, WL_LWDE_DESKTOP_ID_CAPACITY) ||
                !wl_Lwlde_desktop_item_exists(member_id, available_items,
                    available_item_count)) {
                return WL_LWDE_INVALID_DESKTOP_GROUP;
            }
            for (previous_member = 0U; previous_member < member_index; ++previous_member) {
                if (strcmp(member_id, group->member_ids[previous_member]) == 0) {
                    return WL_LWDE_INVALID_DESKTOP_GROUP;
                }
            }
        }
    }

    if (replacement_count > 0U) {
        memcpy(groups->groups, replacement,
            replacement_count * sizeof(wl_Lwlde_desktop_group));
    }
    groups->count = replacement_count;
    return WL_LWDE_OK;
}


const wl_Lwlde_desktop_group *wl_Lwlde_desktop_groups_find(
    const wl_Lwlde_desktop_groups *groups,
    const char *group_id
)
{
    unsigned int index;
    if (groups == 0 || groups->groups == 0 ||
        groups->count > groups->capacity ||
        groups->count > WL_LWDE_MAX_DESKTOP_GROUPS ||
        !wl_Lwlde_text_valid(group_id, WL_LWDE_DESKTOP_ID_CAPACITY)) {
        return 0;
    }
    for (index = 0U; index < groups->count; ++index) {
        if (strcmp(groups->groups[index].id, group_id) == 0) {
            return &groups->groups[index];
        }
    }
    return 0;
}

int wl_Lwlde_desktop_group_contains(
    const wl_Lwlde_desktop_group *group,
    const char *item_id
)
{
    unsigned int index;
    if (group == 0 || group->member_ids == 0 ||
        group->member_count > WL_LWDE_MAX_DESKTOP_GROUP_MEMBERS ||
        !wl_Lwlde_text_valid(item_id, WL_LWDE_DESKTOP_ID_CAPACITY)) {
        return 0;
    }
    for (index = 0U; index < group->member_count; ++index) {
        if (!wl_Lwlde_text_valid(group->member_ids[index],
                WL_LWDE_DESKTOP_ID_CAPACITY)) {
            return 0;
        }
        if (strcmp(group->member_ids[index], item_id) == 0) {
            return 1;
        }
    }
    return 0;
}


static int wl_Lwlde_desktop_item_is_grouped(
    const wl_Lwlde_desktop_groups *groups,
    const char *item_id
)
{
    unsigned int index;
    if (groups == 0 || groups->groups == 0) return 0;
    for (index = 0U; index < groups->count; ++index) {
        if (wl_Lwlde_desktop_group_contains(&groups->groups[index], item_id)) {
            return 1;
        }
    }
    return 0;
}

static int wl_Lwlde_desktop_layout_target_present(
    const wl_Lwlde_desktop_layout_entry *entries,
    unsigned int count,
    wl_Lwlde_desktop_layout_target_kind target_kind,
    const char *target_id
)
{
    unsigned int index;
    if (entries == 0 || target_id == 0) return 0;
    for (index = 0U; index < count; ++index) {
        if (entries[index].target_kind == target_kind &&
            strcmp(entries[index].target_id, target_id) == 0) {
            return 1;
        }
    }
    return 0;
}

static int wl_Lwlde_desktop_layout_monitor_exists(
    const wl_Lwlde_topology *topology,
    const char *monitor_id
)
{
    unsigned int index;
    const wl_Lwlde_monitor *monitor;
    if (topology == 0 || topology->monitors == 0 || monitor_id == 0) return 0;
    for (index = 0U; index < topology->count; ++index) {
        monitor = wl_Lwlde_topology_get(topology, index);
        if (monitor != 0 && strcmp(monitor->id, monitor_id) == 0) return 1;
    }
    return 0;
}

wl_Lwlde_result wl_Lwlde_desktop_layout_init(
    wl_Lwlde_desktop_layout *layout,
    wl_Lwlde_desktop_layout_entry *storage,
    unsigned int capacity
)
{
    if (layout == 0 || capacity > WL_LWDE_MAX_DESKTOP_LAYOUT_ENTRIES ||
        (capacity > 0U && storage == 0)) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    layout->entries = storage;
    layout->count = 0U;
    layout->capacity = capacity;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_desktop_layout_replace(
    wl_Lwlde_desktop_layout *layout,
    const wl_Lwlde_desktop_layout_entry *replacement,
    unsigned int replacement_count,
    const wl_Lwlde_desktop_item_ref *available_items,
    unsigned int available_item_count,
    const wl_Lwlde_desktop_groups *groups,
    const wl_Lwlde_topology *topology
)
{
    unsigned int index;
    unsigned int previous;
    unsigned int expected_count;
    unsigned int group_index;
    unsigned int member_index;
    unsigned int previous_member;
    const wl_Lwlde_desktop_group *group;
    const wl_Lwlde_monitor *monitor;
    const wl_Lwlde_desktop_layout_entry *entry;

    if (layout == 0 || groups == 0 || topology == 0 ||
        (replacement_count > 0U && replacement == 0) ||
        (available_item_count > 0U && available_items == 0)) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (available_item_count > WL_LWDE_MAX_DESKTOP_INVENTORY_ITEMS ||
        layout->count > layout->capacity ||
        layout->capacity > WL_LWDE_MAX_DESKTOP_LAYOUT_ENTRIES ||
        (layout->capacity > 0U && layout->entries == 0) ||
        groups->count > WL_LWDE_MAX_DESKTOP_GROUPS ||
        groups->count > groups->capacity ||
        (groups->count > 0U && groups->groups == 0) ||
        topology->count > WL_LWDE_MAX_MONITORS ||
        topology->count > topology->capacity ||
        (topology->count > 0U && topology->monitors == 0)) {
        return WL_LWDE_INVALID_DESKTOP_LAYOUT;
    }
    if (replacement_count > WL_LWDE_MAX_DESKTOP_LAYOUT_ENTRIES ||
        replacement_count > layout->capacity) {
        return WL_LWDE_TOO_MANY_DESKTOP_LAYOUT_ENTRIES;
    }

    for (index = 0U; index < available_item_count; ++index) {
        if (!wl_Lwlde_text_valid(available_items[index].id,
                WL_LWDE_DESKTOP_ID_CAPACITY) ||
            !wl_Lwlde_text_valid(available_items[index].label,
                WL_LWDE_DESKTOP_LABEL_CAPACITY) ||
            available_items[index].kind < WL_LWDE_DESKTOP_FILE ||
            available_items[index].kind > WL_LWDE_DESKTOP_APPLICATION) {
            return WL_LWDE_INVALID_DESKTOP_LAYOUT;
        }
        for (previous = 0U; previous < index; ++previous) {
            if (strcmp(available_items[index].id,
                    available_items[previous].id) == 0) {
                return WL_LWDE_INVALID_DESKTOP_LAYOUT;
            }
        }
    }

    for (index = 0U; index < groups->count; ++index) {
        group = &groups->groups[index];
        if (!wl_Lwlde_text_valid(group->id, WL_LWDE_DESKTOP_ID_CAPACITY) ||
            !wl_Lwlde_text_valid(group->label, WL_LWDE_DESKTOP_LABEL_CAPACITY) ||
            group->member_count == 0U ||
            group->member_count > WL_LWDE_MAX_DESKTOP_GROUP_MEMBERS ||
            group->member_ids == 0) {
            return WL_LWDE_INVALID_DESKTOP_LAYOUT;
        }
        for (previous = 0U; previous < index; ++previous) {
            if (strcmp(group->id, groups->groups[previous].id) == 0) {
                return WL_LWDE_INVALID_DESKTOP_LAYOUT;
            }
        }
        for (member_index = 0U; member_index < group->member_count; ++member_index) {
            if (!wl_Lwlde_text_valid(group->member_ids[member_index],
                    WL_LWDE_DESKTOP_ID_CAPACITY) ||
                !wl_Lwlde_desktop_item_exists(group->member_ids[member_index],
                    available_items, available_item_count)) {
                return WL_LWDE_INVALID_DESKTOP_LAYOUT;
            }
            for (previous_member = 0U; previous_member < member_index; ++previous_member) {
                if (strcmp(group->member_ids[member_index],
                        group->member_ids[previous_member]) == 0) {
                    return WL_LWDE_INVALID_DESKTOP_LAYOUT;
                }
            }
        }
    }

    for (index = 0U; index < topology->count; ++index) {
        monitor = wl_Lwlde_topology_get(topology, index);
        if (monitor == 0 || !wl_Lwlde_valid_monitor(monitor)) {
            return WL_LWDE_INVALID_DESKTOP_LAYOUT;
        }
        for (previous = 0U; previous < index; ++previous) {
            if (strcmp(monitor->id, topology->monitors[previous].id) == 0) {
                return WL_LWDE_INVALID_DESKTOP_LAYOUT;
            }
        }
    }

    expected_count = groups->count;
    for (index = 0U; index < available_item_count; ++index) {
        if (!wl_Lwlde_desktop_item_is_grouped(groups, available_items[index].id)) {
            ++expected_count;
        }
    }
    if (expected_count > WL_LWDE_MAX_DESKTOP_LAYOUT_ENTRIES) {
        return WL_LWDE_TOO_MANY_DESKTOP_LAYOUT_ENTRIES;
    }
    if (replacement_count != expected_count) {
        return WL_LWDE_INVALID_DESKTOP_LAYOUT;
    }

    for (index = 0U; index < replacement_count; ++index) {
        entry = &replacement[index];
        if (!wl_Lwlde_text_valid(entry->target_id, WL_LWDE_DESKTOP_ID_CAPACITY) ||
            !wl_Lwlde_text_valid(entry->monitor_id, WL_LWDE_MONITOR_ID_CAPACITY) ||
            entry->x_basis_points > WL_LWDE_DESKTOP_LAYOUT_COORDINATE_MAX ||
            entry->y_basis_points > WL_LWDE_DESKTOP_LAYOUT_COORDINATE_MAX ||
            !wl_Lwlde_desktop_layout_monitor_exists(topology, entry->monitor_id)) {
            return WL_LWDE_INVALID_DESKTOP_LAYOUT;
        }

        if (entry->target_kind == WL_LWDE_DESKTOP_LAYOUT_ITEM) {
            if (!wl_Lwlde_desktop_item_exists(entry->target_id,
                    available_items, available_item_count) ||
                wl_Lwlde_desktop_item_is_grouped(groups, entry->target_id)) {
                return WL_LWDE_INVALID_DESKTOP_LAYOUT;
            }
        } else if (entry->target_kind == WL_LWDE_DESKTOP_LAYOUT_GROUP) {
            if (wl_Lwlde_desktop_groups_find(groups, entry->target_id) == 0) {
                return WL_LWDE_INVALID_DESKTOP_LAYOUT;
            }
        } else {
            return WL_LWDE_INVALID_DESKTOP_LAYOUT;
        }

        for (previous = 0U; previous < index; ++previous) {
            if (replacement[previous].target_kind == entry->target_kind &&
                strcmp(replacement[previous].target_id, entry->target_id) == 0) {
                return WL_LWDE_INVALID_DESKTOP_LAYOUT;
            }
        }
    }

    for (index = 0U; index < available_item_count; ++index) {
        if (!wl_Lwlde_desktop_item_is_grouped(groups, available_items[index].id) &&
            !wl_Lwlde_desktop_layout_target_present(replacement, replacement_count,
                WL_LWDE_DESKTOP_LAYOUT_ITEM, available_items[index].id)) {
            return WL_LWDE_INVALID_DESKTOP_LAYOUT;
        }
    }
    for (group_index = 0U; group_index < groups->count; ++group_index) {
        if (!wl_Lwlde_desktop_layout_target_present(replacement, replacement_count,
                WL_LWDE_DESKTOP_LAYOUT_GROUP, groups->groups[group_index].id)) {
            return WL_LWDE_INVALID_DESKTOP_LAYOUT;
        }
    }

    if (replacement_count > 0U) {
        memmove(layout->entries, replacement,
            replacement_count * sizeof(wl_Lwlde_desktop_layout_entry));
    }
    layout->count = replacement_count;
    return WL_LWDE_OK;
}

const wl_Lwlde_desktop_layout_entry *wl_Lwlde_desktop_layout_find(
    const wl_Lwlde_desktop_layout *layout,
    wl_Lwlde_desktop_layout_target_kind target_kind,
    const char *target_id
)
{
    unsigned int index;
    if (layout == 0 || layout->count > layout->capacity ||
        layout->count > WL_LWDE_MAX_DESKTOP_LAYOUT_ENTRIES ||
        (layout->count > 0U && layout->entries == 0) ||
        !wl_Lwlde_text_valid(target_id, WL_LWDE_DESKTOP_ID_CAPACITY) ||
        (target_kind != WL_LWDE_DESKTOP_LAYOUT_ITEM &&
            target_kind != WL_LWDE_DESKTOP_LAYOUT_GROUP)) {
        return 0;
    }
    for (index = 0U; index < layout->count; ++index) {
        if (layout->entries[index].target_kind == target_kind &&
            strcmp(layout->entries[index].target_id, target_id) == 0) {
            return &layout->entries[index];
        }
    }
    return 0;
}

wl_Lwlde_result wl_Lwlde_adaptive_app_icon_validate(
    const wl_Lwlde_adaptive_app_icon *icon
)
{
    if (icon == 0 ||
        !wl_Lwlde_text_valid(icon->application_id, WL_LWDE_DESKTOP_ID_CAPACITY) ||
        !wl_Lwlde_text_valid(icon->label, WL_LWDE_DESKTOP_LABEL_CAPACITY) ||
        !wl_Lwlde_text_valid(icon->foreground_asset, WL_LWDE_ICON_ASSET_CAPACITY) ||
        !wl_Lwlde_text_valid(icon->background_asset, WL_LWDE_ICON_ASSET_CAPACITY) ||
        (icon->monochrome_asset != 0 &&
            !wl_Lwlde_text_valid(icon->monochrome_asset, WL_LWDE_ICON_ASSET_CAPACITY)) ||
        icon->mask < WL_LWDE_APP_ICON_CIRCLE ||
        icon->mask > WL_LWDE_APP_ICON_SQUIRCLE ||
        icon->safe_zone_percent < 48U || icon->safe_zone_percent > 72U) {
        return WL_LWDE_INVALID_APP_ICON;
    }
    return WL_LWDE_OK;
}



static int wl_Lwlde_icon_image_valid(const wl_Lwlde_rgba_image_view *image)
{
    unsigned int expected_length;
    if (image == 0 || image->pixels == 0 ||
        image->width == 0U || image->height == 0U ||
        image->width > WL_LWDE_MAX_ADAPTIVE_ICON_SOURCE_DIMENSION ||
        image->height > WL_LWDE_MAX_ADAPTIVE_ICON_SOURCE_DIMENSION) {
        return 0;
    }
    expected_length = image->width * image->height * 4U;
    return image->pixel_length == expected_length;
}

static double wl_Lwlde_icon_clamp(double value, double minimum, double maximum)
{
    if (value < minimum) return minimum;
    if (value > maximum) return maximum;
    return value;
}

static unsigned char wl_Lwlde_icon_to_u8(double value)
{
    value = wl_Lwlde_icon_clamp(value, 0.0, 255.0);
    return (unsigned char)(value + 0.5);
}

static void wl_Lwlde_icon_sample(
    const wl_Lwlde_rgba_image_view *image,
    double x,
    double y,
    unsigned char output[4]
)
{
    unsigned int x0;
    unsigned int x1;
    unsigned int y0;
    unsigned int y1;
    unsigned int offsets[4];
    unsigned int index;
    unsigned int channel;
    double fraction_x;
    double fraction_y;
    double weights[4];
    double alpha;
    double premultiplied[3];
    double weighted_alpha;

    x = wl_Lwlde_icon_clamp(x, 0.0, (double)(image->width - 1U));
    y = wl_Lwlde_icon_clamp(y, 0.0, (double)(image->height - 1U));
    x0 = (unsigned int)x;
    y0 = (unsigned int)y;
    x1 = x0 + 1U < image->width ? x0 + 1U : x0;
    y1 = y0 + 1U < image->height ? y0 + 1U : y0;
    fraction_x = x - (double)x0;
    fraction_y = y - (double)y0;

    offsets[0] = (y0 * image->width + x0) * 4U;
    offsets[1] = (y0 * image->width + x1) * 4U;
    offsets[2] = (y1 * image->width + x0) * 4U;
    offsets[3] = (y1 * image->width + x1) * 4U;
    weights[0] = (1.0 - fraction_x) * (1.0 - fraction_y);
    weights[1] = fraction_x * (1.0 - fraction_y);
    weights[2] = (1.0 - fraction_x) * fraction_y;
    weights[3] = fraction_x * fraction_y;

    alpha = 0.0;
    premultiplied[0] = 0.0;
    premultiplied[1] = 0.0;
    premultiplied[2] = 0.0;
    for (index = 0U; index < 4U; ++index) {
        weighted_alpha = (double)image->pixels[offsets[index] + 3U] * weights[index];
        alpha += weighted_alpha;
        for (channel = 0U; channel < 3U; ++channel) {
            premultiplied[channel] +=
                (double)image->pixels[offsets[index] + channel] * weighted_alpha;
        }
    }

    if (alpha <= 0.000001) {
        output[0] = 0U;
        output[1] = 0U;
        output[2] = 0U;
        output[3] = 0U;
        return;
    }
    for (channel = 0U; channel < 3U; ++channel) {
        output[channel] = wl_Lwlde_icon_to_u8(premultiplied[channel] / alpha);
    }
    output[3] = wl_Lwlde_icon_to_u8(alpha);
}

static void wl_Lwlde_icon_alpha_over(
    unsigned char destination[4],
    const unsigned char source[4]
)
{
    double source_alpha;
    double destination_alpha;
    double output_alpha;
    unsigned int channel;

    source_alpha = (double)source[3] / 255.0;
    if (source_alpha <= 0.0) return;
    if (source_alpha >= 1.0) {
        for (channel = 0U; channel < 4U; ++channel) destination[channel] = source[channel];
        return;
    }

    destination_alpha = (double)destination[3] / 255.0;
    output_alpha = source_alpha + destination_alpha * (1.0 - source_alpha);
    if (output_alpha <= 0.000001) {
        for (channel = 0U; channel < 4U; ++channel) destination[channel] = 0U;
        return;
    }

    for (channel = 0U; channel < 3U; ++channel) {
        destination[channel] = wl_Lwlde_icon_to_u8(
            ((double)source[channel] * source_alpha +
                (double)destination[channel] * destination_alpha * (1.0 - source_alpha)) /
            output_alpha);
    }
    destination[3] = wl_Lwlde_icon_to_u8(output_alpha * 255.0);
}

static int wl_Lwlde_icon_inside_mask(
    wl_Lwlde_app_icon_mask mask,
    double x,
    double y
)
{
    double radius;
    double qx;
    double qy;
    double outside_x;
    double outside_y;
    double x2;
    double y2;

    if (mask == WL_LWDE_APP_ICON_CIRCLE) return x * x + y * y <= 1.0;
    if (mask == WL_LWDE_APP_ICON_ROUNDED_SQUARE) {
        radius = 0.24;
        qx = (x < 0.0 ? -x : x) - (1.0 - radius);
        qy = (y < 0.0 ? -y : y) - (1.0 - radius);
        outside_x = qx > 0.0 ? qx : 0.0;
        outside_y = qy > 0.0 ? qy : 0.0;
        if (qx > 0.0 || qy > 0.0) {
            return outside_x * outside_x + outside_y * outside_y <= radius * radius;
        }
        return 1;
    }
    x2 = x * x;
    y2 = y * y;
    return x2 * x2 + y2 * y2 <= 1.0;
}

static unsigned int wl_Lwlde_icon_mask_coverage(
    wl_Lwlde_app_icon_mask mask,
    unsigned int x,
    unsigned int y,
    unsigned int size
)
{
    static const double samples[2] = { 0.25, 0.75 };
    unsigned int sample_x;
    unsigned int sample_y;
    unsigned int covered;
    double normalized_x;
    double normalized_y;

    covered = 0U;
    for (sample_y = 0U; sample_y < 2U; ++sample_y) {
        for (sample_x = 0U; sample_x < 2U; ++sample_x) {
            normalized_x = (((double)x + samples[sample_x]) / (double)size) * 2.0 - 1.0;
            normalized_y = (((double)y + samples[sample_y]) / (double)size) * 2.0 - 1.0;
            if (wl_Lwlde_icon_inside_mask(mask, normalized_x, normalized_y)) ++covered;
        }
    }
    return covered;
}

static void wl_Lwlde_icon_cover_coordinates(
    const wl_Lwlde_rgba_image_view *image,
    unsigned int x,
    unsigned int y,
    unsigned int size,
    double *source_x,
    double *source_y
)
{
    double side;
    double crop;
    if (image->width >= image->height) {
        side = (double)image->height;
        crop = ((double)image->width - side) * 0.5;
        *source_x = crop + ((double)x + 0.5) * side / (double)size - 0.5;
        *source_y = ((double)y + 0.5) * side / (double)size - 0.5;
    } else {
        side = (double)image->width;
        crop = ((double)image->height - side) * 0.5;
        *source_x = ((double)x + 0.5) * side / (double)size - 0.5;
        *source_y = crop + ((double)y + 0.5) * side / (double)size - 0.5;
    }
}

wl_Lwlde_result wl_Lwlde_adaptive_app_icon_render_rgba(
    const wl_Lwlde_adaptive_app_icon *icon,
    const wl_Lwlde_rgba_image_view *background,
    const wl_Lwlde_rgba_image_view *foreground,
    unsigned int output_size,
    unsigned char *output_rgba,
    unsigned int output_capacity
)
{
    unsigned int required_capacity;
    unsigned int x;
    unsigned int y;
    unsigned int channel;
    unsigned int coverage;
    unsigned int output_offset;
    double safe_zone;
    double foreground_scale;
    double foreground_width;
    double foreground_height;
    double foreground_left;
    double foreground_top;
    double destination_x;
    double destination_y;
    double source_x;
    double source_y;
    double background_x;
    double background_y;
    unsigned char pixel[4];
    unsigned char foreground_pixel[4];

    if (wl_Lwlde_adaptive_app_icon_validate(icon) != WL_LWDE_OK) {
        return WL_LWDE_INVALID_APP_ICON;
    }
    if (output_rgba == 0) return WL_LWDE_INVALID_ARGUMENT;
    if (output_size < WL_LWDE_MIN_ADAPTIVE_ICON_OUTPUT_SIZE ||
        output_size > WL_LWDE_MAX_ADAPTIVE_ICON_OUTPUT_SIZE) {
        return WL_LWDE_INVALID_ICON_OUTPUT;
    }
    if (!wl_Lwlde_icon_image_valid(background) ||
        !wl_Lwlde_icon_image_valid(foreground)) {
        return WL_LWDE_INVALID_ICON_PIXELS;
    }

    required_capacity = output_size * output_size * 4U;
    if (output_capacity < required_capacity) return WL_LWDE_INVALID_ICON_OUTPUT;

    safe_zone = (double)output_size * (double)icon->safe_zone_percent / 100.0;
    foreground_scale = safe_zone / (double)foreground->width;
    if (safe_zone / (double)foreground->height < foreground_scale) {
        foreground_scale = safe_zone / (double)foreground->height;
    }
    foreground_width = (double)foreground->width * foreground_scale;
    foreground_height = (double)foreground->height * foreground_scale;
    foreground_left = ((double)output_size - foreground_width) * 0.5;
    foreground_top = ((double)output_size - foreground_height) * 0.5;

    for (y = 0U; y < output_size; ++y) {
        for (x = 0U; x < output_size; ++x) {
            wl_Lwlde_icon_cover_coordinates(background, x, y, output_size,
                &background_x, &background_y);
            wl_Lwlde_icon_sample(background, background_x, background_y, pixel);

            destination_x = (double)x + 0.5;
            destination_y = (double)y + 0.5;
            if (destination_x >= foreground_left &&
                destination_x < foreground_left + foreground_width &&
                destination_y >= foreground_top &&
                destination_y < foreground_top + foreground_height) {
                source_x = (destination_x - foreground_left) / foreground_scale - 0.5;
                source_y = (destination_y - foreground_top) / foreground_scale - 0.5;
                wl_Lwlde_icon_sample(foreground, source_x, source_y, foreground_pixel);
                wl_Lwlde_icon_alpha_over(pixel, foreground_pixel);
            }

            coverage = wl_Lwlde_icon_mask_coverage(icon->mask, x, y, output_size);
            pixel[3] = (unsigned char)(((unsigned int)pixel[3] * coverage + 2U) / 4U);
            output_offset = (y * output_size + x) * 4U;
            for (channel = 0U; channel < 4U; ++channel) {
                output_rgba[output_offset + channel] = pixel[channel];
            }
        }
    }
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_adaptive_app_icon_render_monochrome_rgba(
    const wl_Lwlde_adaptive_app_icon *icon,
    const wl_Lwlde_rgba_image_view *background,
    const wl_Lwlde_rgba_image_view *monochrome,
    const unsigned char tint_rgb[3],
    unsigned int output_size,
    unsigned char *output_rgba,
    unsigned int output_capacity
)
{
    unsigned int required_capacity;
    unsigned int x;
    unsigned int y;
    unsigned int channel;
    unsigned int coverage;
    unsigned int output_offset;
    double safe_zone;
    double glyph_scale;
    double glyph_width;
    double glyph_height;
    double glyph_left;
    double glyph_top;
    double destination_x;
    double destination_y;
    double source_x;
    double source_y;
    double background_x;
    double background_y;
    unsigned char pixel[4];
    unsigned char glyph_pixel[4];

    if (wl_Lwlde_adaptive_app_icon_validate(icon) != WL_LWDE_OK) {
        return WL_LWDE_INVALID_APP_ICON;
    }
    if (output_rgba == 0 || tint_rgb == 0) return WL_LWDE_INVALID_ARGUMENT;
    if (output_size < WL_LWDE_MIN_ADAPTIVE_ICON_OUTPUT_SIZE ||
        output_size > WL_LWDE_MAX_ADAPTIVE_ICON_OUTPUT_SIZE) {
        return WL_LWDE_INVALID_ICON_OUTPUT;
    }
    if (!wl_Lwlde_icon_image_valid(background) ||
        !wl_Lwlde_icon_image_valid(monochrome)) {
        return WL_LWDE_INVALID_ICON_PIXELS;
    }

    required_capacity = output_size * output_size * 4U;
    if (output_capacity < required_capacity) return WL_LWDE_INVALID_ICON_OUTPUT;

    safe_zone = (double)output_size * (double)icon->safe_zone_percent / 100.0;
    glyph_scale = safe_zone / (double)monochrome->width;
    if (safe_zone / (double)monochrome->height < glyph_scale) {
        glyph_scale = safe_zone / (double)monochrome->height;
    }
    glyph_width = (double)monochrome->width * glyph_scale;
    glyph_height = (double)monochrome->height * glyph_scale;
    glyph_left = ((double)output_size - glyph_width) * 0.5;
    glyph_top = ((double)output_size - glyph_height) * 0.5;

    for (y = 0U; y < output_size; ++y) {
        for (x = 0U; x < output_size; ++x) {
            wl_Lwlde_icon_cover_coordinates(background, x, y, output_size,
                &background_x, &background_y);
            wl_Lwlde_icon_sample(background, background_x, background_y, pixel);

            destination_x = (double)x + 0.5;
            destination_y = (double)y + 0.5;
            if (destination_x >= glyph_left &&
                destination_x < glyph_left + glyph_width &&
                destination_y >= glyph_top &&
                destination_y < glyph_top + glyph_height) {
                source_x = (destination_x - glyph_left) / glyph_scale - 0.5;
                source_y = (destination_y - glyph_top) / glyph_scale - 0.5;
                wl_Lwlde_icon_sample(monochrome, source_x, source_y, glyph_pixel);
                glyph_pixel[0] = tint_rgb[0];
                glyph_pixel[1] = tint_rgb[1];
                glyph_pixel[2] = tint_rgb[2];
                wl_Lwlde_icon_alpha_over(pixel, glyph_pixel);
            }

            coverage = wl_Lwlde_icon_mask_coverage(icon->mask, x, y, output_size);
            pixel[3] = (unsigned char)(((unsigned int)pixel[3] * coverage + 2U) / 4U);
            output_offset = (y * output_size + x) * 4U;
            for (channel = 0U; channel < 4U; ++channel) {
                output_rgba[output_offset + channel] = pixel[channel];
            }
        }
    }
    return WL_LWDE_OK;
}

unsigned int wl_Lwlde_desktop_context_actions(
    wl_Lwlde_desktop_context_target target,
    unsigned int is_group_member,
    wl_Lwlde_desktop_context_action *actions_out,
    unsigned int action_capacity
)
{
    static const wl_Lwlde_desktop_context_action file_actions[3] = {
        WL_LWDE_CONTEXT_OPEN,
        WL_LWDE_CONTEXT_ADD_TO_GROUP,
        WL_LWDE_CONTEXT_PROPERTIES
    };
    static const wl_Lwlde_desktop_context_action grouped_file_actions[4] = {
        WL_LWDE_CONTEXT_OPEN,
        WL_LWDE_CONTEXT_ADD_TO_GROUP,
        WL_LWDE_CONTEXT_REMOVE_FROM_GROUP,
        WL_LWDE_CONTEXT_PROPERTIES
    };
    static const wl_Lwlde_desktop_context_action application_actions[4] = {
        WL_LWDE_CONTEXT_OPEN,
        WL_LWDE_CONTEXT_ADD_TO_GROUP,
        WL_LWDE_CONTEXT_CUSTOMIZE_APPLICATION_ICON,
        WL_LWDE_CONTEXT_PROPERTIES
    };
    static const wl_Lwlde_desktop_context_action grouped_application_actions[5] = {
        WL_LWDE_CONTEXT_OPEN,
        WL_LWDE_CONTEXT_ADD_TO_GROUP,
        WL_LWDE_CONTEXT_REMOVE_FROM_GROUP,
        WL_LWDE_CONTEXT_CUSTOMIZE_APPLICATION_ICON,
        WL_LWDE_CONTEXT_PROPERTIES
    };
    static const wl_Lwlde_desktop_context_action group_actions[5] = {
        WL_LWDE_CONTEXT_OPEN_GROUP,
        WL_LWDE_CONTEXT_ADD_GROUP_MEMBERS,
        WL_LWDE_CONTEXT_RENAME_GROUP,
        WL_LWDE_CONTEXT_UNGROUP,
        WL_LWDE_CONTEXT_PROPERTIES
    };
    static const wl_Lwlde_desktop_context_action desktop_background_actions[2] = {
        WL_LWDE_CONTEXT_CREATE_GROUP,
        WL_LWDE_CONTEXT_OPEN_DESKTOP_SETTINGS
    };
    const wl_Lwlde_desktop_context_action *selected;
    unsigned int count;

    selected = 0;
    count = 0U;
    switch (target) {
        case WL_LWDE_CONTEXT_FILE:
        case WL_LWDE_CONTEXT_FOLDER:
            if (is_group_member != 0U) {
                selected = grouped_file_actions;
                count = 4U;
            } else {
                selected = file_actions;
                count = 3U;
            }
            break;
        case WL_LWDE_CONTEXT_APPLICATION:
            if (is_group_member != 0U) {
                selected = grouped_application_actions;
                count = 5U;
            } else {
                selected = application_actions;
                count = 4U;
            }
            break;
        case WL_LWDE_CONTEXT_GROUP:
            selected = group_actions;
            count = 5U;
            break;
        case WL_LWDE_CONTEXT_DESKTOP_BACKGROUND:
            selected = desktop_background_actions;
            count = 2U;
            break;
        default:
            return 0U;
    }

    if (actions_out == 0) return count;
    if (action_capacity < count) return 0U;
    memcpy(actions_out, selected, count * sizeof(wl_Lwlde_desktop_context_action));
    return count;
}

static wl_Lwlde_result wl_Lwlde_validate_available_items_list(
    const wl_Lwlde_desktop_item_ref *available_items,
    unsigned int available_item_count
)
{
    unsigned int index;
    unsigned int previous;

    if (available_item_count > 0U && available_items == 0) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (available_item_count > WL_LWDE_MAX_DESKTOP_INVENTORY_ITEMS) {
        return WL_LWDE_INVALID_DESKTOP_GROUP;
    }
    for (index = 0U; index < available_item_count; ++index) {
        if (!wl_Lwlde_text_valid(available_items[index].id, WL_LWDE_DESKTOP_ID_CAPACITY) ||
            !wl_Lwlde_text_valid(available_items[index].label, WL_LWDE_DESKTOP_LABEL_CAPACITY) ||
            available_items[index].kind < WL_LWDE_DESKTOP_FILE ||
            available_items[index].kind > WL_LWDE_DESKTOP_APPLICATION) {
            return WL_LWDE_INVALID_DESKTOP_GROUP;
        }
        for (previous = 0U; previous < index; ++previous) {
            if (strcmp(available_items[index].id, available_items[previous].id) == 0) {
                return WL_LWDE_INVALID_DESKTOP_GROUP;
            }
        }
    }
    return WL_LWDE_OK;
}

static wl_Lwlde_result wl_Lwlde_validate_single_group(
    const wl_Lwlde_desktop_group *group,
    const wl_Lwlde_desktop_item_ref *available_items,
    unsigned int available_item_count
)
{
    unsigned int member_index;
    unsigned int previous_member;
    const char *member_id;

    if (group == 0) return WL_LWDE_INVALID_ARGUMENT;
    if (!wl_Lwlde_text_valid(group->id, WL_LWDE_DESKTOP_ID_CAPACITY) ||
        !wl_Lwlde_text_valid(group->label, WL_LWDE_DESKTOP_LABEL_CAPACITY) ||
        group->member_count == 0U ||
        group->member_count > WL_LWDE_MAX_DESKTOP_GROUP_MEMBERS ||
        group->member_ids == 0) {
        return WL_LWDE_INVALID_DESKTOP_GROUP;
    }
    for (member_index = 0U; member_index < group->member_count; ++member_index) {
        member_id = group->member_ids[member_index];
        if (!wl_Lwlde_text_valid(member_id, WL_LWDE_DESKTOP_ID_CAPACITY) ||
            !wl_Lwlde_desktop_item_exists(member_id, available_items, available_item_count)) {
            return WL_LWDE_INVALID_DESKTOP_GROUP;
        }
        for (previous_member = 0U; previous_member < member_index; ++previous_member) {
            if (strcmp(member_id, group->member_ids[previous_member]) == 0) {
                return WL_LWDE_INVALID_DESKTOP_GROUP;
            }
        }
    }
    return WL_LWDE_OK;
}

static int wl_Lwlde_find_group_index(
    const wl_Lwlde_desktop_groups *groups,
    const char *group_id,
    unsigned int *index_out
)
{
    unsigned int index;

    if (groups == 0 || groups->groups == 0 ||
        groups->count > groups->capacity ||
        groups->count > WL_LWDE_MAX_DESKTOP_GROUPS ||
        !wl_Lwlde_text_valid(group_id, WL_LWDE_DESKTOP_ID_CAPACITY)) {
        return 0;
    }
    for (index = 0U; index < groups->count; ++index) {
        if (strcmp(groups->groups[index].id, group_id) == 0) {
            if (index_out != 0) *index_out = index;
            return 1;
        }
    }
    return 0;
}

wl_Lwlde_result wl_Lwlde_desktop_groups_add_group(
    wl_Lwlde_desktop_groups *groups,
    const wl_Lwlde_desktop_group *group,
    const wl_Lwlde_desktop_item_ref *available_items,
    unsigned int available_item_count
)
{
    wl_Lwlde_result status;
    unsigned int existing_index;

    if (groups == 0 || group == 0) return WL_LWDE_INVALID_ARGUMENT;
    status = wl_Lwlde_validate_available_items_list(available_items, available_item_count);
    if (status != WL_LWDE_OK) return status;

    if (groups->count >= groups->capacity ||
        groups->count >= WL_LWDE_MAX_DESKTOP_GROUPS ||
        groups->groups == 0) {
        return WL_LWDE_TOO_MANY_DESKTOP_GROUPS;
    }
    status = wl_Lwlde_validate_single_group(group, available_items, available_item_count);
    if (status != WL_LWDE_OK) return status;

    if (wl_Lwlde_find_group_index(groups, group->id, &existing_index)) {
        return WL_LWDE_INVALID_DESKTOP_GROUP;
    }

    groups->groups[groups->count] = *group;
    groups->count++;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_desktop_groups_rename_group(
    wl_Lwlde_desktop_groups *groups,
    const char *group_id,
    const char *new_label,
    const wl_Lwlde_desktop_item_ref *available_items,
    unsigned int available_item_count
)
{
    wl_Lwlde_result status;
    unsigned int index;
    unsigned int label_len;

    if (groups == 0 || group_id == 0 || new_label == 0) return WL_LWDE_INVALID_ARGUMENT;
    status = wl_Lwlde_validate_available_items_list(available_items, available_item_count);
    if (status != WL_LWDE_OK) return status;
    if (!wl_Lwlde_text_valid(new_label, WL_LWDE_DESKTOP_LABEL_CAPACITY)) {
        return WL_LWDE_INVALID_DESKTOP_GROUP;
    }
    if (!wl_Lwlde_find_group_index(groups, group_id, &index)) {
        return WL_LWDE_INVALID_DESKTOP_GROUP;
    }
    status = wl_Lwlde_validate_single_group(&groups->groups[index], available_items, available_item_count);
    if (status != WL_LWDE_OK) return status;

    label_len = (unsigned int)strlen(new_label);
    memcpy(groups->groups[index].label, new_label, label_len + 1U);
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_desktop_groups_add_members(
    wl_Lwlde_desktop_groups *groups,
    const char *group_id,
    const char *const *members_to_add,
    unsigned int add_count,
    const wl_Lwlde_desktop_item_ref *available_items,
    unsigned int available_item_count,
    const char **scratch_member_ids,
    unsigned int scratch_capacity
)
{
    wl_Lwlde_result status;
    unsigned int index;
    unsigned int i;
    unsigned int combined_count;
    wl_Lwlde_desktop_group candidate;

    if (groups == 0 || group_id == 0 || scratch_member_ids == 0 ||
        (add_count > 0U && members_to_add == 0)) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    status = wl_Lwlde_validate_available_items_list(available_items, available_item_count);
    if (status != WL_LWDE_OK) return status;
    if (!wl_Lwlde_find_group_index(groups, group_id, &index)) {
        return WL_LWDE_INVALID_DESKTOP_GROUP;
    }

    combined_count = groups->groups[index].member_count + add_count;
    if (combined_count > WL_LWDE_MAX_DESKTOP_GROUP_MEMBERS ||
        combined_count > scratch_capacity) {
        return WL_LWDE_INVALID_DESKTOP_GROUP;
    }
    for (i = 0U; i < groups->groups[index].member_count; ++i) {
        scratch_member_ids[i] = groups->groups[index].member_ids[i];
    }
    for (i = 0U; i < add_count; ++i) {
        scratch_member_ids[groups->groups[index].member_count + i] = members_to_add[i];
    }

    candidate = groups->groups[index];
    candidate.member_ids = scratch_member_ids;
    candidate.member_count = combined_count;
    status = wl_Lwlde_validate_single_group(&candidate, available_items, available_item_count);
    if (status != WL_LWDE_OK) return status;

    groups->groups[index] = candidate;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_desktop_groups_remove_members(
    wl_Lwlde_desktop_groups *groups,
    const char *group_id,
    const char *const *members_to_remove,
    unsigned int remove_count,
    const wl_Lwlde_desktop_item_ref *available_items,
    unsigned int available_item_count,
    const char **scratch_member_ids,
    unsigned int scratch_capacity
)
{
    wl_Lwlde_result status;
    unsigned int index;
    unsigned int i;
    unsigned int j;
    unsigned int remaining_count;
    int remove_flag;
    wl_Lwlde_desktop_group candidate;

    if (groups == 0 || group_id == 0 ||
        (remove_count > 0U && members_to_remove == 0)) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    status = wl_Lwlde_validate_available_items_list(available_items, available_item_count);
    if (status != WL_LWDE_OK) return status;
    if (!wl_Lwlde_find_group_index(groups, group_id, &index)) {
        return WL_LWDE_INVALID_DESKTOP_GROUP;
    }
    if (remove_count == 0U) return WL_LWDE_OK;

    for (i = 0U; i < remove_count; ++i) {
        if (!wl_Lwlde_text_valid(members_to_remove[i], WL_LWDE_DESKTOP_ID_CAPACITY) ||
            !wl_Lwlde_desktop_group_contains(&groups->groups[index], members_to_remove[i])) {
            return WL_LWDE_INVALID_DESKTOP_GROUP;
        }
        for (j = 0U; j < i; ++j) {
            if (strcmp(members_to_remove[i], members_to_remove[j]) == 0) {
                return WL_LWDE_INVALID_DESKTOP_GROUP;
            }
        }
    }

    remaining_count = 0U;
    for (i = 0U; i < groups->groups[index].member_count; ++i) {
        remove_flag = 0;
        for (j = 0U; j < remove_count; ++j) {
            if (strcmp(groups->groups[index].member_ids[i], members_to_remove[j]) == 0) {
                remove_flag = 1;
                break;
            }
        }
        if (!remove_flag) {
            if (scratch_member_ids == 0 || remaining_count >= scratch_capacity) {
                return WL_LWDE_INVALID_ARGUMENT;
            }
            scratch_member_ids[remaining_count] = groups->groups[index].member_ids[i];
            remaining_count++;
        }
    }

    if (remaining_count == 0U) {
        for (i = index + 1U; i < groups->count; ++i) {
            groups->groups[i - 1U] = groups->groups[i];
        }
        groups->count--;
        return WL_LWDE_OK;
    }

    candidate = groups->groups[index];
    candidate.member_ids = scratch_member_ids;
    candidate.member_count = remaining_count;
    status = wl_Lwlde_validate_single_group(&candidate, available_items, available_item_count);
    if (status != WL_LWDE_OK) return status;

    groups->groups[index] = candidate;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_desktop_groups_ungroup(
    wl_Lwlde_desktop_groups *groups,
    const char *group_id,
    const wl_Lwlde_desktop_item_ref *available_items,
    unsigned int available_item_count
)
{
    wl_Lwlde_result status;
    unsigned int index;
    unsigned int i;

    if (groups == 0 || group_id == 0) return WL_LWDE_INVALID_ARGUMENT;
    status = wl_Lwlde_validate_available_items_list(available_items, available_item_count);
    if (status != WL_LWDE_OK) return status;
    if (!wl_Lwlde_find_group_index(groups, group_id, &index)) {
        return WL_LWDE_INVALID_DESKTOP_GROUP;
    }
    for (i = index + 1U; i < groups->count; ++i) {
        groups->groups[i - 1U] = groups->groups[i];
    }
    groups->count--;
    return WL_LWDE_OK;
}

static unsigned long wl_Lwlde_crc32_ieee(const unsigned char *bytes, unsigned int len)
{
    unsigned long crc;
    unsigned int i;
    unsigned int bit;

    crc = 0xFFFFFFFFUL;
    for (i = 0U; i < len; ++i) {
        crc ^= (unsigned long)bytes[i];
        for (bit = 0U; bit < 8U; ++bit) {
            if ((crc & 1UL) != 0UL) {
                crc = (crc >> 1) ^ 0xEDB88320UL;
            } else {
                crc >>= 1;
            }
        }
    }
    return crc ^ 0xFFFFFFFFUL;
}

static void wl_Lwlde_write_u16_le(unsigned char *dst, unsigned int value)
{
    dst[0] = (unsigned char)(value & 0xFFU);
    dst[1] = (unsigned char)((value >> 8) & 0xFFU);
}

static void wl_Lwlde_write_u32_le(unsigned char *dst, unsigned long value)
{
    dst[0] = (unsigned char)(value & 0xFFUL);
    dst[1] = (unsigned char)((value >> 8) & 0xFFUL);
    dst[2] = (unsigned char)((value >> 16) & 0xFFUL);
    dst[3] = (unsigned char)((value >> 24) & 0xFFUL);
}

static unsigned int wl_Lwlde_read_u16_le(const unsigned char *src)
{
    return (unsigned int)src[0] | ((unsigned int)src[1] << 8);
}

static unsigned long wl_Lwlde_read_u32_le(const unsigned char *src)
{
    return (unsigned long)src[0] |
           ((unsigned long)src[1] << 8) |
           ((unsigned long)src[2] << 16) |
           ((unsigned long)src[3] << 24);
}

static int wl_Lwlde_tx_id_is_zero(const unsigned char tx_id[16])
{
    unsigned int i;
    for (i = 0U; i < 16U; ++i) {
        if (tx_id[i] != 0U) return 0;
    }
    return 1;
}

wl_Lwlde_result wl_Lwlde_restore_ledger_init(
    wl_Lwlde_restore_ledger *ledger,
    wl_Lwlde_restore_record *storage,
    unsigned int capacity
)
{
    if (ledger == 0 || (capacity > 0U && storage == 0)) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    ledger->records = storage;
    ledger->count = 0U;
    ledger->capacity = capacity;
    ledger->next_sequence_lo = 1UL;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_restore_ledger_begin(
    wl_Lwlde_restore_ledger *ledger,
    const unsigned char transaction_id[16],
    unsigned int adapter_id,
    unsigned int adapter_version,
    const char *resource,
    const unsigned char *original_payload,
    unsigned int original_len,
    const unsigned char *applied_payload,
    unsigned int applied_len,
    const char *owner_token,
    wl_Lwlde_restore_record *record_out
)
{
    unsigned int res_len;
    unsigned int own_len;
    wl_Lwlde_restore_record rec;

    if (ledger == 0 || transaction_id == 0 || resource == 0 || owner_token == 0 ||
        (original_len > 0U && original_payload == 0) ||
        (applied_len > 0U && applied_payload == 0)) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (wl_Lwlde_tx_id_is_zero(transaction_id) ||
        original_len > WL_LWDE_MAX_RECORD_PAYLOAD_BYTES ||
        applied_len > WL_LWDE_MAX_RECORD_PAYLOAD_BYTES) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    res_len = (unsigned int)strlen(resource);
    own_len = (unsigned int)strlen(owner_token);
    if (res_len == 0U || res_len > 255U || own_len == 0U || own_len > 255U) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (ledger->count >= ledger->capacity || ledger->records == 0) {
        return WL_LWDE_INVALID_ARGUMENT;
    }

    memset(&rec, 0, sizeof(rec));
    rec.sequence_lo = ledger->next_sequence_lo;
    rec.sequence_hi = 0UL;
    memcpy(rec.transaction_id, transaction_id, 16U);
    rec.state = WL_LWDE_JOURNAL_PENDING;
    rec.adapter_id = adapter_id;
    rec.adapter_version = adapter_version;
    memcpy(rec.resource, resource, res_len + 1U);
    rec.resource_len = res_len;
    if (original_len > 0U) memcpy(rec.original_payload, original_payload, original_len);
    rec.original_len = original_len;
    if (applied_len > 0U) memcpy(rec.applied_payload, applied_payload, applied_len);
    rec.applied_len = applied_len;
    memcpy(rec.owner_token, owner_token, own_len + 1U);
    rec.owner_len = own_len;

    ledger->records[ledger->count] = rec;
    ledger->count++;
    ledger->next_sequence_lo++;
    if (record_out != 0) *record_out = rec;
    return WL_LWDE_OK;
}

static int wl_Lwlde_journal_transition_valid(
    wl_Lwlde_journal_state from_state,
    wl_Lwlde_journal_state to_state
)
{
    switch (from_state) {
        case WL_LWDE_JOURNAL_PENDING:
            return to_state == WL_LWDE_JOURNAL_APPLIED ||
                   to_state == WL_LWDE_JOURNAL_FAILED ||
                   to_state == WL_LWDE_JOURNAL_RESTORE_STARTED;
        case WL_LWDE_JOURNAL_APPLIED:
            return to_state == WL_LWDE_JOURNAL_RESTORE_STARTED ||
                   to_state == WL_LWDE_JOURNAL_FAILED;
        case WL_LWDE_JOURNAL_RESTORE_STARTED:
            return to_state == WL_LWDE_JOURNAL_RESTORED ||
                   to_state == WL_LWDE_JOURNAL_FAILED;
        case WL_LWDE_JOURNAL_RESTORED:
        case WL_LWDE_JOURNAL_FAILED:
        default:
            return 0;
    }
}

wl_Lwlde_result wl_Lwlde_restore_ledger_transition(
    wl_Lwlde_restore_ledger *ledger,
    const unsigned char transaction_id[16],
    wl_Lwlde_journal_state next_state,
    wl_Lwlde_restore_record *record_out
)
{
    unsigned int i;
    int found;
    wl_Lwlde_restore_record latest;

    if (ledger == 0 || ledger->records == 0 || transaction_id == 0) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (ledger->count >= ledger->capacity) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    found = 0;
    for (i = ledger->count; i > 0U; --i) {
        if (memcmp(ledger->records[i - 1U].transaction_id, transaction_id, 16U) == 0) {
            latest = ledger->records[i - 1U];
            found = 1;
            break;
        }
    }
    if (!found) return WL_LWDE_INVALID_ARGUMENT;
    if (!wl_Lwlde_journal_transition_valid(latest.state, next_state)) {
        return WL_LWDE_INVALID_ARGUMENT;
    }

    latest.sequence_lo = ledger->next_sequence_lo;
    latest.state = next_state;
    ledger->records[ledger->count] = latest;
    ledger->count++;
    ledger->next_sequence_lo++;
    if (record_out != 0) *record_out = latest;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_restore_record_encode(
    const wl_Lwlde_restore_record *record,
    unsigned char *out_bytes,
    unsigned int out_capacity,
    unsigned int *out_written
)
{
    unsigned int payload_len;
    unsigned int total_len;
    unsigned int pos;
    unsigned long crc;

    if (out_written != 0) *out_written = 0U;
    if (record == 0 || out_bytes == 0 || out_written == 0) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (record->resource_len == 0U || record->resource_len > 255U ||
        record->owner_len == 0U || record->owner_len > 255U ||
        record->original_len > WL_LWDE_MAX_RECORD_PAYLOAD_BYTES ||
        record->applied_len > WL_LWDE_MAX_RECORD_PAYLOAD_BYTES) {
        return WL_LWDE_INVALID_ARGUMENT;
    }

    payload_len = 8U + 16U + 1U + 2U + 2U +
                  1U + record->resource_len +
                  2U + record->original_len +
                  2U + record->applied_len +
                  2U + record->owner_len;
    total_len = 4U + 2U + 4U + payload_len + 4U;
    if (out_capacity < total_len) return WL_LWDE_INVALID_ARGUMENT;

    out_bytes[0] = 'W'; out_bytes[1] = 'L'; out_bytes[2] = 'J'; out_bytes[3] = 'R';
    wl_Lwlde_write_u16_le(out_bytes + 4U, 1U);
    wl_Lwlde_write_u32_le(out_bytes + 6U, (unsigned long)payload_len);

    pos = 10U;
    wl_Lwlde_write_u32_le(out_bytes + pos, record->sequence_lo);
    wl_Lwlde_write_u32_le(out_bytes + pos + 4U, record->sequence_hi);
    pos += 8U;
    memcpy(out_bytes + pos, record->transaction_id, 16U);
    pos += 16U;
    out_bytes[pos++] = (unsigned char)record->state;
    wl_Lwlde_write_u16_le(out_bytes + pos, record->adapter_id); pos += 2U;
    wl_Lwlde_write_u16_le(out_bytes + pos, record->adapter_version); pos += 2U;

    out_bytes[pos++] = (unsigned char)record->resource_len;
    memcpy(out_bytes + pos, record->resource, record->resource_len);
    pos += record->resource_len;

    wl_Lwlde_write_u16_le(out_bytes + pos, record->original_len); pos += 2U;
    if (record->original_len > 0U) {
        memcpy(out_bytes + pos, record->original_payload, record->original_len);
        pos += record->original_len;
    }

    wl_Lwlde_write_u16_le(out_bytes + pos, record->applied_len); pos += 2U;
    if (record->applied_len > 0U) {
        memcpy(out_bytes + pos, record->applied_payload, record->applied_len);
        pos += record->applied_len;
    }

    wl_Lwlde_write_u16_le(out_bytes + pos, record->owner_len); pos += 2U;
    memcpy(out_bytes + pos, record->owner_token, record->owner_len);
    pos += record->owner_len;

    crc = wl_Lwlde_crc32_ieee(out_bytes + 10U, payload_len);
    wl_Lwlde_write_u32_le(out_bytes + pos, crc);
    *out_written = total_len;
    return WL_LWDE_OK;
}

wl_Lwlde_result wl_Lwlde_restore_record_decode(
    const unsigned char *bytes,
    unsigned int byte_len,
    unsigned int *bytes_consumed,
    wl_Lwlde_restore_record *record_out
)
{
    unsigned int version;
    unsigned long payload_len;
    unsigned int total_len;
    unsigned int pos;
    unsigned int end_payload;
    unsigned long expected_crc;
    unsigned long actual_crc;
    wl_Lwlde_restore_record rec;

    if (bytes_consumed != 0) *bytes_consumed = 0U;
    if (bytes == 0 || bytes_consumed == 0 || record_out == 0 || byte_len < 14U) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (bytes[0] != 'W' || bytes[1] != 'L' || bytes[2] != 'J' || bytes[3] != 'R') {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    version = wl_Lwlde_read_u16_le(bytes + 4U);
    if (version != 1U) return WL_LWDE_INVALID_ARGUMENT;

    payload_len = wl_Lwlde_read_u32_le(bytes + 6U);
    if (payload_len < 36UL || payload_len > 4096UL) return WL_LWDE_INVALID_ARGUMENT;
    total_len = 10U + (unsigned int)payload_len + 4U;
    if (byte_len < total_len) return WL_LWDE_INVALID_ARGUMENT;

    expected_crc = wl_Lwlde_crc32_ieee(bytes + 10U, (unsigned int)payload_len);
    actual_crc = wl_Lwlde_read_u32_le(bytes + 10U + (unsigned int)payload_len);
    if (expected_crc != actual_crc) return WL_LWDE_INVALID_ARGUMENT;

    memset(&rec, 0, sizeof(rec));
    pos = 10U;
    end_payload = 10U + (unsigned int)payload_len;
    rec.sequence_lo = wl_Lwlde_read_u32_le(bytes + pos);
    rec.sequence_hi = wl_Lwlde_read_u32_le(bytes + pos + 4U);
    pos += 8U;
    memcpy(rec.transaction_id, bytes + pos, 16U);
    pos += 16U;
    if (bytes[pos] > (unsigned char)WL_LWDE_JOURNAL_FAILED) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    rec.state = (wl_Lwlde_journal_state)bytes[pos++];
    rec.adapter_id = wl_Lwlde_read_u16_le(bytes + pos); pos += 2U;
    rec.adapter_version = wl_Lwlde_read_u16_le(bytes + pos); pos += 2U;

    rec.resource_len = (unsigned int)bytes[pos++];
    if (rec.resource_len == 0U || pos + rec.resource_len > end_payload) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    memcpy(rec.resource, bytes + pos, rec.resource_len);
    rec.resource[rec.resource_len] = '\0';
    pos += rec.resource_len;

    if (pos + 2U > end_payload) return WL_LWDE_INVALID_ARGUMENT;
    rec.original_len = wl_Lwlde_read_u16_le(bytes + pos); pos += 2U;
    if (rec.original_len > WL_LWDE_MAX_RECORD_PAYLOAD_BYTES ||
        pos + rec.original_len > end_payload) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (rec.original_len > 0U) {
        memcpy(rec.original_payload, bytes + pos, rec.original_len);
        pos += rec.original_len;
    }

    if (pos + 2U > end_payload) return WL_LWDE_INVALID_ARGUMENT;
    rec.applied_len = wl_Lwlde_read_u16_le(bytes + pos); pos += 2U;
    if (rec.applied_len > WL_LWDE_MAX_RECORD_PAYLOAD_BYTES ||
        pos + rec.applied_len > end_payload) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    if (rec.applied_len > 0U) {
        memcpy(rec.applied_payload, bytes + pos, rec.applied_len);
        pos += rec.applied_len;
    }

    if (pos + 2U > end_payload) return WL_LWDE_INVALID_ARGUMENT;
    rec.owner_len = wl_Lwlde_read_u16_le(bytes + pos); pos += 2U;
    if (rec.owner_len == 0U || rec.owner_len > 255U || pos + rec.owner_len != end_payload) {
        return WL_LWDE_INVALID_ARGUMENT;
    }
    memcpy(rec.owner_token, bytes + pos, rec.owner_len);
    rec.owner_token[rec.owner_len] = '\0';

    *record_out = rec;
    *bytes_consumed = total_len;
    return WL_LWDE_OK;
}

wl_Lwlde_recovery_action wl_Lwlde_restore_plan_recovery(
    const wl_Lwlde_restore_ledger *ledger,
    const unsigned char transaction_id[16]
)
{
    unsigned int i;

    if (ledger == 0 || ledger->records == 0 || transaction_id == 0) {
        return WL_LWDE_RECOVERY_NONE;
    }
    for (i = ledger->count; i > 0U; --i) {
        if (memcmp(ledger->records[i - 1U].transaction_id, transaction_id, 16U) == 0) {
            switch (ledger->records[i - 1U].state) {
                case WL_LWDE_JOURNAL_PENDING:
                case WL_LWDE_JOURNAL_APPLIED:
                    return WL_LWDE_RECOVERY_ROLLBACK_ORIGINAL;
                case WL_LWDE_JOURNAL_RESTORE_STARTED:
                    return WL_LWDE_RECOVERY_RESUME_RESTORE;
                case WL_LWDE_JOURNAL_FAILED:
                    return WL_LWDE_RECOVERY_REPAIR_NEEDED;
                case WL_LWDE_JOURNAL_RESTORED:
                default:
                    return WL_LWDE_RECOVERY_NONE;
            }
        }
    }
    return WL_LWDE_RECOVERY_NONE;
}

