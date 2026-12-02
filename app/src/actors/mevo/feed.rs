//! The device camera's feed while a FlightScope card aligns: a thread reads
//! it with ironsight's [`FeedClient`] and puts each picture in the card's
//! live slot of the cameras' [`Frames`](flighthook_cameras::frames::Frames).
//!
//! The camera starts its stream once the device has taken the alignment
//! setup, so the thread connects again every [`RETRY`] until it reads one,
//! and again after the stream ends, until the card stops it.

use std::net::IpAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use flighthook::MevoSection;
use flighthook_cameras::Cameras;
use ironsight::feed::FeedClient;
use tracing::{debug, info, warn};

/// Longest wait for the camera to take the connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);

/// The wait before connecting again after a connect or the stream failed.
const RETRY: Duration = Duration::from_millis(500);

/// The wait between reads while no picture has arrived (the stream sends
/// 20 a second).
const POLL: Duration = Duration::from_millis(5);

/// A running feed; dropping it stops the thread.
#[derive(Debug)]
pub(super) struct Feed {
    stop: Arc<AtomicBool>,
}

impl Feed {
    /// Start reading the camera of the device the card `card` reaches
    /// (`section`'s address), its pictures going to `cameras`' live slot
    /// for `card`. `None`, logged, when the address is not valid or the
    /// thread does not start.
    pub(super) fn start(card: &str, section: &MevoSection, cameras: &Arc<Cameras>) -> Option<Self> {
        let ip = match section.driver.socket_addr() {
            Ok(addr) => addr.ip(),
            Err(e) => {
                warn!("{card}: no camera feed: {e}");
                return None;
            }
        };
        let stop = Arc::new(AtomicBool::new(false));
        let run = Run {
            card: card.to_owned(),
            ip,
            cameras: Arc::clone(cameras),
            stop: Arc::clone(&stop),
        };
        match std::thread::Builder::new()
            .name(format!("{card}-feed"))
            .spawn(move || run.run())
        {
            Ok(_) => Some(Self { stop }),
            Err(e) => {
                warn!("{card}: camera feed thread did not start: {e}");
                None
            }
        }
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// The feed's failures: the first of an alignment is logged at `warn`, so a
/// feed that never comes up shows in a normal log; the retries after it
/// at `debug`.
#[derive(Default)]
struct Failures {
    logged: bool,
}

impl Failures {
    fn log(&mut self, card: &str, error: &dyn std::fmt::Display) {
        if self.logged {
            debug!("{card}: camera feed: {error}");
        } else {
            self.logged = true;
            warn!("{card}: camera feed: {error}");
        }
    }
}

/// What the feed thread holds.
struct Run {
    card: String,
    ip: IpAddr,
    cameras: Arc<Cameras>,
    stop: Arc<AtomicBool>,
}

impl Run {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// Connect and read until stopped.
    fn run(self) {
        info!("{}: camera feed from {}", self.card, self.ip);
        let mut failures = Failures::default();
        while !self.stopped() {
            match FeedClient::connect(self.ip, CONNECT_TIMEOUT) {
                Ok(feed) => self.read(feed, &mut failures),
                Err(e) => failures.log(&self.card, &e),
            }
            if !self.stopped() {
                std::thread::sleep(RETRY);
            }
        }
        info!("{}: camera feed stopped", self.card);
    }

    /// Put each picture of `feed` in the live slot until it ends or the
    /// feed is stopped.
    fn read(&self, mut feed: FeedClient<std::net::TcpStream>, failures: &mut Failures) {
        while !self.stopped() {
            match feed.poll() {
                Ok(Some(jpeg)) => {
                    self.cameras.frames.set_live(
                        &self.card,
                        stance::clock::now_ns(),
                        Arc::from(jpeg),
                        None,
                    );
                }
                Ok(None) => std::thread::sleep(POLL),
                Err(e) => {
                    failures.log(&self.card, &e);
                    return;
                }
            }
        }
    }
}
