// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_core::{history::TransferRecord, media_and_folders::SendRules};
use nekodrop_core::l10n::L;

/// Fallback advance for a character that cannot be measured directly: CJK
/// glyphs are a full em, other glyphs roughly 0.55 em (spaces 0.3 em).
fn fallback_char_width(ch: char, size: f32) -> f32 {
    if ch == ' ' {
        size * 0.3
    } else if (ch as u32) >= 0x2E80 {
        size
    } else {
        size * 0.55
    }
}

/// Width of one line of UI text at `size`, measured at render time from the
/// app text system's real glyph advances in the resolved UI font. CJK text is
/// shaped through DirectWrite's system fallback, which `TextSystem::advance`
/// does not expose per character, so those codepoints use an em-width
/// estimate instead.
pub(super) fn measure_text(cx: &App, text: &str, size: f32, weight: FontWeight) -> f32 {
    let ts = cx.text_system();
    let mut font = font(ui_face());
    font.weight = weight;
    let font_id = ts.resolve_font(&font);
    text.chars()
        .map(|ch| {
            if (ch as u32) >= 0x2E80 {
                fallback_char_width(ch, size)
            } else {
                match ts.advance(font_id, px(size), ch) {
                    Ok(advance) if f32::from(advance.width) > 0. => f32::from(advance.width),
                    _ => fallback_char_width(ch, size),
                }
            }
        })
        .sum()
}

/// `Ui::field` takes a `&'static str` hint. Cache the localized hint per
/// (key, locale) so render loops do not leak a new string every frame.
pub(super) fn field_hint(key: &'static str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<(&'static str, &'static str), &'static str>>> =
        OnceLock::new();
    let locale = L::code();
    let mut cache = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(&text) = cache.get(&(key, locale)) {
        return text;
    }
    let text: &'static str = Box::leak(L::t(key).into_boxed_str());
    cache.insert((key, locale), text);
    text
}

// Geometry tokens for the history list. The list is a fixed-stride stack of
// absolutely positioned rows inside a fixed viewport; these values are the
// single source of truth for both rendering and the pure range math below.
pub(crate) const HISTORY_VIEWPORT_TOP: f32 = 100.;
pub(crate) const HISTORY_VIEWPORT_HEIGHT: f32 = 476.;
pub(crate) const HISTORY_VIEWPORT_WIDTH: f32 = 520.;
pub(crate) const HISTORY_ROW_STRIDE: f32 = 64.;
pub(crate) const HISTORY_ROW_TOP: f32 = 12.;
pub(crate) const HISTORY_ROW_WIDTH: f32 = 488.;
/// Top padding (12) plus bottom padding (8) around the last row.
pub(crate) const HISTORY_CONTENT_PAD: f32 = 20.;
pub(crate) const HISTORY_OVERSCAN: usize = 2;
pub(crate) const HISTORY_SCROLLBAR_X: f32 = 513.;
pub(crate) const HISTORY_SCROLLBAR_W: f32 = 5.;
pub(crate) const HISTORY_THUMB_MIN: f32 = 28.;

/// Absolute y of history row `index` relative to the scroll content.
pub(crate) fn history_row_y(index: usize) -> f32 {
    HISTORY_ROW_TOP + HISTORY_ROW_STRIDE * index as f32
}

/// Full scrollable content height for `count` rows. Kept identical to the
/// pre-virtualization formula (`20 + 64 * n`, still 20 for an empty list) so
/// scroll clamping, the scrollbar thumb and wheel behavior do not change.
pub(crate) fn history_content_height(count: usize) -> f32 {
    HISTORY_CONTENT_PAD + HISTORY_ROW_STRIDE * count as f32
}

/// Half-open range of history rows to build for a viewport scrolled down by
/// `scroll_offset` pixels. Negative offsets are treated as 0 and offsets past
/// the end of the scrollable range clamp to the maximum offset (the bottom of
/// the list); non-finite offsets are handled the same way.
///
/// The visible stride cells are `[floor(top / stride), ceil((top + H) / stride))`,
/// widened by `HISTORY_OVERSCAN` rows on each side and clamped to `count`.
/// An empty list yields `(0, 0)`; any non-empty list yields a non-empty range
/// with `start <= end <= count`. The renderer uses this exact function, so the
/// tests exercise the arithmetic used on screen.
pub(crate) fn history_visible_range(scroll_offset: f32, count: usize) -> (usize, usize) {
    if count == 0 {
        return (0, 0);
    }
    let max_offset = (history_content_height(count) - HISTORY_VIEWPORT_HEIGHT).max(0.);
    let top = if scroll_offset.is_finite() {
        scroll_offset.clamp(0., max_offset)
    } else if scroll_offset > 0. {
        // +inf: past the end, so the bottom window.
        max_offset
    } else {
        // -inf, NaN: top of the list.
        0.
    };
    let first = (top / HISTORY_ROW_STRIDE).floor() as usize;
    let last = ((top + HISTORY_VIEWPORT_HEIGHT) / HISTORY_ROW_STRIDE).ceil() as usize;
    let start = first.saturating_sub(HISTORY_OVERSCAN).min(count);
    let end = last
        .saturating_add(HISTORY_OVERSCAN)
        .min(count)
        .max(start);
    (start, end)
}

