//! The FlightScope card (Mevo+, Mevo Gen2, Xi): ironsight's device driver
//! ([`Mevo`]) on [`DriverActor`].
//!
//! The driver owns the device: it connects over TCP, runs the handshake,
//! configures and arms the device for the detected model in the detection
//! mode in effect, follows mode changes (a reconfigure and re-arm when the
//! change reaches the device), applies the Fusion camera config after the
//! camera's warmup, and reports readiness, tilt, roll, battery, shots and
//! the frames of each shot. The ball goes out as soon as the device's full
//! result arrives. The Xi's spin source is applied live, without a new
//! session; any other setting change takes a new session (a restart).
//!
//! The card adds its section ([`MevoSection`]), its shot source and the
//! **launch-only spin estimate** (beta): when the device reports a launch
//! with speed and launch angle but no spin and sends no flight result (very
//! short chips on the Xi), the card publishes its own flight result just
//! before the shot's `shot.finished`: `basis: modeled`, model
//! [`LAUNCH_ONLY_MODEL`], with only `assumed` holding a backspin of
//! `launch_only_spin` rpm per mph of ball speed and no sidespin. The launch
//! itself carries only what the device measured. A flight model and the
//! simulator outputs take the assumed spin as the launch's
//! (`CompletedShot::launch_for_flight`). Not for a shot whose mode at the
//! trigger was Putting, a launch under [`LAUNCH_ONLY_MIN_LAUNCH_DEG`] (it
//! rolls as a ground ball), or a `launch_only_spin` of 0.
//!
//! **Align:** an `align` for this card (the Align view opening or closing,
//! `POST /api/align`) starts or stops alignment on the device
//! ([`MevoAction`]). While it aligns with a session up, the card reads the
//! device camera's feed ([`feed`]) and puts each picture in its live slot
//! of the cameras' [`Frames`](flighthook_cameras::frames::Frames), which
//! `GET /api/cameras/{actor}/live` serves. A stop or the session's end stops
//! the feed and drops the slot. Each live request for the card is an Align
//! view watching ([`Frames::watch_live`](flighthook_cameras::frames::Frames::watch_live)):
//! when none has come for [`LIVE_WATCH`] since the later of the start and
//! the last request, the card sends the `align` stop itself, as the view's
//! Close does.

mod feed;

use std::time::Instant;

use flighthook::{ActorStatus, AssumedLaunch, Basis, FlightResult, Launch, MevoSection, Mode};
use flighthook_cameras::frames::LIVE_WATCH;
use flightrelay::{FrpBody, ShotFlight};
use ironsight::driver::convert::LAUNCH_ONLY_MIN_LAUNCH_DEG;
use ironsight::driver::{Mevo, MevoAction};
use tracing::info;

use crate::actors::driver::{DriverActor, HookCtx, Hooks, ShotSoFar};
use crate::actors::provenance::ShotSource;
use crate::bus::{BusMsg, LocalEvent};

/// The model named on the card's launch-only spin estimate.
pub const LAUNCH_ONLY_MODEL: &str = "flighthook launch-only spin";

/// The FlightScope card: the launch-only spin estimate and the Align
/// view's alignment and feed.
#[derive(Debug, Default)]
pub struct MevoHooks {
    /// The device camera's feed, while the card aligns.
    feed: Option<feed::Feed>,
    /// While the card aligns: whether an Align view still watches.
    watch: Option<Watch>,
}

/// Whether an Align view still watches an alignment.
#[derive(Debug, Default)]
struct Watch {
    /// When the alignment's watch began: the first check after its start.
    since: Option<Instant>,
}

impl Watch {
    /// Whether no view watches at `now`: [`LIVE_WATCH`] has passed since
    /// the watch began and no live request came within it (`viewed`).
    fn lapsed(&mut self, now: Instant, viewed: bool) -> bool {
        let since = *self.since.get_or_insert(now);
        !viewed && now.saturating_duration_since(since) >= LIVE_WATCH
    }
}

impl Hooks<Mevo> for MevoHooks {
    type Section = MevoSection;
    const SOURCE: Option<ShotSource> = Some(ShotSource::Mevo);
    const BATTERY: bool = true;

    fn before_finished(
        &mut self,
        shot: &ShotSoFar,
        ctx: &mut HookCtx<'_, MevoSection>,
    ) -> Vec<FrpBody> {
        estimate(shot, ctx.section).into_iter().collect()
    }

    fn action(msg: &BusMsg, card: &str) -> Option<MevoAction> {
        Some(if align(msg, card)? {
            MevoAction::StartAlignment
        } else {
            MevoAction::StopAlignment
        })
    }

