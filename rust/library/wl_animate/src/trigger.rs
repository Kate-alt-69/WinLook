//! Portable event/interaction triggers and staggered timeline helpers.
//!
//! `wl_animate` never hooks OS events or windows directly. Hosts or event routers
//! (such as `wl_bgw_runtime`) translate platform events into [`TriggerSource`]
//! values and evaluate trigger rules against caller-owned animations.

use std::time::Duration;

use crate::{Animation, PlaybackState, Tween};

/// Platform-neutral source event that can drive an animation transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TriggerSource {
    WindowActivated,
    WindowCreated,
    WindowDestroyed,
    WindowShown,
    WindowGeometryChanged,
    WindowMinimized,
    WindowRestored,
    PointerEnter,
    PointerLeave,
    Press,
    Focus,
    Custom(u32),
}

/// Action applied to an animation or tween when a trigger fires.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerReaction {
    Play,
    Pause,
    Resume,
    Cancel,
    Restart,
}

impl TriggerReaction {
    /// Applies this reaction to a caller-owned [`Tween`].
    pub fn apply_to_tween<T: crate::Interpolate>(self, tween: &mut Tween<T>) {
        match self {
            Self::Play => {
                if matches!(
                    tween.state(),
                    PlaybackState::Pending | PlaybackState::Finished | PlaybackState::Cancelled
                ) {
                    tween.restart();
                } else if tween.state() == PlaybackState::Paused {
                    tween.resume();
                }
            }
            Self::Pause => tween.pause(),
            Self::Resume => tween.resume(),
            Self::Cancel => tween.cancel(),
            Self::Restart => tween.restart(),
        }
    }

    /// Applies this reaction to a caller-owned [`Animation`].
    pub fn apply_to_animation<T: crate::Interpolate>(self, animation: &mut Animation<T>) {
        match self {
            Self::Play => {
                if matches!(
                    animation.state(),
                    PlaybackState::Pending | PlaybackState::Finished | PlaybackState::Cancelled
                ) {
                    animation.restart();
                } else if animation.state() == PlaybackState::Paused {
                    animation.resume();
                }
            }
            Self::Pause => animation.pause(),
            Self::Resume => animation.resume(),
            Self::Cancel => animation.cancel(),
            Self::Restart => animation.restart(),
        }
    }
}

/// Declarative mapping from a [`TriggerSource`] to a [`TriggerReaction`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnimationTriggerRule {
    pub source: TriggerSource,
    pub reaction: TriggerReaction,
}

impl AnimationTriggerRule {
    pub const fn new(source: TriggerSource, reaction: TriggerReaction) -> Self {
        Self { source, reaction }
    }

    /// Evaluates an incoming `source` and returns its reaction if matched.
    pub fn evaluate(self, source: TriggerSource) -> Option<TriggerReaction> {
        if self.source == source {
            Some(self.reaction)
        } else {
            None
        }
    }
}

/// Computes deterministic per-item stagger delays for parallel UI/desktop
/// transitions (for example, desktop icon entrance or group reveal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaggerSchedule {
    base_delay: Duration,
    step_delay: Duration,
}

impl StaggerSchedule {
    pub const fn new(base_delay: Duration, step_delay: Duration) -> Self {
        Self {
            base_delay,
            step_delay,
        }
    }

    /// Returns the delay for item `index`, saturating cleanly on overflow.
    pub fn delay_for(&self, index: usize) -> Duration {
        let index_u32 = u32::try_from(index).unwrap_or(u32::MAX);
        self.base_delay
            .saturating_add(self.step_delay.saturating_mul(index_u32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Easing;

    #[test]
    fn trigger_rule_matches_and_controls_tween_lifecycle() {
        let enter = AnimationTriggerRule::new(TriggerSource::WindowShown, TriggerReaction::Restart);
        let pause =
            AnimationTriggerRule::new(TriggerSource::WindowMinimized, TriggerReaction::Pause);

        let mut tween = Tween::new(0.0_f64, 100.0, Duration::from_millis(200), Easing::Linear);
        assert_eq!(enter.evaluate(TriggerSource::PointerLeave), None);

        let reaction = enter.evaluate(TriggerSource::WindowShown).unwrap();
        reaction.apply_to_tween(&mut tween);
        assert_eq!(tween.advance(Duration::from_millis(100)), 50.0);

        pause
            .evaluate(TriggerSource::WindowMinimized)
            .unwrap()
            .apply_to_tween(&mut tween);
        assert_eq!(tween.state(), PlaybackState::Paused);
        assert_eq!(tween.advance(Duration::from_millis(500)), 50.0);

        TriggerReaction::Play.apply_to_tween(&mut tween);
        assert_eq!(tween.state(), PlaybackState::Running);
        assert_eq!(tween.advance(Duration::from_millis(100)), 100.0);
        assert_eq!(tween.state(), PlaybackState::Finished);
    }

    #[test]
    fn stagger_schedule_computes_saturated_delays() {
        let schedule = StaggerSchedule::new(Duration::from_millis(20), Duration::from_millis(15));
        assert_eq!(schedule.delay_for(0), Duration::from_millis(20));
        assert_eq!(schedule.delay_for(3), Duration::from_millis(65));

        let huge = StaggerSchedule::new(Duration::ZERO, Duration::from_secs(u64::MAX / 2));
        assert_eq!(huge.delay_for(4), Duration::MAX);
    }

    #[test]
    fn trigger_reaction_controls_keyframed_animation_lifecycle() {
        let track = crate::KeyframeTrack::new(vec![
            crate::Keyframe::new(Duration::ZERO, 0.0_f64, Easing::Linear),
            crate::Keyframe::new(Duration::from_millis(200), 100.0, Easing::Linear),
        ])
        .unwrap();
        let mut animation = Animation::new(
            track,
            Duration::from_millis(200),
            Duration::ZERO,
            crate::IterationCount::Once,
            crate::Direction::Normal,
            crate::FillMode::Forwards,
        )
        .unwrap();

        TriggerReaction::Play.apply_to_animation(&mut animation);
        assert_eq!(animation.state(), PlaybackState::Pending);
        assert_eq!(animation.advance(Duration::from_millis(100)), Some(50.0));

        TriggerReaction::Pause.apply_to_animation(&mut animation);
        assert_eq!(animation.state(), PlaybackState::Paused);

        TriggerReaction::Resume.apply_to_animation(&mut animation);
        assert_eq!(animation.state(), PlaybackState::Running);
        assert_eq!(animation.advance(Duration::from_millis(100)), Some(100.0));
        assert_eq!(animation.state(), PlaybackState::Finished);
    }
}