fn existing_items(record: &TransferRecord) -> Vec<String> {
    if record.is_link() && SendRules::is_sendable_url(&record.url) {
        return vec![record.url.clone()];
    }
    record
        .paths
        .iter()
        .filter(|p| std::path::Path::new(p).exists())
        .cloned()
        .collect()
}

fn history_actions(sent: bool, failed: bool, has_payload: bool) -> (bool, bool) {
    (!failed && has_payload, sent && has_payload)
}

/// Native display name for a locale code (same labels as the WPF LanguageBox).
fn language_name(code: &str) -> &str {
    match code {
        "zh" => "简体中文",
        "en" => "English",
        "zh-Hant" => "繁體中文",
        "fr" => "Français",
        "es" => "Español",
        "ko" => "한국어",
        "ja" => "日本語",
        "ru" => "Русский",
        "uk" => "Українська",
        other => other,
    }
}

/// `auto` plus every locale exposed by `nekodrop_core::l10n`.
fn locale_choices() -> Vec<(String, String)> {
    use nekodrop_core::l10n::{L, SUPPORTED_LOCALES};
    let mut v = vec![("auto".to_string(), L::t("lang.auto"))];
    for &(code, _) in SUPPORTED_LOCALES {
        v.push((code.to_string(), language_name(code).to_string()));
    }
    v
}

pub(super) fn language_label(code: &str) -> String {
    let choices = locale_choices();
    choices
        .iter()
        .find(|(c, _)| c == code)
        .map(|(_, n)| n.clone())
        .unwrap_or_else(|| choices[0].1.clone())
}

/// Height of the "running as administrator" hint card on the General page,
/// or 0 when the process is not elevated. Mirrors WPF `AdminHint`, which sits
/// at the top of PageGeneral and pushes every card below it down.
pub(crate) fn admin_hint_height() -> f32 {
    if !nekodrop_win_platform::uac::is_elevated() {
        return 0.;
    }
    let text = L::t("set.adminDrag");
    super::preferences::text_height(&text, 452., 12., 16.).max(18.) + 24.
}

#[derive(Clone, Copy)]
pub(super) struct ThumbDrag {
    origin: f32,
    travel: f32,
}
impl ThumbDrag {
    fn offset(self, y: f32, max: f32) -> f32 {
        ((y - self.origin) / self.travel.max(1.)).clamp(0., 1.) * max
    }
}

impl Ui {
    pub(super) fn scrollbar(&self, x: f32, width: f32, top: f32, height: f32, thumb: f32,
                 cx: &mut Context<Self>) -> Div {
        let max = f32::from(self.scroll.max_offset().height);
        if max <= 0. || height <= thumb { return div().absolute(); }
        let travel = height - thumb;
        let offset = (-f32::from(self.scroll.offset().y) / max).clamp(0., 1.) * travel;
        let color = if self.thumb_drag.is_some() { SUB } else { 0xd1d1d1 };
        // Widen the hit area inward without covering the adjacent buttons.
        at(x - 7., top, width + 9., height)
            .occlude()
            .cursor_pointer()
            .child(at(7., offset + 2., width - 1., thumb - 4.).rounded_full().bg(rgb(color)))
            .on_scroll_wheel(cx.listener(Self::wheel))
            .on_mouse_down(MouseButton::Left, cx.listener(move |ui, e: &MouseDownEvent, _, cx| {
                let y = f32::from(e.position.y);
                let within = y - top - offset;
                let grab = if within >= 0. && within <= thumb { within } else { thumb / 2. };
                let drag = ThumbDrag { origin: top + grab, travel };
                ui.glide = Default::default();
                #[cfg(windows)]
                touch::claim_drag();
                ui.thumb_drag = Some(drag);
                ui.scroll.set_offset(point(px(0.), px(-drag.offset(y, max))));
                cx.stop_propagation();
                cx.notify();
            }))
    }

