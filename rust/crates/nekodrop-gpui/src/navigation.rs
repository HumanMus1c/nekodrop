// SPDX-License-Identifier: GPL-2.0-only
//! One native window. The editor is a separate entity so home, device
//! transfers and uncommitted form fields never overwrite one another.
use super::*;
use nekodrop_win_shell::chrome::{self, PixelRect};
use std::rc::Rc;

pub const WIFI: usize = 10;
pub const RAIL: f32 = 48.;
pub const HOME: f32 = 420. + RAIL;
pub const FULL: f32 = 728.;
const ITEMS: [(&str, &str); 10] = [
    ("nav.home", "\u{e80f}"),
    ("set.tab.general", "\u{e713}"),
    ("set.tab.network", "\u{e774}"),
    ("set.tab.appleid", "\u{e77b}"),
    ("set.tab.mta", "\u{e8ab}"),
    ("set.tab.plugins", "\u{e74c}"),
    ("set.tab.store", "\u{e719}"),
    ("set.tab.hardware", "\u{e7f4}"),
    ("set.tab.updates", "\u{e946}"),
    ("set.tab.mcp", "\u{e945}"),
];
pub fn title(i: usize) -> String {
    ITEMS.get(i+1).map(|v|L::t(v.0)).unwrap_or_default()
}

#[derive(Clone, Default)]
pub struct Nav {
    pub tab: Option<usize>,
    pub hidden: bool,
    editor: Option<Entity<Ui>>,
    wireless: Option<Entity<Ui>>,
    pub(super) parent: Option<WeakEntity<Ui>>,
    anchor: Option<PixelRect>,
    last: Option<PixelRect>,
    ticket: Option<Rc<()>>,
    strip_base: Option<f32>,
    pub client: Option<f32>,
    pages: Option<Pages>,
    leaving: Option<Entity<Ui>>,
    change: Option<(Instant, f32)>,
    hot: Option<usize>,
}

// Slide two fixed-width pages across the seam. Neither one is ever
// laid out at an intermediate width, even if a transition is reversed.
#[derive(Clone, Copy)]
struct Pages {
    home: f32,
    full: f32,
    right: bool,
}
impl Pages {
    fn progress(self, width: f32) -> f32 {
        ((width - self.home) / (self.full - self.home)).clamp(0., 1.)
    }
    fn positions(self, width: f32, rail: f32, hidden: bool) -> (f32, f32, f32) {
        let t = self.progress(width);
        let home = self.home - if hidden { 0. } else { RAIL };
        let settings = self.full
            - if hidden {
                0.
            } else {
                (self.full - forms::WIDTH).clamp(RAIL, 176.)
            };
        let viewport = width - rail;
        let (x, y) = if self.right {
            let seam = viewport - home * (1. - t);
            (seam, seam - settings)
        } else {
            let seam = viewport - settings * t;
            (seam - home, seam)
        };
        (home, x, y + (settings - forms::WIDTH).max(0.) * 0.5)
    }
}

