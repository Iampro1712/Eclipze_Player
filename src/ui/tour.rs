//! The welcome tour: on the first launch, a few cards walk through the parts of the
//! window that matter, each lighting up the part it's about. Skippable at any step, shown
//! once, and again from Settings › About.
//!
//! The parts mark where they were drawn this frame (`mark`); the tour, drawn last, reads
//! them back. A part not drawn this frame (now playing over it, say) leaves its card
//! centred, over the whole window dimmed.

use egui::{Align2, Margin, Rect, Sense, Stroke, pos2, vec2};

use super::{App, widgets};
use crate::theme::{self, icon};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Anchor {
    /// Home, Explore, Library and Listen together, together.
    Nav,
    Search,
    Account,
    /// The sidebar's list of playlists (or, signed out, its sign-in note).
    Playlists,
    Bar,
    /// Lyrics, queue, mini player and now playing, at the bar's right end.
    BarTools,
    Settings,
}

struct Step {
    anchor: Option<Anchor>,
    title: &'static str,
    body: &'static str,
}

fn steps() -> [Step; 9] {
    [
        Step { anchor: None, title: crate::tr!("tour-welcome-title"), body: crate::tr!("tour-welcome-body") },
        Step { anchor: Some(Anchor::Nav), title: crate::tr!("tour-nav-title"), body: crate::tr!("tour-nav-body") },
        Step { anchor: Some(Anchor::Search), title: crate::tr!("tour-search-title"), body: crate::tr!("tour-search-body") },
        Step { anchor: Some(Anchor::Account), title: crate::tr!("tour-account-title"), body: crate::tr!("tour-account-body") },
        Step { anchor: Some(Anchor::Playlists), title: crate::tr!("tour-playlists-title"), body: crate::tr!("tour-playlists-body") },
        Step { anchor: Some(Anchor::Bar), title: crate::tr!("tour-bar-title"), body: crate::tr!("tour-bar-body") },
        Step { anchor: Some(Anchor::BarTools), title: crate::tr!("tour-tools-title"), body: crate::tr!("tour-tools-body") },
        Step { anchor: Some(Anchor::Settings), title: crate::tr!("tour-settings-title"), body: crate::tr!("tour-settings-body") },
        Step { anchor: None, title: crate::tr!("tour-done-title"), body: crate::tr!("tour-done-body") },
    ]
}

fn anchor_id(a: Anchor) -> egui::Id {
    egui::Id::unique(("tour-anchor", a))
}

/// Where `a` was drawn this frame. Cheap: nothing is kept while no tour is showing.
pub fn mark(ctx: &egui::Context, a: Anchor, rect: Rect) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| {
        let id = anchor_id(a);
        // Parts drawn in several pieces (the nav's rows) add up.
        let rect = match d.get_temp::<(u64, Rect)>(id) {
            Some((f, r)) if f == frame => r.union(rect),
            _ => rect,
        };
        d.insert_temp(id, (frame, rect));
    });
}

fn marked(ctx: &egui::Context, a: Anchor) -> Option<Rect> {
    let frame = ctx.cumulative_frame_nr();
    ctx.data(|d| d.get_temp::<(u64, Rect)>(anchor_id(a))).filter(|(f, r)| *f == frame && r.is_positive()).map(|(_, r)| r)
}