    // Keep tracking when the cursor strays horizontally from the narrow thumb.
    pub(super) fn track_thumb(&self, root: Div, cx: &mut Context<Self>) -> Div {
        let Some(drag) = self.thumb_drag else { return root };
        let release = |ui: &mut Ui, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Ui>| {
            ui.thumb_drag = None;
            cx.stop_propagation();
            cx.notify();
        };
        root.child(div().absolute().inset_0().occlude()
            .on_mouse_move(cx.listener(move |ui, e: &MouseMoveEvent, _, cx| {
                if e.dragging() {
                    let max = f32::from(ui.scroll.max_offset().height);
                    ui.scroll.set_offset(point(px(0.), px(-drag.offset(f32::from(e.position.y), max))));
                } else {
                    ui.thumb_drag = None;
                }
                cx.stop_propagation();
                cx.notify();
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(release))
            .on_mouse_up_out(MouseButton::Left, cx.listener(release)))
    }

    fn history_payload(&self, id: &str) -> Option<&TransferRecord> {
        self.state.history.iter().find(|item| item.id == id)
    }
    fn missing_history_item(&mut self) {
        self.state.error = nekodrop_core::l10n::L::t("clip.missing");
    }
}

impl Ui {
    pub(super) fn row(
        &self,
        r: &Record,
        i: usize,
        y: f32,
        width: f32,
        full: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let h = if full {
            56.
        } else {
            44.
        };
        let c = if r.failed { RED } else { TEAL };
        let glyph = if r.failed {
            "\u{e946}"
        } else if r.link {
            "\u{e71b}"
        } else if r.sent {
            "\u{e724}"
        } else {
            "\u{e896}"
        };
        let has_payload = self
            .history_payload(&r.id)
            .map_or(self.demo || !r.path.is_empty(), |v| {
                v.is_link() || !v.paths.is_empty()
            });
        let (can_open, can_resend) = history_actions(r.sent, r.failed, has_payload);
        // The action strip is right-aligned; the text column stops short of its
        // leftmost control instead of running underneath it. Button widths
        // follow the localized label, keeping the legacy widths as minimums.
        let open_label = if r.link { L::t("hist.openLink") } else { L::t("main.open") };
        let open_min: f32 = if r.link { 66. } else { 44. };
        let open_w = open_min.max(measure_text(cx, &open_label, 12., FontWeight::NORMAL) + 12.);
        let resend_label = L::t("hist.resend");
        let resend_w = 44f32.max(measure_text(cx, &resend_label, 12., FontWeight::NORMAL) + 12.);
        let open_x = width
            - if full { 41. } else { 12. }
            - if r.sent && full { resend_w + 4. } else { 0. }
            - open_w;
        let strip_x = if can_open {
            open_x - 26.
        } else if full && can_resend {
            width - 41. - resend_w
        } else {
            width - 46.
        };
        let text_w = strip_x - 47.;
        let mut row = panel(16., y, width, h, 8., CARD).child(icon(
            if full { 19. } else { 17. },
            h / 2. - 1.,
            glyph,
            14.,
            c,
        ));
        if full {
            let id = r.id.clone();
            row = row
                .child(strong(txt(39., 19., text_w, r.name.clone(), 13., INK)))
                .child(numeric(txt(
                    39.,
                    38.,
                    text_w,
                    r.detail.clone(),
                    12.,
                    if r.failed { RED } else { SUB },
                )))
                .child(click(
                    at(width - 46., 8., 44., 40.)
                        .child(icon(22., 20., "\u{e711}", 8., SUB)),
                    3000 + i,
                    cx,
                    move |s, _, _| {
                        if s.demo {
                            s.records.retain(|r| r.id != id)
                        } else {
                            s.dispatch(live::Action::Delete(Some(id.clone())))
                        }
                    },
                ))
        } else {
            row = row.child(
                at(34., 0., (strip_x-40.).max(0.), h-2.)
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .child(label(r.peer.clone(), 12., INK).font_weight(FontWeight::MEDIUM).max_w(px(108.)).truncate().flex_none())
                    .child(label(format!(" · {}", r.name), 12., SUB).min_w_0().truncate())
                    .when(r.failed, |s| {
                        s.child(label(" · ", 12., SUB))
                            .child(label(L::t("main.incomplete"), 12., RED))
                    })
                    .when(self.demo && !r.failed, |s| {
                        s.child(label(" · 14:37", 12., SUB))
                    }),
            )
        }
        if can_open {
            let x = open_x;
            let copy_id = r.id.clone();
            let open_id = r.id.clone();
            row = row
                .child(click(
                    icon(x - 17., h / 2. - 1., "\u{e8c8}", 12., SUB),
                    1000 + i,
                    cx,
                    move |s, _, _| {
                        let Some(item) = s.history_payload(&copy_id) else {
                            s.missing_history_item();
                            return;
                        };
                        let paths = item
                            .paths
                            .iter()
                            .map(std::path::PathBuf::from)
                            .collect::<Vec<_>>();
                        let result = nekodrop_win_shell::clipboard::set_clipboard_dual(
                            &paths,
                            item.is_link().then_some(item.url.as_str()),
                            item.is_received(),
                        );
                        if !result.ok {
                            s.state.error = result.error;
                        }
                    },
                ))
                .child(click(
                    button(
                        x,
                        h / 2. - 14.,
                        open_w,
                        if full { 28. } else { 26. },
                        open_label.clone(),
                        false,
                    ),
                    2000 + i,
                    cx,
                    move |s, _, cx| {
                        let Some(item) = s.history_payload(&open_id) else {
                            s.missing_history_item();
                            return;
                        };
                        if item.is_link() && TransferHistory::is_web_url(&item.url) {
                            cx.open_url(&item.url);
                        } else if let Some(path) = item
                            .paths
                            .iter()
                            .map(std::path::Path::new)
                            .find(|p| p.exists())
                        {
                            if path.is_dir() {
                                let _ =
                                    std::process::Command::new("explorer.exe").arg(path).spawn();
                            } else {
                                cx.reveal_path(path);
                            }
                        } else {
                            s.missing_history_item();
                        }
                    },
                ));
        }
        if full && can_resend {
            let id = r.id.clone();
            row = row.child(click(
                button(width - 41. - resend_w, 13., resend_w, 28., resend_label, false),
                4000 + i,
                cx,
                move |s, _, cx| {
                    let files = s
                        .history_payload(&id)
                        .map(existing_items)
                        .unwrap_or_default();
                    if files.is_empty() {
                        s.missing_history_item();
                        return;
                    }
                    s.dispatch(live::Action::Clear);
                    s.stage_files(files);
                    s.open(Send, cx)
                },
            ));
        }
        row
    }
    pub(super) fn history(&self, mut d: Div, win:&mut Window, cx: &mut Context<Self>) -> Div {
        let labels=[L::t("hist.all"),L::t("hist.received"),L::t("hist.sent")];
        let widths=labels.each_ref().map(|t|forms::grid(measure_text(cx,t,12.,FontWeight::SEMIBOLD)+16.).clamp(48.,88.));
        let total=widths.iter().sum::<f32>()+8.;
        let target=20.+widths[..self.tab].iter().sum::<f32>();
        let x=motion::slide(win,cx,"history-x",target,self.still);
        let width=motion::slide(win,cx,"history-width",widths[self.tab],self.still);
        d=d.child(panel(16.,54.,total,32.,8.,CARD))
            .child(at(x,58.,width,24.).rounded(px(6.)).bg(rgb(TINT)))
            .child(self.field(28.+total,54.,476.-total,32.,field_hint("hist.search"),cx))
            .child(at(0.,99.,520.,1.).bg(rgb(EDGE)));
        let mut filter_x=20.;
        for (i,t) in labels.into_iter().enumerate(){
            let w=widths[i];
            d = d.child(click(
                at(filter_x, 58., w, 24.)
                    .rounded(px(6.))
                    .when(self.tab == i, |s| {
                        s.font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(center(
                        w / 2.,
                        12.,
                        w,
                        t,
                        12.,
                        if i == self.tab { TEAL } else { SUB },
                    )),
                30 + i,
                cx,
                move |s, _, _| s.tab = i,
            ));
            filter_x += w;
        }
        let query = self.edit.text.trim().to_lowercase();
        let rows = self
            .records
            .iter()
            .filter(|r| {
                query.is_empty()
                    || [&r.name, &r.peer, &r.path]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&query))
            })
            .filter(|r| self.tab == 0 || r.sent == (self.tab == 2))
            .collect::<Vec<_>>();
        let mut list = div()
            .relative()
            .w_full()
            .h(px(history_content_height(rows.len())));
        // Virtualize: only rows intersecting the 476 px viewport (plus
        // overscan) are built. Each row keeps its absolute index and y, and
        // the container keeps the full content height, so click ids, action
        // targets, scroll clamping and the scrollbar stay unchanged.
        let scroll_offset = (-f32::from(self.scroll.offset().y)).max(0.);
        let (first, last) = history_visible_range(scroll_offset, rows.len());
        for i in first..last {
            list = list.child(self.row(
                rows[i],
                i,
                history_row_y(i),
                HISTORY_ROW_WIDTH,
                true,
                cx,
            ))
        }
        let overflow = f32::from(self.scroll.max_offset().height);
        let thumb = (HISTORY_VIEWPORT_HEIGHT * HISTORY_VIEWPORT_HEIGHT
            / (HISTORY_VIEWPORT_HEIGHT + overflow))
            .max(HISTORY_THUMB_MIN);
        d.child(
            at(
                0.,
                HISTORY_VIEWPORT_TOP,
                HISTORY_VIEWPORT_WIDTH,
                HISTORY_VIEWPORT_HEIGHT,
            )
                .id("records")
                .track_scroll(&self.scroll)
                .overflow_y_scroll()
                .when(rows.is_empty(), |s| {
                    // HistoryWindow.xaml:53 EmptyText Margin="0,48,0,0";
                    // windows.css .nd-history-empty margin-top:48px.
                    s.child(center(260., 58., 480., L::t("hist.empty"), 12., SUB))
                })
                .child(list.on_scroll_wheel(cx.listener(Self::wheel))),
        )
        .child(self.scrollbar(HISTORY_SCROLLBAR_X, HISTORY_SCROLLBAR_W,
            HISTORY_VIEWPORT_TOP, HISTORY_VIEWPORT_HEIGHT, thumb, cx))
        .child(
            at(0., 576., 520., 44.)
                .bg(rgb(CARD))
                .border_t_1()
                .border_color(rgb(EDGE)),
        )
        .child(txt(
            16.,
            598.,
            400.,
            L::f("hist.count", &[&rows.len()]),
            12.,
            SUB,
        ))
        .when(!self.records.is_empty(), |d| {
            let clear_label = L::t("hist.clear");
            let clear_w = 65f32.max(measure_text(cx, &clear_label, 12., FontWeight::NORMAL) + 4.);
            d.child(click(
                txt(504. - clear_w, 598., clear_w, clear_label, 12., SUB),
                902,
                cx,
                |_s, w, cx| {
                    confirm::open(
                        cx,
                        w,
                        L::t("hist.clearAsk"),
                        L::t("hist.clear"),
                        |s, _cx| {
                            if s.demo {
                                s.records.clear()
                            } else {
                                s.dispatch(live::Action::Delete(None))
                            }
                        },
                    )
                },
            ))
        })
    }
    pub(super) fn select_tab(&mut self,i:usize,cx:&mut Context<Self>){
        self.flush_fields(cx);
        self.prefs.general.dragging_radius=None;
        self.prefs.shop.fields.open=None;
        self.prefs.hardware.open=None;
        self.prefs.network.picking=false;
        self.prefs.general.targets.open=false;
        self.prefs.general.recording=false;
        self.language_open=None;
        super::preferences::with_update_source(self, |d| d.open = false);
        if i==6 {self.fetch_cards()}
        if self.tab==8 || i==8 {self.prefs.message.clear();}
        self.tab=i;
        if i==5 && self.prefs.shop.catalog.is_null(){self.fetch(cx)}
        self.scroll=ScrollHandle::new();
        self.glide=Default::default();
        self.thumb_drag=None;
        self.start=Instant::now();
    }
    pub(super) fn settings(&self, mut d: Div, win:&mut Window, cx: &mut Context<Self>) -> Div {
        let size=win.viewport_size();
        let height=f32::from(size.height);
        let left=0.;
        let top=84.;
        let footer=height-56.;
        let viewport=(footer-top).max(1.);
        d=d.child(at(left+16.,top-32.,508.,32.).flex().items_center()
            .child(strong(label(self.state.apps.page(self.tab).map(|p|p.name.clone()).unwrap_or_else(||navigation::title(self.tab)),20.,INK))));
        if !self.state.themes.is_empty() {
            d = d.on_drop(cx.listener(|s, drop: &ExternalPaths, _, cx| {
                let paths = Self::paths(drop);
                if paths.len() == 1 {
                    let name = paths[0].to_ascii_lowercase();
                    if name.ends_with(".nekotheme") || name.ends_with(".nekotheme.json") {
                        cx.stop_propagation();
                        s.perform("theme_file", serde_json::json!({"path":paths[0]}), cx);
                    }
                }
            }));
        }
        let (cards,anchors)=if self.tab==0 {self.general_page(cx)}else{(self.section(win, cx),[0.;3])};
        let root=d;
        let mut d=at(left,0.,forms::WIDTH,height);
        let pending = self.tab == 4 && self.pending_modules().is_some();
        let cancel_label = if pending { L::t("store.discard") } else { L::t("set.cancel") };
        let save_label = if pending { L::t("store.apply") } else { L::t("set.save") };
        let save_w = 80f32.max(measure_text(cx, &save_label, 12., FontWeight::SEMIBOLD) + 14.);
        let cancel_w = 80f32.max(measure_text(cx, &cancel_label, 12., FontWeight::NORMAL) + 14.);
        let save_x = 536. - save_w;
        let cancel_x = save_x - 8. - cancel_w;
        let footer_msg_w = (cancel_x - 24.).max(120.);
        let overflow=f32::from(self.scroll.max_offset().height);
        let thumb=(viewport*viewport/(viewport+overflow)).max(28.);
        d = d.child(
            at(0., top, forms::WIDTH, viewport)
                .id("cards")
                .track_scroll(&self.scroll)
                .overflow_y_scroll()
                .child(cards.on_scroll_wheel(cx.listener(Self::wheel))),
        )
        .child(self.scrollbar(546., 5., top, viewport, thumb, cx));
        if self.tab == 8 || self.tab >= apps::FIRST {
            if self.tab >= apps::FIRST {
                d=self.app_footer(d,footer,cx);
            }else{
                let message=if self.prefs.message.is_empty(){ L::t("mcp.immediate") }else{ self.prefs.message.clone() };
                d=d.child(txt(16.,footer+28.,402.,message,12.,SUB));
            }
            return root.child(d
                .child(click(button(446.,footer+12.,90.,32.,L::t("mcp.done"),true),91207,cx,|s,w,cx|{
                    if let Some(parent)=s.nav.parent.clone(){
                        w.defer(cx,move|w,cx|{let _=parent.update(cx,|ui,cx|ui.navigate(None,w,cx));});
                    }
                })));
        }
        d=d
        .child(txt(16., footer+28., footer_msg_w, self.prefs.message.clone(), 12., SUB))
        .child(click(
            button(cancel_x, footer+12., cancel_w, 32., cancel_label, false),
            40,
            cx,
            |s, w, cx| {
                if s.tab == 4 && s.pending_modules().is_some() {
                    if !s.prefs.busy {
                        s.prefs.shop.pending = None;
                        s.prefs.message.clear();
                    }
                    return;
                }
                s.flush_fields(cx);
                s.finish_editor(w,cx)
            },
        ))
        .child(click(
            button(save_x, footer+12., save_w, 32., save_label, true),
            41,
            cx,
            |s, w, cx| {
                if s.tab == 4 && s.pending_modules().is_some() {
                    s.apply_modules(w, cx);
                    return;
                }
                if s.demo || s.live.is_some() && !s.options.is_empty() {
                    s.flush_fields(cx);
                    s.save(w, cx);
                }
            },
        ));
        if self.tab == 0 {
            if let Some(which) = self.language_open {
                d = self.language_overlay(d, which, anchors[which as usize]+top, height, cx);
            }
        }
        root.child(d)
    }

    /// 语言下拉面板：挂在设置窗口根节点上，避免被滚动视口裁剪，
    /// 同时保证它画在页脚和其它卡片之上。
    fn language_overlay(&self, d: Div, which: u8, anchor:f32, height:f32, cx: &mut Context<Self>) -> Div {
        let font_menu = which == 2;
        let choices = if font_menu { fonts::choices() } else { locale_choices() };
        let width = if font_menu { 264. } else { 160. };
        let scroll = f32::from(self.scroll.offset().y);
        let trigger_top = anchor+scroll;
        let h = (8.+choices.len() as f32*28.).min((height-56.).max(40.));
        let below=trigger_top+36.;
        let y=if below+h<=height-4. {below}else{(trigger_top-h-4.).max(44.)};
        let current = match which {
            0 => &self.language,
            1 => &self.sort_language,
            _ => self.prefs.general.ui_font.as_ref().unwrap_or(&self.state.ui_font),
        };
        let selected = choices.iter().position(|(c, _)| c == current).unwrap_or(0);
        let mut menu = panel(520. - width, y, width, h, 6., CARD)
            .shadow(motion::popup_shadow(1.))
            .occlude()
            .id(("settings-menu", which as usize))
            .overflow_y_scroll();
        for (i, (code, name)) in choices.into_iter().enumerate() {
            let sel = i == selected;
            let mut row = at(4., 4. + i as f32 * 28., width - 8., 28.).rounded(px(5.));
            if sel {
                row = row.bg(rgb(TINT));
            } else {
                row = row.hover(|s| s.bg(rgb(TINT)));
            }
            let id = 94600 + which as usize * 100 + i;
            let entry = press(row, id, cx, move |s, _, _| {
                if font_menu {
                    s.prefs.general.ui_font = Some(code.clone());
                } else if which == 0 {
                    s.language = code.clone();
                } else {
                    s.sort_language = code.clone();
                }
                s.language_open = None;
            });
            let text = txt(8., 14., width - 24., name, 12., if sel { TEAL } else { INK });
            let text = if sel { strong(text) } else { text };
            menu = menu.child(entry.child(text));
        }
        let scrim = at(0., 0., forms::WIDTH, height).occlude().on_mouse_down(
            MouseButton::Left,
            cx.listener(|s, _, _, cx| {
                s.language_open = None;
                cx.notify()
            }),
        );
        d.child(scrim).child(menu)
    }
}

// Render under the caller's stable control id. Each switch can reverse
// direction in place without keeping a timer alive after the thumb settles.
#[derive(IntoElement)]
struct Thumb { on:bool, still:bool }
impl RenderOnce for Thumb {
    fn render(self,w:&mut Window,cx:&mut App)->impl IntoElement{
        let t=motion::slide(w,cx,"switch-position",if self.on{1.}else{0.},self.still);
        at(3.+17.*t,3.,12.,12.).rounded_full()
            .bg(rgb(if self.on{ON_ACCENT}else{SUB}))
    }
}
pub(super) fn toggle(x:f32,y:f32,on:bool,still:bool)->Div{
    panel(x,y,38.,20.,10.,if on{TEAL}else{CARD})
        .border_color(rgb(if on{TEAL}else{EDGE}))
        .child(Thumb{on,still})
}

#[cfg(test)]
mod history_tests {
    use super::{
        HISTORY_OVERSCAN, HISTORY_ROW_STRIDE, HISTORY_ROW_TOP, HISTORY_VIEWPORT_HEIGHT,
        TransferRecord, existing_items, history_actions, history_content_height, history_row_y,
        history_visible_range,
    };

    #[test]
    fn failed_sent_record_can_retry_but_not_copy() {
        assert_eq!(history_actions(true, true, true), (false, true));
        assert_eq!(history_actions(false, true, true), (false, false));
        assert_eq!(history_actions(true, false, false), (false, false));
        assert_eq!(history_actions(false, false, true), (true, false));
    }

    #[test]
    fn retry_preserves_order_and_directories_after_missing_first_path() {
        let root = tempfile::tempdir().unwrap();
        let a = root.path().join("a.txt");
        std::fs::write(&a, b"test").unwrap();
        let mut record = TransferRecord::default();
        record.paths = vec![
            root.path().join("gone").display().to_string(),
            a.display().to_string(),
            root.path().display().to_string(),
        ];
        assert_eq!(existing_items(&record), record.paths[1..]);
        record.url = "https://example.org/".to_owned();
        assert_eq!(existing_items(&record), vec![record.url.clone()]);
    }

    // Approximate number of rows visible in one 476 px page (476 / 64 = 7.4375).
    const ONE_PAGE_ROWS: usize = 8;

    #[test]
    fn visible_range_at_top_of_long_list() {
        // 8 intersecting rows plus 2 overscan rows on the leading edge.
        assert_eq!(
            history_visible_range(0., 100),
            (0, ONE_PAGE_ROWS + HISTORY_OVERSCAN)
        );
        // Any sub-pixel offset still starts at row 0.
        assert_eq!(
            history_visible_range(0.5, 100),
            (0, ONE_PAGE_ROWS + HISTORY_OVERSCAN)
        );
        // Just before the first row boundary the ninth row starts intersecting
        // the viewport, so it (plus overscan) is included.
        assert_eq!(
            history_visible_range(HISTORY_ROW_STRIDE - 0.5, 100),
            (0, ONE_PAGE_ROWS + HISTORY_OVERSCAN + 1)
        );
    }

    #[test]
    fn visible_range_mid_scroll_adds_overscan_on_both_edges() {
        // Ten whole rows scrolled past the top: first visible = 10, last = 18.
        let offset = HISTORY_ROW_STRIDE * 10.;
        assert_eq!(history_visible_range(offset, 100), (8, 20));
        // Exact stride boundary: rows 10 through 17 intersect [640, 1116).
        assert_eq!(history_visible_range(640., 100), (8, 20));
        // Just before a boundary still keeps the previous row in range.
        assert_eq!(history_visible_range(639., 100), (7, 20));
    }

    #[test]
    fn visible_range_bottom_clamps_to_count() {
        let count = 50usize;
        let content_h = history_content_height(count);
        // Max scroll offset for this list (476 px viewport).
        let max_offset = content_h - HISTORY_VIEWPORT_HEIGHT;
        let (start, end) = history_visible_range(max_offset, count);
        assert_eq!(end, count);
        assert!(start < end);
        // The final row is inside the built range.
        assert!(start <= count - 1);
        // The thumb formula needs a positive overflow for this list.
        assert!(max_offset > 0.);
        // At the very bottom the leading overscan is still applied.
        assert_eq!((start, end), (40, 50));
    }

    #[test]
    fn visible_range_beyond_end_clamps_to_bottom_window() {
        let max_offset = history_content_height(50) - HISTORY_VIEWPORT_HEIGHT;
        let bottom = history_visible_range(max_offset, 50);
        assert_eq!(bottom, (40, 50));
        for offset in [
            max_offset + 1.,
            max_offset + HISTORY_VIEWPORT_HEIGHT,
            history_content_height(50),
            1_000_000.,
            f32::MAX,
            f32::INFINITY,
        ] {
            assert_eq!(history_visible_range(offset, 50), bottom, "offset={offset}");
        }
    }

    #[test]
    fn visible_range_empty_list_is_always_empty() {
        for offset in [0., 1., 640., 100_000., -50., f32::INFINITY, f32::NAN] {
            assert_eq!(history_visible_range(offset, 0), (0, 0));
        }
    }

    #[test]
    fn visible_range_count_smaller_than_one_page_includes_everything() {
        for count in 1..ONE_PAGE_ROWS {
            assert_eq!(history_visible_range(0., count), (0, count));
            // Scrolled slightly: no row can leave the overscan window.
            assert_eq!(history_visible_range(100., count), (0, count));
        }
        // Exactly one page of rows.
        assert_eq!(history_visible_range(0., ONE_PAGE_ROWS), (0, ONE_PAGE_ROWS));
        // A short list has no scrollable offset: any offset shows every row.
        assert_eq!(history_visible_range(10_000., 5), (0, 5));
        assert_eq!(history_visible_range(f32::INFINITY, 5), (0, 5));
    }

    #[test]
    fn visible_range_negative_offset_is_treated_as_top() {
        assert_eq!(history_visible_range(-1., 100), (0, 10));
        assert_eq!(history_visible_range(-100_000., 100), (0, 10));
        assert_eq!(history_visible_range(-0.0, 100), (0, 10));
        // NaN is treated as the top, never as a huge index.
        assert_eq!(history_visible_range(f32::NAN, 100), (0, 10));
    }

    #[test]
    fn visible_range_indexes_are_contiguous_unique_and_cover_visible_rows() {
        let count = 100usize;
        let max_offset = (history_content_height(count) - HISTORY_VIEWPORT_HEIGHT).max(0.);
        let mut offset = 0.;
        while offset <= max_offset + HISTORY_ROW_STRIDE {
            let (start, end) = history_visible_range(offset, count);
            // Contiguous and non-overlapping sequence when enumerated.
            let indexes: Vec<usize> = (start..end).collect();
            assert!(indexes.windows(2).all(|w| w[1] == w[0] + 1));
            // Every row intersecting the viewport must be present.
            if offset <= max_offset {
                let vis_first = (offset / HISTORY_ROW_STRIDE).floor() as usize;
                let vis_last = ((offset + HISTORY_VIEWPORT_HEIGHT) / HISTORY_ROW_STRIDE)
                    .ceil() as usize;
                let vis_last = vis_last.min(count);
                assert!(start <= vis_first, "offset={offset} start={start} vis={vis_first}");
                assert!(end >= vis_last, "offset={offset} end={end} vis={vis_last}");
                // And at most `overscan` extra rows are built on each side.
                assert!(start >= vis_first.saturating_sub(HISTORY_OVERSCAN));
                assert!(end <= vis_last.saturating_add(HISTORY_OVERSCAN).min(count));
            }
            offset += 7.;
        }
    }

    #[test]
    fn visible_range_is_monotonic_and_always_clamped() {
        for count in [0usize, 1, 2, 7, 8, 9, 10, 11, 50, 1000] {
            let mut prev = (0usize, 0usize);
            let mut offset = -128.;
            while offset < 200_000. {
                let (start, end) = history_visible_range(offset, count);
                assert!(start <= end, "count={count} offset={offset} -> ({start}, {end})");
                assert!(end <= count, "count={count} offset={offset} -> ({start}, {end})");
                if count > 0 {
                    // A non-empty list always builds at least one row, and the
                    // bottom window always reaches the final row.
                    assert!(start < end, "count={count} offset={offset} -> ({start}, {end})");
                    let max_offset = (history_content_height(count) - HISTORY_VIEWPORT_HEIGHT).max(0.);
                    if offset >= max_offset {
                        assert_eq!(end, count);
                    }
                }
                assert!(start >= prev.0 && end >= prev.1);
                offset += 13.;
                prev = (start, end);
            }
        }
    }

    #[test]
    fn row_y_uses_top_padding_and_stride() {
        assert_eq!(history_row_y(0), HISTORY_ROW_TOP);
        assert_eq!(history_row_y(1), HISTORY_ROW_TOP + HISTORY_ROW_STRIDE);
        assert_eq!(history_row_y(10), 652.);
        for i in 0..100usize {
            // Each row sits exactly one stride below its predecessor.
            assert_eq!(history_row_y(i + 1) - history_row_y(i), HISTORY_ROW_STRIDE);
        }
        // Rows never move when virtualization is introduced: absolute y.
        assert_eq!(history_row_y(0), 12.);
        assert_eq!(history_row_y(7), 460.);
        // The last row (56 px tall) must end inside the content height.
        for count in 1..80usize {
            let last_bottom = history_row_y(count - 1) + 56.;
            assert!(last_bottom <= history_content_height(count));
        }
    }

    #[test]
    fn content_height_matches_legacy_formula() {
        assert_eq!(history_content_height(0), 20.);
        assert_eq!(history_content_height(1), 84.);
        assert_eq!(history_content_height(7), 468.);
        assert_eq!(history_content_height(8), 532.);
        assert_eq!(history_content_height(10), 660.);
        assert_eq!(history_content_height(100), 6420.);
        // Overflow for one page of rows: the final row is still reachable.
        assert_eq!(
            history_content_height(ONE_PAGE_ROWS) - HISTORY_VIEWPORT_HEIGHT,
            56.
        );
    }
}

#[cfg(test)]
mod thumb_tests {
    use super::ThumbDrag;
    #[test]
    fn dragging_scroll_thumb_respects_grab_point_and_clamps_to_track() {
        let drag = ThumbDrag { origin: 105., travel: 300. };
        assert_eq!(drag.offset(0., 900.), 0.);
        assert_eq!(drag.offset(105., 900.), 0.);
        assert_eq!(drag.offset(255., 900.), 450.);
        assert_eq!(drag.offset(600., 900.), 900.);
    }
}
