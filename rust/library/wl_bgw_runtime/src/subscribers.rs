//! Feature-owner bounded event subscribers (`bgw.diagnostics`,
//! `wlde.scene_invalidation`, and `wl_animate.triggers`).

use wl_animate::{AnimationTriggerRule, TriggerSource, Tween};
use wl_traton::{TratonEventKind, WinEventCategory};

use crate::event_router::{
    EventKindFilter, EventMailbox, EventRouter, EventSubscriptionError,
    DEFAULT_EVENT_MAILBOX_CAPACITY,
};

/// Maps normalized Traton events into platform-neutral `wl_animate` trigger sources.
pub(crate) fn traton_event_to_trigger_source(kind: TratonEventKind) -> Option<TriggerSource> {
    match kind {
        TratonEventKind::WindowActivated => Some(TriggerSource::WindowActivated),
        TratonEventKind::WindowCreated => Some(TriggerSource::WindowCreated),
        TratonEventKind::WindowDestroyed => Some(TriggerSource::WindowDestroyed),
        TratonEventKind::WindowShown => Some(TriggerSource::WindowShown),
        TratonEventKind::WindowMoved
        | TratonEventKind::WindowResized
        | TratonEventKind::WindowGeometryChanged => Some(TriggerSource::WindowGeometryChanged),
        TratonEventKind::WindowMinimized => Some(TriggerSource::WindowMinimized),
        TratonEventKind::WindowRestored => Some(TriggerSource::WindowRestored),
        _ => None,
    }
}

/// Summary returned after draining all BGW subscriber mailboxes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SubscriberDrainSummary {
    pub(crate) diagnostics_events: u64,
    pub(crate) wlde_scene_events: u64,
    pub(crate) wlde_dropped_events: u64,
    pub(crate) animate_events: u64,
    pub(crate) animate_reactions_applied: u64,
    pub(crate) animate_dropped_events: u64,
}

/// Bounded subscriber mailboxes owned by BGW's main host loop.
pub(crate) struct BgwEventSubscribers {
    pub(crate) diagnostics: EventMailbox,
    pub(crate) wlde_scene: EventMailbox,
    pub(crate) animate_triggers: EventMailbox,
}

impl BgwEventSubscribers {
    /// Registers the standard BGW diagnostic, WLDE scene invalidation, and
    /// `wl_animate` trigger mailboxes on `router`.
    pub(crate) fn register(router: &mut EventRouter) -> Result<Self, EventSubscriptionError> {
        let diagnostics_filter =
            EventKindFilter::only(WinEventCategory::ALL.into_iter().map(|c| c.event_kind()))?;
        let diagnostics = router.subscribe(
            "bgw.diagnostics",
            diagnostics_filter,
            DEFAULT_EVENT_MAILBOX_CAPACITY,
        )?;

        let wlde_filter = EventKindFilter::only([
            TratonEventKind::ShellStarted,
            TratonEventKind::ShellStopped,
            TratonEventKind::ShellRestarted,
            TratonEventKind::ShellReady,
            TratonEventKind::ShellUnavailable,
            TratonEventKind::WindowCreated,
            TratonEventKind::WindowDestroyed,
            TratonEventKind::WindowShown,
            TratonEventKind::WindowHidden,
            TratonEventKind::WindowGeometryChanged,
            TratonEventKind::WindowMinimized,
            TratonEventKind::WindowRestored,
            TratonEventKind::MonitorTopologyChanged,
            TratonEventKind::DesktopInventoryInvalidated,
        ])?;
        let wlde_scene = router.subscribe(
            "wlde.scene_invalidation",
            wlde_filter,
            DEFAULT_EVENT_MAILBOX_CAPACITY,
        )?;

        let animate_filter = EventKindFilter::only([
            TratonEventKind::WindowActivated,
            TratonEventKind::WindowCreated,
            TratonEventKind::WindowDestroyed,
            TratonEventKind::WindowShown,
            TratonEventKind::WindowMoved,
            TratonEventKind::WindowResized,
            TratonEventKind::WindowGeometryChanged,
            TratonEventKind::WindowMinimized,
            TratonEventKind::WindowRestored,
        ])?;
        let animate_triggers = router.subscribe(
            "wl_animate.triggers",
            animate_filter,
            DEFAULT_EVENT_MAILBOX_CAPACITY,
        )?;

        Ok(Self {
            diagnostics,
            wlde_scene,
            animate_triggers,
        })
    }

