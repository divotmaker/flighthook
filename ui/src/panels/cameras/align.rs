//! The Align view: a FlightScope card's device camera live, with a red line
//! down the center of the picture, for aiming the device. The card's Align
//! button opens it and starts alignment (`POST /api/align`); Close, or a
//! click outside it, stops alignment and closes it. It closes by itself when
//! the card's connection drops, or when the card's `phase` is no longer
//! `aligning` once [`PHASE_GRACE`] has passed since it opened (alignment
//! ended without it, e.g. after the page was hidden). The picture comes
//! through the card's live view ([`LiveView`], `GET /api/cameras/{actor}/live`)
//! like a camera's.

use super::*;
use crate::types::ActorStatus;

/// The share of the screen's width the view takes, at most.
const ALIGN_WIDTH_SHARE: f32 = 0.9;

/// The share of the screen's height the picture takes, at most.
const ALIGN_HEIGHT_SHARE: f32 = 0.75;

/// Height over width of the picture before the first frame.
const ALIGN_ASPECT: f32 = 0.75;

/// The center line's width (points).
const LINE_WIDTH: f32 = 2.0;

/// The center line's color.
const LINE_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 0, 0);

/// How long after the view opens the card's `phase` may still read other
/// than `aligning` (s).
pub(crate) const PHASE_GRACE: f64 = 3.0;

impl FlighthookApp {
    /// Open the Align view of FlightScope card `actor` and start alignment
    /// on its device.
    pub(crate) fn open_align(&mut self, ctx: &egui::Context, actor: &str) {
        #[cfg(not(test))]
        crate::net::post_align(ctx, actor, true);
        self.align = Some(actor.to_owned());
        self.align_opened = ctx.input(|i| i.time);
    }

    /// Close the Align view and stop alignment on its card's device.
    pub(crate) fn close_align(&mut self, ctx: &egui::Context) {
        if let Some(actor) = self.align.take() {
            #[cfg(not(test))]
            crate::net::post_align(ctx, &actor, false);
            #[cfg(test)]
            let _ = (ctx, actor);
        }
    }

    /// At `now` (egui time, s): close the Align view when its card is no
    /// longer connected, or, without another stop, when its `phase` is no
    /// longer `aligning` past [`PHASE_GRACE`] from the opening.
    pub(crate) fn sync_align(&mut self, ctx: &egui::Context, now: f64) {
        let Some(card) = self.align.as_ref().map(|actor| self.actors.get(actor)) else {
            return;
        };
        let connected = card.is_some_and(|a| a.status == ActorStatus::Connected);
        let aligning = card
            .and_then(|a| a.telemetry.get("phase"))
            .map(String::as_str)
            == Some("aligning");
        if !connected {
            self.close_align(ctx);
        } else if !aligning && now - self.align_opened >= PHASE_GRACE {
            self.align = None;
        }
    }

    /// The Align view, while one is open: the title and Close, then the
    /// picture with the center line, as large as the screen allows.
    pub(crate) fn render_align(&mut self, ctx: &egui::Context) {
        let Some(actor) = self.align.clone() else {
            return;
        };
        self.fetch_live_frames(ctx);
        let name = self
            .actors
            .get(&actor)
            .map(|a| a.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| actor.clone());
        let screen = ctx.content_rect().size();
        let view = self.live.get_mut(&actor);
        let texture = view.and_then(|v| v.texture(ctx, &actor).cloned());
        let aspect = texture
            .as_ref()
            .map(egui::TextureHandle::size_vec2)
            .filter(|s| s.x > 0.0)
            .map_or(ALIGN_ASPECT, |s| s.y / s.x);
        let width = (screen.x * ALIGN_WIDTH_SHARE).min(screen.y * ALIGN_HEIGHT_SHARE / aspect);
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::new("align"))
            .frame(theme::card().inner_margin(egui::Margin::same(16)))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Align · {name}"))
                            .size(17.0)
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let button = ui.button("Close");
                        devices::mark(ui, || "align:close".to_owned(), &button);
                        close |= button.clicked();
                    });
                });
                ui.add_space(8.0);
                let shown = match &texture {
                    Some(tex) => replay::picture(ui, tex, width, 0),
                    None => {
                        let (rect, response) = ui.allocate_exact_size(
                            egui::vec2(width, width * aspect),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(rect, 0.0, theme::SURFACE);
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Starting the camera…",
                            egui::FontId::proportional(14.0),
                            theme::TEXT_MUTED,
                        );
                        response
                    }
                };
                if texture.is_some() {
                    let rect = shown.rect;
                    ui.painter().vline(
                        rect.center().x,
                        rect.y_range(),
                        egui::Stroke::new(LINE_WIDTH, LINE_COLOR),
                    );
                }
                devices::mark(ui, || format!("align_picture:{actor}"), &shown);
            });
        if close || modal.should_close() {
            self.close_align(ctx);
        }
    }
}