    fn route(&mut self, msg: &BusMsg, ctx: &mut HookCtx<'_, MevoSection>) {
        let card = ctx.sender.actor_id();
        match align(msg, card) {
            Some(true) if ctx.status == ActorStatus::Connected => {
                self.watch = Some(Watch::default());
                if self.feed.is_none() {
                    self.feed = feed::Feed::start(card, ctx.section, &ctx.state.cameras);
                }
            }
            Some(false) => self.stop_feed(card, ctx),
            _ => {}
        }
    }

    fn session_ended(&mut self, ctx: &mut HookCtx<'_, MevoSection>) {
        self.stop_feed(ctx.sender.actor_id(), ctx);
    }

    fn tick(&mut self, now: Instant, ctx: &mut HookCtx<'_, MevoSection>) {
        let Some(watch) = &mut self.watch else {
            return;
        };
        let card = ctx.sender.actor_id();
        if watch.lapsed(now, ctx.state.cameras.frames.live_wanted(card, now)) {
            self.watch = None;
            info!(
                "{card}: no Align view for {} s, stopping alignment",
                LIVE_WATCH.as_secs()
            );
            ctx.sender.local(LocalEvent::Align {
                target: card.to_owned(),
                active: false,
            });
        }
    }
}

impl MevoHooks {
    /// Stop the feed, if it runs, and drop the card's live slot.
    fn stop_feed(&mut self, card: &str, ctx: &HookCtx<'_, MevoSection>) {
        self.watch = None;
        if self.feed.take().is_some() {
            ctx.state.cameras.frames.remove(card);
        }
    }
}

/// Whether `msg` asks the card `card` to start (`true`) or stop (`false`)
/// alignment; `None` when it is no `align` for it.
fn align(msg: &BusMsg, card: &str) -> Option<bool> {
    match msg.as_local() {
        Some((_, LocalEvent::Align { target, active })) if target == card => Some(*active),
        _ => None,
    }
}

/// The card's launch-only spin estimate for `shot`, as its own flight
/// result, when it applies.
fn estimate(shot: &ShotSoFar, section: &MevoSection) -> Option<FrpBody> {
    if shot.flight.is_some() {
        return None;
    }
    let rpm_per_mph = section.launch_only_spin_rpm_per_mph();
    let back = launch_only_spin(shot.launch.as_ref()?, rpm_per_mph, shot.mode)?;
    info!(
        "shot #{}: launch only, estimated backspin {back} rpm ({rpm_per_mph} rpm per mph)",
        shot.key.shot_number,
    );
    Some(
        ShotFlight {
            key: shot.key.clone(),
            flight: FlightResult {
                model: Some(LAUNCH_ONLY_MODEL.into()),
                assumed: Some(AssumedLaunch {
                    backspin_rpm: Some(back),
                    sidespin_rpm: Some(0),
                    ..AssumedLaunch::default()
                }),
                ..FlightResult::new(Basis::Modeled)
            },
        }
        .into(),
    )
}

/// The estimated backspin (rpm) for `launch`, a launch the device sent no
/// flight result for: `rpm_per_mph` times its ball speed in mph, rounded.
/// `None` (no estimate) when `rpm_per_mph` is not above 0, `mode` (the mode
/// at the trigger) is Putting, the launch has any spin, its launch angle is
/// under [`LAUNCH_ONLY_MIN_LAUNCH_DEG`] or unknown, or its speed is not
/// positive or the product is out of range for an rpm.
fn launch_only_spin(launch: &Launch, rpm_per_mph: f64, mode: Option<Mode>) -> Option<i32> {
    if rpm_per_mph <= 0.0 || mode == Some(Mode::Putting) {
        return None;
    }
    if launch.backspin_rpm.unwrap_or(0) != 0
        || launch.sidespin_rpm.unwrap_or(0) != 0
        || launch.total_spin_rpm.unwrap_or(0) != 0
    {
        return None;
    }
    if !launch
        .launch_elevation
        .is_some_and(|vla| vla >= LAUNCH_ONLY_MIN_LAUNCH_DEG)
    {
        return None;
    }
    let mph = launch.launch_speed?.as_mph();
    if !(mph.is_finite() && mph > 0.0) {
        return None;
    }
    let rpm = (rpm_per_mph * mph).round();
    if rpm > f64::from(i32::MAX) {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)] // 0 to i32::MAX, checked above
    Some(rpm as i32)
}

/// The FlightScope actor (`mevo.N`).
pub type MevoActor = DriverActor<Mevo, MevoHooks>;

#[cfg(test)]
mod tests;