    /// Drains all bounded subscriber mailboxes and handles dropped-event resync counters.
    pub(crate) fn drain(
        &self,
        rules: &[AnimationTriggerRule],
        animation_target: &mut Tween<f64>,
    ) -> SubscriberDrainSummary {
        let mut summary = SubscriberDrainSummary::default();

        while self.diagnostics.try_recv().is_ok() {
            summary.diagnostics_events = summary.diagnostics_events.saturating_add(1);
        }
        let _ = self.diagnostics.take_dropped_events();

        while self.wlde_scene.try_recv().is_ok() {
            summary.wlde_scene_events = summary.wlde_scene_events.saturating_add(1);
        }
        summary.wlde_dropped_events = self.wlde_scene.take_dropped_events();

        while let Ok(event) = self.animate_triggers.try_recv() {
            summary.animate_events = summary.animate_events.saturating_add(1);
            if let Some(source) = traton_event_to_trigger_source(event.kind) {
                for rule in rules {
                    if let Some(reaction) = rule.evaluate(source) {
                        reaction.apply_to_tween(animation_target);
                        summary.animate_reactions_applied =
                            summary.animate_reactions_applied.saturating_add(1);
                    }
                }
            }
        }
        summary.animate_dropped_events = self.animate_triggers.take_dropped_events();

        summary
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use wl_animate::{Easing, PlaybackState, TriggerReaction};
    use wl_traton::{TratonEvent, TratonEventPayload};

    use super::*;

    fn sample_event(kind: TratonEventKind) -> TratonEvent {
        TratonEvent {
            kind,
            target_selector: "10-22h2".to_owned(),
            provider_id: "traton.winevent.desktop".to_owned(),
            monotonic_timestamp_ns: 100,
            generation: 1,
            object: None,
            payload: TratonEventPayload::None,
        }
    }

    #[test]
    fn subscribers_fan_out_and_drive_wl_animate_rules() {
        let mut router = EventRouter::new();
        let subscribers = BgwEventSubscribers::register(&mut router).unwrap();
        assert_eq!(router.subscriber_count(), 3);

        let rules = [
            AnimationTriggerRule::new(TriggerSource::WindowShown, TriggerReaction::Restart),
            AnimationTriggerRule::new(TriggerSource::WindowMinimized, TriggerReaction::Pause),
        ];
        let mut tween = Tween::new(0.0_f64, 1.0, Duration::from_millis(200), Easing::Linear);

        router
            .publish(sample_event(TratonEventKind::WindowShown))
            .unwrap();
        router
            .publish(sample_event(TratonEventKind::DesktopInventoryInvalidated))
            .unwrap();

        let first = subscribers.drain(&rules, &mut tween);
        assert_eq!(first.diagnostics_events, 1);
        assert_eq!(first.wlde_scene_events, 2);
        assert_eq!(first.animate_events, 1);
        assert_eq!(first.animate_reactions_applied, 1);
        assert_eq!(tween.state(), PlaybackState::Pending);
        assert_eq!(tween.advance(Duration::from_millis(100)), 0.5);

        router
            .publish(sample_event(TratonEventKind::WindowMinimized))
            .unwrap();
        let second = subscribers.drain(&rules, &mut tween);
        assert_eq!(second.animate_reactions_applied, 1);
        assert_eq!(tween.state(), PlaybackState::Paused);
    }

    #[test]
    fn overflow_drop_counter_signals_resync_on_drain() {
        let mut router = EventRouter::new();
        let subscribers = BgwEventSubscribers::register(&mut router).unwrap();
        let mut tween = Tween::new(0.0_f64, 1.0, Duration::from_millis(100), Easing::Linear);

        for _ in 0..(DEFAULT_EVENT_MAILBOX_CAPACITY + 5) {
            router
                .publish(sample_event(TratonEventKind::WindowShown))
                .unwrap();
        }

        let summary = subscribers.drain(&[], &mut tween);
        assert_eq!(
            summary.wlde_scene_events,
            DEFAULT_EVENT_MAILBOX_CAPACITY as u64
        );
        assert_eq!(summary.wlde_dropped_events, 5);
        assert_eq!(summary.animate_dropped_events, 5);
    }
}