// Expand away from the closest edge, keeping that edge stationary. Work
// coordinates, including negative monitor origins, are always physical pixels.
fn fit(work: PixelRect, anchor: PixelRect, scale: f32, width: f32) -> PixelRect {
    let pad = placement::tray_gap(scale);
    let w = ((width * scale).round() as i32).min((work.width() - pad * 2).max(1));
    let h = anchor.height().min((work.height() - pad * 2).max(1));
    let preferred = if work.right - anchor.right < anchor.left - work.left {
        anchor.right - w
    } else {
        anchor.left
    };
    let x = preferred.clamp(work.left + pad, (work.right - pad - w).max(work.left + pad));
    let y = anchor
        .top
        .clamp(work.top + pad, (work.bottom - pad - h).max(work.top + pad));
    PixelRect {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
impl Nav {
    pub fn from_settings(&mut self, full: PixelRect, scale: f32, edge: u32, demo: bool) {
        let width = ((placement::panel_size(demo, false, self.hidden).0 * scale).round() as i32)
            .min(full.width());
        let left = if edge == 0 {
            full.left
        } else {
            full.right - width
        };
        self.anchor = Some(PixelRect {
            left,
            right: left + width,
            ..full
        });
        self.last = Some(full);
    }
    // DWM paints acrylic outside a clipped HWND. Animate the real client
    // rectangle and synchronously present each new surface before yielding.
    fn resize(&mut self, w: &Window, wide: bool, demo: bool, still: bool, cx: &mut Context<Ui>) {
        placement::install_main(w, wide, demo, self.hidden);
        let hwnd = placement::handle(w);
        let Some(now) = chrome::client_rect(hwnd) else {
            return;
        };
        if self.last != Some(now) && self.ticket.as_ref().is_none_or(|t| Rc::weak_count(t) == 0) {
            self.anchor = Some(now)
        }
        let anchor = *self.anchor.get_or_insert(now);
        let width = placement::panel_size(demo, wide, self.hidden).0;
        let strip_only = self.tab.is_none() && !wide;
        self.strip_base = strip_only.then_some(width - if self.hidden { 0. } else { RAIL });
        let rect = fit(work_area(now), anchor, w.scale_factor(), width);
        self.last = Some(rect);
        self.leaving = None;
        self.pages = None;
        self.client = None;
        let scale = w.scale_factor();
        if !strip_only && !still && rect != now {
            let resolved = |wide| {
                fit(
                    work_area(now),
                    anchor,
                    scale,
                    placement::panel_size(demo, wide, self.hidden).0,
                )
                .width() as f32
                    / scale
            };
            let (home, full) = (resolved(false), resolved(true));
            if full > home + 1. {
                self.pages = Some(Pages {
                    home,
                    full,
                    right: rect.left != now.left && rect.right == now.right,
                });
                if !wide {
                    self.leaving = self.wireless.clone().or_else(|| self.editor.clone());
                }
            }
        }
        let ticket = Rc::new(());
        let cancel = Rc::downgrade(&ticket);
        self.ticket = Some(ticket);
        self.client = Some(now.width() as f32 / scale);
        let timer = cx.background_executor().clone();
        let weak = cx.weak_entity();
        let mut app = cx.to_async();
        cx.foreground_executor()
            .spawn(async move {
                if cancel.upgrade().is_none() {
                    return;
                }
                let backing = now.width().max(rect.width());
                let mut last = now;
                if chrome::client_rect(hwnd) == Some(now) {
                    // Prime the backing surface before exposing new pixels.
                    placement::surface_size(hwnd, backing, now.height());
                    placement::present(hwnd);
                    let start = Instant::now();
                    let duration = if strip_only {
                        0.24
                    } else if wide {
                        0.34
                    } else {
                        0.30
                    };
                    while last != rect {
                        if cancel.upgrade().is_none() {
                            return;
                        }
                        if chrome::client_rect(hwnd) != Some(last) {
                            break;
                        }
                        let t = if still {
                            1.
                        } else {
                            (start.elapsed().as_secs_f32() / duration).min(1.)
                        };
                        let next = interpolate(now, rect, t);
                        if next != last {
                            if weak
                                .update(&mut app, |ui, cx| {
                                    ui.nav.client = Some(next.width() as f32 / scale);
                                    cx.notify()
                                })
                                .is_err()
                            {
                                return;
                            }
                            placement::present(hwnd);
                            if !placement::reveal(hwnd, next) {
                                break;
                            }
                            last = next;
                        }
                        if t >= 1. {
                            break;
                        }
                        timer.timer(std::time::Duration::from_millis(1)).await;
                    }
                }
                if cancel.upgrade().is_none() {
                    return;
                }
                if let Some(actual) = chrome::client_rect(hwnd) {
                    if actual.width() != backing || actual.height() != now.height() {
                        placement::surface_size(hwnd, actual.width(), actual.height());
                    }
                    if weak
                        .update(&mut app, |ui, cx| {
                            ui.nav.client = None;
                            ui.nav.strip_base = None;
                            ui.nav.pages = None;
                            ui.nav.leaving = None;
                            cx.notify()
                        })
                        .is_ok()
                    {
                        placement::present(hwnd);
                    }
                }
            })
            .detach();
    }
}
fn interpolate(a: PixelRect, b: PixelRect, t: f32) -> PixelRect {
    let k = placement::bezier(t, (0.36, 0., 0.34, 1.));
    let mix = |x: i32, y: i32| x + ((y - x) as f32 * k).round() as i32;
    PixelRect {
        left: mix(a.left, b.left),
        right: mix(a.right, b.right),
        top: mix(a.top, b.top),
        bottom: mix(a.bottom, b.bottom),
    }
}
fn work_area(r: PixelRect) -> PixelRect {
    let mut p = chrome::cursor_position();
    p.x = r.left + r.width() / 2;
    p.y = r.top + r.height() / 2;
    chrome::dock_area_at(p)
}
impl Ui {
    pub(super) fn begin_wireless(&mut self, cx: &mut Context<Self>) {
        let mut pane = self.clone();
        pane.page = Wifi;
        pane.nav = Nav::default();
        pane.scroll = ScrollHandle::new();
        pane.glide = Default::default();
        pane.thumb_drag = None;
        pane.wlan = Default::default();
        pane.wlan.init(cx);
        self.nav.wireless = Some(cx.new(move |cx| {
            pane.watch(cx);
            pane
        }));
        self.nav.tab = Some(WIFI);
    }
    pub(super) fn begin_editor(&mut self, i: usize, cx: &mut Context<Self>) {
        preferences::reset_drafts();
        let mut editor = self.clone();
        editor.page = Settings;
        editor.nav = Nav {
            parent: Some(cx.weak_entity()),
            ..Default::default()
        };
        editor.tab = i;
        editor.scroll = ScrollHandle::new();
        editor.glide = Default::default();
        editor.thumb_drag = None;
        editor.prefs = Default::default();
        editor.edit.init(cx, editor.name.clone());
        editor.start = Instant::now();
        self.nav.editor = Some(cx.new(move |cx| {
            editor.profile_init(cx);
            editor.watch(cx);
            editor
        }));
        self.nav.tab = Some(i);
    }
    pub(super) fn preview_saved_geometry(&self, cx: &mut App) {
        if let (Some(parent), Some(font)) = (&self.nav.parent, &self.prefs.general.ui_font) {
            let _ = parent.update(cx, |s, _| s.state.ui_font.clone_from(font));
            if fonts::activate(font) { cx.refresh_windows(); }
        }
        if let (Some(parent), Some(radius)) = (&self.nav.parent, self.prefs.general.radius) {
            let _ = parent.update(cx, |s, _| s.state.card_radius = radius);
        }
    }
    pub(super) fn finish_editor(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(parent) = self.nav.parent.clone() else {
            return;
        };
        w.defer(cx, move |w, cx| {
            let _ = parent.update(cx, |s, cx| {
                s.navigate(None, w, cx);
                s.nav.editor = None;
                cx.notify();
            });
        });
    }
    pub(super) fn flush_editor(&self, cx: &mut App) {
        if let Some(ed) = &self.nav.editor {
            ed.update(cx, |s, cx| s.flush_fields(cx))
        }
    }
    pub(super) fn navigate(&mut self, to: Option<usize>, w: &mut Window, cx: &mut Context<Self>) {
        if self.nav.tab == to {
            return;
        }
        let old = self.nav.tab;
        if old.is_none() != to.is_none() {
            self.nav.resize(w, to.is_some(), self.demo, self.still, cx)
        }
        self.nav.change = (old.is_some() && to.is_some())
            .then(|| (Instant::now(), if to > old { 1. } else { -1. }));
        self.quick_popup = None;
        self.recv_popup = None;
        self.plugin_peer = None;
        self.thumb_drag = None;
        w.blur();
        if old == Some(WIFI) {
            self.nav.wireless = None;
        }
        if to == Some(WIFI) {
            self.flush_editor(cx);
            self.begin_wireless(cx);
        } else if let Some(i) = to {
            if let Some(editor) = &self.nav.editor {
                editor.update(cx, |s, cx| {
                    s.select_tab(i, cx);
                    cx.notify()
                });
            } else {
                self.begin_editor(i, cx)
            }
        } else if let Some(editor) = &self.nav.editor {
            editor.update(cx, |s, cx| {
                s.flush_fields(cx);
                s.prefs.general.recording = false;
                s.prefs.general.dragging_radius = None;
                s.language_open = None;
                s.thumb_drag = None;
            })
        }
        self.nav.tab = to;
        cx.notify()
    }
    pub(super) fn appearance_button(&self, root: Div, width: f32, cx: &mut Context<Self>) -> Div {
        let right = width - if skin::mac() { 6. } else { 42. };
        let (glyph, key, next) = match self.state.color_mode.as_str() {
            "dark" => ("\u{e708}", "nav.dark", "light"),
            "light" => ("\u{e706}", "nav.light", "system"),
            _ => ("\u{e7f4}", "set.accent.system", "dark"),
        };
        // Keep hover feedback inside this title bar. No deferred tooltip
        // entity can outlive the palette or panel it was hovering over.
        let room = right - 32. - if skin::mac() { 320. } else { 268. };
        let mode = L::t(key);
        let control = at(right - 32., 5., 32., 30.)
            .group("appearance")
            .when(room > 40., |d| {
                d.child(txt(-room, 15., room - 6., mode, 11., SUB)
                    .justify_end().opacity(0.)
                    .group_hover("appearance", |s| s.opacity(1.)))
            })
            .rounded(px(7.))
            .hover(|v| v.bg(rgb(TINT)))
            .child(icon(16., 15., glyph, 14., SUB));
        root.child(
            press(control, 94030, cx, move |s, _, cx| {
                s.quick_popup = None;
                s.recv_popup = None;
                s.plugin_peer = None;
                s.state.color_mode = next.into();
                skin::activate(&s.state);
                if s.live.is_some() {
                    s.dispatch(live::Action::Settings(
                        serde_json::json!({"ColorMode":next}),
                    ));
                }
                cx.refresh_windows();
            }),
        )
    }
    pub(super) fn workspace(
        &mut self,
        mut root: Div,
        width: f32,
        height: f32,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        if self.nav.tab.is_some_and(|i|i>=apps::FIRST&&self.state.apps.page(i).is_none()){self.race_nav=Some(false);}
        if let Some(show)=self.race_nav.take(){
            let me=cx.weak_entity();
            w.defer(cx,move|win,cx|{
                let _=me.update(cx,|s,cx|s.navigate(if show{s.state.apps.find(live::race::WORKER)}else{None},win,cx));
            });
        }
        let wide = self.nav.tab.is_some();
        let menu = at(if skin::mac() { 64. } else { 10. }, 5., 32., 30.)
            .rounded(px(7.))
            .hover(|d| d.bg(rgb(TINT)))
            .child(icon(16., 15., "\u{e700}", 14., SUB));
        root = root.child(press(menu, 94031, cx, |s, w, cx| {
            s.nav.hidden = !s.nav.hidden;
            s.nav.hot = None;
            s.quick_popup = None;
            s.recv_popup = None;
            placement::set_hidden(s.demo, s.nav.hidden);
            if s.nav.tab.is_none() {
                s.nav.resize(w, false, s.demo, s.still, cx);
            }
        }));
        let mut visible = motion::glide_to(
            w,
            cx,
            "rail-visibility",
            if self.nav.hidden { 0. } else { 1. },
            self.still,
            0.23,
        );
        // The actual native width is the clock for a rail-only reveal.
        // Growing the window and the rail by exactly the same amount keeps
        // the radar, staged files and history from stretching or rewrapping.
        if !wide
            && let Some(base) = self.nav.strip_base
            && self
                .nav
                .ticket
                .as_ref()
                .is_some_and(|ticket| Rc::weak_count(ticket) > 0)
        {
            visible = ((width - base) / RAIL).clamp(0., 1.);
        }
        let rail = if let Some(pages) = self.nav.pages {
            let end = (pages.full - forms::WIDTH).clamp(RAIL, 176.);
            RAIL + (end - RAIL) * pages.progress(width)
        } else if wide {
            (width - forms::WIDTH).clamp(RAIL, 176.)
        } else {
            48.
        };
        let item_w = (rail - 12.).max(36.);
        let reveal = motion::glide_to(
            w,
            cx,
            "rail-labels",
            if wide { 1. } else { 0. },
            self.still,
            0.19,
        );
        let text =
            ((rail - 80.) / 96.).clamp(0., 1.) * if self.nav.pages.is_some() { 1. } else { reveal };
        let show_mcp = self.demo || mcp::installed();
        let app_tabs: Vec<_> = self.state.apps.items().map(|(i,p)|(i+1,p.name.clone(),p.glyph())).collect();
        let rows = 10. + (show_mcp as u8 as f32) + app_tabs.len() as f32;
        let rail_height=height.max(88.+19.*rows);
        let step = ((height - 88.) / rows).clamp(19., 43.);
        let h = (step - 4.).clamp(18., 38.);
        let gap = ((height - 48. - rows * step) / 3.).clamp(0., 12.);
        let pos = |i: usize| {
            if i == 8 || i == WIFI + 1 {
                rail_height - 10. - if i == 8 { 2. } else { 1. } * step
            } else {
                50. + step * if i == 9 { 8. } else if i > WIFI+1 {8. + (show_mcp as u8 as f32) + app_tabs.iter().position(|t|t.0==i).unwrap_or(0) as f32} else { i as f32 }
                    + if i >= 5 {
                        2. * gap
                    } else if i > 0 {
                        gap
                    } else {
                        0.
                    }
            }
        };
        let current = self.nav.tab.map_or(0, |i| i + 1);
        let y = motion::glide_to(w, cx, "rail-active", pos(current), self.still, 0.22);
        let mut offset = 0.;
        if let Some((start, dir)) = self.nav.change {
            let t = (start.elapsed().as_secs_f32() / 0.24).min(1.);
            if t < 1. && !self.still {
                let eased = placement::bezier(t, (0.16, 1., 0.3, 1.));
                offset = dir * 10. * (1. - eased);
                w.request_animation_frame()
            } else {
                self.nav.change = None
            }
        }
        // Keep hit targets fixed while the active marker travels.
        let trailing = motion::glide_to(w, cx, "rail-tail", pos(current), self.still, 0.28);
        let length = (trailing - y).clamp(-12., 12.);
        let mut bar = div()
            .child(at(8., y, item_w, h).rounded(px(9.)).bg(rgb(TINT)))
            .child(
                at(8., y + h / 2. - 8. + length.min(0.), 3., 16. + length.abs())
                    .rounded_full()
                    .bg(rgb(TEAL)),
            );
        if gap >= 6. {
            for i in [1, 5, 8] {
                bar = bar
                    .child(at(16., pos(i) - gap / 2. - 3., (rail - 32.).max(24.), 1.).bg(rgb(EDGE)))
            }
        }
        let mut hint = None;
        for i in (0..ITEMS.len()).chain([WIFI+1]).chain(app_tabs.iter().map(|t|t.0)) {
            if i == 9 && !show_mcp {continue;}
            let (label, glyph) = if let Some((_,name,icon))=app_tabs.iter().find(|t|t.0==i){
                (name.clone(),*icon)
            } else if i == WIFI + 1 {
                (wireless::title(&self.state.wifi).to_owned(), "\u{e701}")
            } else {
                (L::t(ITEMS[i].0), ITEMS[i].1)
            };
            let sel = i == current;
            let hot = self.nav.hot == Some(i);
            let t = motion::slide(
                w,
                cx,
                ("nav-icon", i),
                if hot && !sel { 1. } else { 0. },
                self.still,
            );
            let lift = if self.still { 0. } else { t };
            let mut row = at(8., pos(i), item_w, h).rounded(px(9.)).overflow_hidden();
            // Crossfade the hover fill out smoothly as the sliding active pill arrives
            // instead of dropping it on the click frame before the pill gets here.
            let covered = (1. - (y - pos(i)).abs() / h.max(1.)).clamp(0., 1.);
            let hover_a = 0.68 * t * (1. - covered);
            if hover_a > 0.005 {
                row = row.child(
                    at(0., 0., item_w, h)
                        .rounded(px(9.))
                        .bg(rgb(PANEL))
                        .opacity(hover_a),
                )
            }
            row = row.child(icon(
                18.,
                h / 2. - 1.7 * lift,
                glyph,
                15.5 + lift * 1.5,
                if sel || hot { TEAL } else { SUB },
            ));
            if i == WIFI + 1 && !self.state.wifi["ssid"].as_str().unwrap_or("").is_empty() {
                row = row.child(radar::disc(25., h / 2. + 6., 3., GREEN))
            }
            if text > 0. {
                let sz = if pages::measure_text(cx, &label, 13., FontWeight::SEMIBOLD) > 110. {
                    12.
                } else {
                    13.
                };
                row = row.child(
                    txt(42., h / 2., rail - 65., label.clone(), sz, INK)
                        .when(sel, strong)
                        .opacity(text),
                );
            }
            // Paint the hint in this frame, like the appearance control. No
            // deferred tooltip entity or callback can outlive a collapsed rail.
            if hot && text < 0.1 && visible >= 0.99 && self.nav.pages.is_none() && t > 0.85 {
                let size = (pages::measure_text(cx, &label, 12., FontWeight::NORMAL) + 20.)
                    .clamp(44., (width - rail - 16.).clamp(44., 300.));
                hint = Some(
                    panel(rail + 5., pos(i) + (h - 28.) / 2., size, 28., 7., CARD)
                        .child(txt(9., 14., size - 18., label, 12., INK))
                        .opacity(((t - 0.85) / 0.15).min(1.)),
                );
            }
            let button = row
                .id(("control", 124000 + i))
                .cursor_pointer()
                .on_click(cx.listener(move |s, _, w, cx| {
                    s.navigate(i.checked_sub(1), w, cx);
                    cx.notify()
                }))
                .on_hover(cx.listener(move |s, on: &bool, _, cx| {
                if *on && s.nav.hot != Some(i) {
                    s.nav.hot = Some(i);
                } else if !*on && s.nav.hot == Some(i) {
                    s.nav.hot = None;
                } else {
                    return;
                }
                cx.notify()
            }));
            bar = bar.child(button);
        }
        // No enclosing frame: fade the rail seam out before the title and footer.
        let expansion = self
            .nav
            .pages
            .map_or(if wide { 1. } else { 0. }, |p| p.progress(width));
        let bottom = height - 56. * expansion;
        let dark = skin::style().dark;
        let mut wash = rgb(PANEL);
        wash.a = if dark { 0.36 } else { 0.46 };
        let radius = skin::card_radius(15.);
        let raw = rail;
        let rail = (raw * visible * w.scale_factor()).round() / w.scale_factor();
        let inset = rail + 4. * visible * expansion;
        let span = (width - inset).max(1.);
        let plane_h = (bottom - 40.).max(1.);
        let plane = at(inset, 40., span + radius + 2., plane_h)
            .rounded(px(radius))
            .bg(wash);
        if visible > 0. {
            root = root.child(plane.opacity(visible)).child(
                at(rail - raw, 40., raw + 4., height-40.)
                    .opacity(visible).id("app-rail").overflow_y_scroll()
                    .child(div().relative().w_full().h(px(rail_height-40.)).flex_shrink_0()
                        .child(at(0.,-40.,raw+4.,rail_height).child(bar))),
            );
        }

        // Two mirrored gradients meet on a physical pixel boundary at any DPI.
        let scale = w.scale_factor();
        let snap = |v: f32| (v * scale).round() / scale;
        let mid = snap(40. + plane_h / 2.);
        let mut ink = rgb(SUB);
        ink.a = if dark { 0.24 } else { 0.27 };
        ink.a *= visible;
        let mut clear = ink;
        clear.a = 0.;
        for (start, end, from, to) in [(40., mid, clear, ink), (mid, bottom, ink, clear)] {
            if visible > 0. && end > start {
                root = root.child(at(snap(inset), start, 1. / scale, end - start).bg(
                    linear_gradient(180., linear_color_stop(from, 0.), linear_color_stop(to, 1.)),
                ));
            }
        }
        if let Some(pages) = self.nav.pages
            && let Some(pane) = self
                .nav
                .leaving
                .clone()
                .or_else(|| self.nav.wireless.clone())
                .or_else(|| self.nav.editor.clone())
        {
            let (home, hx, sx) = pages.positions(width, rail, self.nav.hidden);
            let body = self.main_view(
                at(snap(hx), 0., home.max(420.), height),
                home.max(420.),
                height,
                w,
                cx,
            );
            let span = (width - rail).max(1.);
            return root.child(
                at(rail, 0., span, height)
                    .overflow_hidden()
                    .child(body)
                    .child(at(snap(sx), 0., forms::WIDTH, height).child(pane))
                    .child(at(0., 40., span, height - 40.).occlude()),
            );
        }
        let column = if wide {
            forms::WIDTH
        } else {
            (width - rail).max(420.)
        };
        let margin = ((width - rail - column) / 2.).max(0.);
        let view = at(margin, offset, column, height).flex_shrink_0();
        let content = if let Some(wifi) = self.nav.wireless.as_ref() {
            view.child(wifi.clone())
        } else if let Some(ed) = self.nav.editor.as_ref().filter(|_| wide) {
            view.child(ed.clone())
        } else {
            self.main_view(view, column, height, w, cx)
        };
        root.child(
            at(rail, 0., (width - rail).max(1.), height)
                .id("workspace")
                .overflow_x_scroll()
                .child(content),
        ).children(hint)
    }
}

#[cfg(test)]
mod tests {
    use super::fit;
    use nekodrop_win_shell::chrome::PixelRect;
    #[test]
    fn pages_keep_native_widths_and_share_one_seam() {
        for right in [true, false] {
            let pages = super::Pages {
                home: 468.,
                full: 728.,
                right,
            };
            for i in 0..=260 {
                let width = 468. + i as f32;
                let rail = 48. + 128. * pages.progress(width);
                let (home, x, y) = pages.positions(width, rail, false);
                assert_eq!(home, 420.);
                let (a, b, c) = if right {
                    (y, y + 552. - x, x + home)
                } else {
                    (x, x + home - y, y + 552.)
                };
                assert!(a <= 0.001 && b.abs() < 0.001 && c >= width - rail - 0.001);
            }
        }
    }
    #[test]
    fn anchored_motion_is_continuous_and_reversible() {
        let a = PixelRect {
            left: 1320,
            top: 130,
            right: 1905,
            bottom: 1005,
        };
        let b = PixelRect { left: 995, ..a };
        for (from, to) in [(a, b), (b, a)] {
            let mut prev = from;
            for i in 1..=60 {
                let next = super::interpolate(from, to, i as f32 / 60.);
                assert_eq!(next.right, a.right);
                assert_eq!(next.height(), a.height());
                assert!((next.left - prev.left).abs() < 20);
                assert!((next.left - prev.left) * (to.left - from.left) >= 0);
                prev = next;
            }
            assert_eq!(prev, to);
        }
    }
    #[test]
    fn expand_away_from_both_monitor_edges() {
        for scale in [1., 1.25, 1.5, 2.] {
            let work = PixelRect {
                left: -1920,
                top: -1080,
                right: 0,
                bottom: 0,
            };
            let pad = super::placement::tray_gap(scale);
            for right in [false, true] {
                let mut a = PixelRect {
                    left: work.left + pad,
                    top: -800,
                    right: work.left + pad + 420,
                    bottom: -100,
                };
                if right {
                    a.left = -pad - 420;
                    a.right = -pad;
                }
                for width in [420., 468., 728., 468., 420.] {
                    a = fit(work, a, scale, width);
                    assert_eq!(a.width(), (width * scale).round() as i32);
                    assert_eq!(
                        if right {
                            work.right - a.right
                        } else {
                            a.left - work.left
                        },
                        pad
                    );
                }
            }
        }
    }
    #[test]
    fn expand_inward_clamp_and_restore() {
        for scale in [1., 1.25, 1.5, 2.] {
            for x in [-1920, 0, 1920] {
                let work = PixelRect {
                    left: x,
                    top: -80,
                    right: x + 1600,
                    bottom: 920,
                };
                for left in [x + 18, x + 600, x + 1050] {
                    let a = PixelRect {
                        left,
                        top: 40,
                        right: left + (super::HOME * scale).round() as i32,
                        bottom: 900,
                    };
                    let home = fit(work, a, scale, super::HOME);
                    for width in [super::HOME, super::FULL, super::HOME] {
                        let b = fit(work, home, scale, width);
                        assert!(
                            b.left >= work.left
                                && b.right <= work.right
                                && b.top >= work.top
                                && b.bottom <= work.bottom
                        );
                        assert!(b.left <= home.left);
                        if home.left - work.left < work.right - home.right
                            && home.left + b.width()
                                <= work.right - super::placement::tray_gap(scale)
                        {
                            assert_eq!(b.left, home.left);
                        }
                        if home.right == work.right - super::placement::tray_gap(scale) {
                            assert_eq!(b.right, home.right);
                        }
                    }
                    assert_eq!(fit(work, home, scale, super::HOME), home);
                }
            }
        }
    }
}