fn finish(app: &mut App) {
    app.tour = None;
    app.tour_done = true;
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(step) = app.tour else { return };
    // Out of the way of what's already asking something, and of now playing, which
    // covers what the cards point at.
    if app.dialog.is_some() || app.notes_dialog.is_some() || app.np_open || app.fullscreen {
        return;
    }
    let steps = steps();
    let last = steps.len() - 1;
    let step = step.min(last);
    let s = &steps[step];
    let screen = ctx.content_rect();
    let now = ctx.input(|i| i.time);

    // Its keys, ahead of everything under it.
    let (mut next, mut back, mut skip) = ctx.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight),
            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
        )
    });

    let fade = theme::anim_bool(ctx, "tour-in", true, 0.3);
    let target = s.anchor.and_then(|a| marked(ctx, a)).map(|r| r.expand(6.0).intersect(screen.shrink(2.0)));
    // The light glides from part to part rather than jumping.
    let hole = target.map(|t| {
        let id = egui::Id::unique("tour-hole");
        let from = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap_or(t);
        let k = (ctx.input(|i| i.stable_dt) * 14.0).clamp(0.0, 1.0);
        let r = Rect::from_min_max(from.min + (t.min - from.min) * k, from.max + (t.max - from.max) * k);
        let settled = (r.min - t.min).length() + (r.max - t.max).length() < 0.5;
        let r = if settled { t } else { r };
        ctx.data_mut(|d| d.insert_temp(id, r));
        if !settled {
            ctx.request_repaint();
        }
        r
    });
    if hole.is_none() {
        ctx.data_mut(|d| d.remove::<Rect>(egui::Id::unique("tour-hole")));
    }

    // The dim over the window, with the part lit up through it. It takes every click,
    // so nothing under it can be pressed by mistake.
    let accent = app.accent_color();
    egui::Area::new(egui::Id::unique("tour-dim")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.allocate_rect(screen, Sense::click_and_drag());
        let p = ui.painter();
        let dim = theme::shade(0.7 * fade);
        match hole {
            Some(h) => {
                p.rect_filled(Rect::from_min_max(screen.min, pos2(screen.right(), h.top())), 0.0, dim);
                p.rect_filled(Rect::from_min_max(pos2(screen.left(), h.bottom()), screen.max), 0.0, dim);
                p.rect_filled(Rect::from_min_max(pos2(screen.left(), h.top()), pos2(h.left(), h.bottom())), 0.0, dim);
                p.rect_filled(Rect::from_min_max(pos2(h.right(), h.top()), pos2(screen.right(), h.bottom())), 0.0, dim);
                // A slow breath on the edge, so the eye finds it.
                let pulse = 0.55 + 0.45 * (now * 2.4).sin().abs() as f32;
                p.rect_stroke(h, 10.0, Stroke::new(2.0, theme::with_alpha(accent, fade * pulse)), egui::StrokeKind::Outside);
                ctx.request_repaint_after(std::time::Duration::from_millis(33));
            }
            None => {
                p.rect_filled(screen, 0.0, dim);
            }
        }
    });

    let card_w = 340.0_f32.min(screen.width() - 32.0);
    // Next to the part: beside it when there's room (the sidebar), else under it (the top
    // row) or over it (the player bar).
    let gap = 16.0;
    let (pos, pivot) = match hole {
        None => (screen.center(), Align2::CENTER_CENTER),
        Some(h) if h.right() + gap + card_w <= screen.right() - 16.0 => {
            let x = h.right() + gap;
            if h.center().y > screen.center().y {
                (pos2(x, h.bottom().min(screen.bottom() - 16.0)), Align2::LEFT_BOTTOM)
            } else {
                (pos2(x, h.top().max(screen.top() + 16.0)), Align2::LEFT_TOP)
            }
        }
        Some(h) => {
            let x = (h.center().x - card_w / 2.0).clamp(screen.left() + 16.0, (screen.right() - 16.0 - card_w).max(screen.left() + 16.0));
            if h.center().y < screen.center().y {
                (pos2(x, h.bottom() + gap), Align2::LEFT_TOP)
            } else {
                (pos2(x, h.top() - gap), Align2::LEFT_BOTTOM)
            }
        }
    };
    let card = egui::Area::new(egui::Id::unique("tour-card"))
        .order(egui::Order::Foreground)
        .pivot(pivot)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            ui.multiply_opacity(fade);
            let radius = crate::preset::active().app.menu_radius.unwrap_or(14.0).clamp(0.0, 32.0) as u8;
            super::notes::surface().corner_radius(radius).inner_margin(Margin { left: 22, right: 16, top: 16, bottom: 18 }).show(ui, |ui| {
                ui.set_width(card_w - 38.0);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        let over = if step == 0 || step == last {
                            "Eclipze".to_owned()
                        } else {
                            crate::tr!("tour-step", step = step as i64, count = (last - 1) as i64)
                        };
                        ui.label(egui::RichText::new(over.to_uppercase()).font(theme::semibold(11.5)).color(accent).extra_letter_spacing(1.0));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if step < last {
                            skip |= widgets::icon_button(ui, icon::X, 16.0, crate::tr!("tour-skip"), false).clicked();
                        }
                    });
                });
                ui.add_space(8.0);
                ui.add(egui::Label::new(egui::RichText::new(s.title).font(theme::bold(20.0)).color(theme::text())).wrap());
                ui.add_space(8.0);
                ui.add(egui::Label::new(egui::RichText::new(s.body).font(theme::regular(14.0)).color(theme::text_dim())).wrap());
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    // How far along: a dot per part shown, the current one long. Not on the
                    // welcome and the goodbye, which have their buttons' room to themselves.
                    if step > 0 && step < last {
                        let (dots, _) = ui.allocate_exact_size(vec2(10.0 * (last - 1) as f32 + 8.0, 22.0), Sense::hover());
                        let mut x = dots.left();
                        for i in 1..last {
                            let w = if i == step { 14.0 } else { 6.0 };
                            let r = Rect::from_min_size(pos2(x, dots.center().y - 3.0), vec2(w, 6.0));
                            let c = if i == step { accent } else if i < step { theme::with_alpha(accent, 0.45) } else { theme::glass(0.18) };
                            ui.painter().rect_filled(r, 3.0, c);
                            x += w + 4.0;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let label = match step {
                            0 => crate::tr!("tour-start"),
                            s if s == last => crate::tr!("tour-finish"),
                            _ => crate::tr!("tour-next"),
                        };
                        next |= widgets::pill(ui, label, None, true).clicked();
                        if step == 0 {
                            skip |= widgets::pill(ui, crate::tr!("tour-skip"), None, false).clicked();
                        } else if step < last {
                            back |= widgets::pill(ui, crate::tr!("tour-back"), None, false).clicked();
                        }
                    });
                });
            });
        });
    ctx.move_to_top(card.response.layer_id);

    if skip || (next && step == last) {
        finish(app);
    } else if next {
        app.tour = Some(step + 1);
    } else if back && step > 0 {
        app.tour = Some(step - 1);
    }
}
