// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use radar::{arc, disc, node, pointer};
fn default_badge(x:f32,y:f32)->Div{
    disc(x,y,8.,TEAL).border(px(1.5)).border_color(rgb(BG)).child(icon(6.5,6.5,"\u{e735}",8.,ON_ACCENT))
}
pub(super) fn field<'a>(v: &'a serde_json::Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
pub(super) fn peer_status(peer: &serde_json::Value) -> std::borrow::Cow<'_, str> {
    let ask=&peer["ask"];
    if peer["confirmCancel"]==true { std::borrow::Cow::Owned(L::t("nearby.confirmCancel")) }
    else if !field(ask,"id").is_empty() {
        std::borrow::Cow::Borrowed(field(ask,if ask["receiving"]==true {"status"}else{"wants"}))
    }else{
        let status=field(peer,"status");
        std::borrow::Cow::Borrowed(if status.is_empty(){field(peer,"protocolLabel")}else{status})
    }
}

// Place side offers outside the central computer's 80px exclusion zone.
fn offer_span(w:f32, h:f32, x:f32, top:f32, height:f32, wide:bool) -> (f32,f32) {
    let mid = w * 0.5;
    let hub = super::radar::hub_y(h);
    let near_hub = top < hub + 54. && top + height > hub - 40.;
    let width = if wide { 224. } else { 140. };
    if !near_hub || mid < 180. {
        return ((x - width * 0.5).clamp(4., (w - width - 4.).max(4.)),width);
    }
    let width = width.min(mid - 47.);
    let left = if x >= mid - 6. {
        (x - width*0.5).max(mid + 40.).min(w - width - 7.)
    } else {
        (x - width*0.5).min(mid - 40. - width).max(7.)
    };
    (left,width)
}

#[cfg(test)]
#[::core::prelude::v1::test]
fn radar_request_clears_hub_and_panel_edges() {
    for x in [56.,108.,189.,275.,328.] {
        for wide in [false,true] {
            let (left,width) = offer_span(386.,376.,x,151.,94.,wide);
            assert!(left >= 7. && left + width <= 379.);
            assert!(left >= 233. || left + width <= 153.);
        }
    }
}

pub(super) fn transferring(p: &serde_json::Value) -> bool {
    let ask = &p["ask"];
    let incoming = !field(ask, "id").is_empty();
    (incoming && ask["receiving"] == true)
        || (p["busy"] == true && (incoming || p["state"] != "sent"))
}

impl Ui {
    pub fn nearby(
        &self,
        mut d: Div,
        w: f32,
        h: f32,
        r: f32,
        win: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let peers = &self.state.devices;
        let n = peers.len();
        if n == 0 {
            let (title, hint) = if self.live.is_none() && !self.demo {
                (L::t("demo.readOnly"), String::new())
            } else if self.state.version == 0 {
                (nekodrop_core::l10n::L::t("status.starting"), String::new())
            } else if self.state.online {
                (
                    nekodrop_core::l10n::L::t("radar.looking"),
                    nekodrop_core::l10n::L::t("radar.lookingHint"),
                )
            } else if self.state.options.iter().take(6).all(|x| !*x)
                && self.state.options.get(preferences::MTA_V1_OPTION) != Some(&true)
            {
                (
                    nekodrop_core::l10n::L::t("airdrop.off"),
                    L::t("radar.offProtocolHint"),
                )
            } else {
                (
                    L::t("radar.waitingService"),
                    L::t("radar.waitingServiceHint"),
                )
            };
            return d
                .child(strong(center(w / 2., h - 42., w, title, 13., INK)))
                .child(center(w / 2., h - 23., w, hint, 12., SUB));
        }
        let radar = self.mode == 0 && n <= 8;
        let grid = self.mode == 2;
        let mut list = div().relative().w(px(w)).h(px(if grid {
            n.div_ceil(2) as f32*156.-12.
        } else {
            n as f32*72.-12.
        }));
        let mut bubbles = vec![];
        for (i, p) in peers.iter().enumerate() {
            let id = field(p, "id");
            let ask = &p["ask"];
            let rid = field(ask, "id");
            let incoming = !rid.is_empty();
            let waiting = incoming && ask["receiving"] != true;
            let name = field(p, "name").to_owned();
            let glyph = match field(p, "deviceKind") {
                "laptop" => "\u{e7f8}",
                "desktop" => "\u{e7f4}",
                "tablet" => "\u{e70a}",
                _ => "\u{e8ea}",
            };
            let receiving = incoming && !waiting;
            let done = !incoming && p["state"] == "sent";
            let busy = p["busy"] == true;
            let unsupported = p["unsupported"] == true;
            let color = if done {
                GREEN
            } else if p["state"] == "failed" {
                skin::FAILED
            } else if p["state"] == "declined" {
                skin::DECLINED
            } else if waiting || p["state"] == "asking" {
                skin::ASKING
            } else if busy || incoming {
                skin::SENDING
            } else {
                SUB
            };
            let track = self.tracks.get(id);
            let animated = !self.still;
            let hover=track.map_or(0.,|p|p.highlight(!animated));
            let age = track.map_or(1., |t| t.born.elapsed().as_secs_f32());
            let offer = track.map_or(1., |t| t.offer.elapsed().as_secs_f32());
            let enter = if animated {
                motion::ease(age / 0.2)
            } else {
                1.
            };
            let fade = if animated {
                motion::ease(offer / 0.2)
            } else {
                1.
            };
            let progress = track.map_or(0., |t| t.value(receiving, !animated));
            let status=peer_status(p).into_owned();
            if animated
                && ((radar
                    && (waiting && offer < 2.4
                        || age < 0.2))
                    || track.is_some_and(motion::Peer::moving))
            {
                win.request_animation_frame()
            }
            if radar {
                let (dx, dy) = track.map_or_else(|| node(i, n, r), |t| t.position(r, self.still));
                let label_width=super::radar::caption_width(dx,dy,w,n,r);
                let (x, y) = (w / 2. + dx, super::radar::hub_y(h) + dy);
                let t = if done && animated {
                    track.map_or(1., |p| p.completed.elapsed().as_secs_f32())
                } else {
                    1.
                };
                let scale = (0.9 + 0.1 * enter)
                    * track.map_or(1., |p| p.grow(!animated))
                    * motion::peer_pop(t);
                let mut item = at(x - 56., y - 29., 112., 93.).opacity(
                    if (p["stale"] == true || unsupported) && !incoming && !busy {
                        if unsupported { 0.72 } else { 0.45 }
                    } else if animated {
                        (age / 0.2).min(1.)
                    } else {
                        1.
                    },
                );
                if hover>0. && !waiting {
                    item=item.child(disc(56.,29.,31.*scale,TINT).opacity(hover));
                }
                if waiting {
                    item = item.child(disc(
                        56.,
                        29.,
                        32.5 * if animated && offer<2.4 { motion::breathe(offer) } else { 0.94 },
                        0xe0eceb,
                    ))
                }
                item = item.child(
                    disc(56., 29., 25. * scale, 0xffffff)
                        .border(px(if p["state"] == "declined" { 2. } else { 1. }))
                        .border_color(rgb(if p["state"] == "declined" {
                            0x707070
                        } else {
                            0xd1d1d1
                        })),
                );
                if done {
                    let r = 25. * scale;
                    item = item.child(
                        at(56. - r, 29. - r, 2. * r, 2. * r)
                            .rounded_full()
                            .border(px(2.))
                            .border_color(rgb(GREEN))
                            .opacity(0.4 + 0.6 * (t / 0.16).min(1.)),
                    );
                    if t < 0.24 {
                        item = item.child(arc(56., 29., 22.5 * scale, 1.).opacity(1. - t / 0.24));
                    }
                    item = item.child(super::radar::check(scale, t));
                    if (0.08..0.78).contains(&t) {
                        item = item.child(super::radar::wave(56., 29., r, t - 0.08));
                    }
                }
                item = item
                    .child(icon(56., 29., glyph, 19. * scale, if unsupported { SUB } else { INK }).opacity(if done {
                        1. - (t / 0.12).min(1.)
                    } else {
                        1.
                    }))
                    .child(center(56., 67., label_width.min(124.), name, 12.5, INK).font_weight(FontWeight::MEDIUM));
                if !waiting {
                    item = item.child(numeric(center(56., 85., label_width, status, 11.5, color)))
                }
                if transferring(p) {
                    item = item.child(super::radar::ring(
                        56.,
                        29.,
                        22.5 * scale,
                        progress,
                        if animated { age } else { 0. },
                    ));
                }
                if p["isDefault"]==true {item=item.child(default_badge(56.+19.*scale,29.-19.*scale));}
                d = d.child(self.device(item, i, p, cx));
                if waiting {
                    let k = 0.93 + 0.07 * fade;
                    let alpha = if animated { (offer / 0.2).min(1.) } else { 1. };
                    let text = field(ask, "wants");
                    let wide = text.chars().count() > 11;
                    let bh = if !wide { 70. } else if n == 4 { 76. } else { 94. };
                    let below = y < bh + if self.page == Main { 55. } else { 35. };
                    let top = if below { y + 55. } else { y - 36. - bh };
                    let (left, bw) = offer_span(w, h, x, top, bh, wide);
                    // With a single sender, point sideways at the avatar instead
                    // of letting the tail float over an empty part of the orbit.
                    let bw = if n == 1 { bw.min((w - x - 46.).max(116.)) } else { bw };
                    let side = n == 1 && x + 39. + bw <= w - 5.;
                    let left = if side { x + 39. } else { left + bw * (1. - k) * 0.5 };
                    let top = if side {
                        // End above the sender's name, including long names.
                        (y + 24. - bh * k).max(8.)
                    } else if below { top } else { top + bh * (1. - k) };
                    let (bw, bh) = (bw * k, bh * k);
                    let tip = x.clamp(left + 15., left + bw - 15.);
                    let (surface, content) = motion::popup_alphas(alpha);
                    let mut bg = rgb(BG);
                    bg.a *= surface;
                    let mut frame = rgb(0x45958f);
                    frame.a *= surface;
                    let bubble = at(left, top, bw, bh)
                        .bg(bg)
                        .rounded(px(10. * k))
                        .border_1()
                        .border_color(frame)
                        .shadow(motion::popup_shadow(alpha))
                        .child(
                            div()
                                .relative()
                                .size_full()
                                .opacity(content)
                                .child(
                                    at(
                                        6. * k,
                                        if wide && n == 4 { 3. * k } else if wide { 8. * k } else { 12. * k },
                                        bw - 12. * k,
                                        bh - 42. * k,
                                    )
                                    .overflow_hidden()
                                    .text_center()
                                    .text_color(rgb(INK))
                                    .text_size(px(12. * k))
                                    .line_height(px(17. * k))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(text.to_string()),
                                )
                                .child(self.answer(
                                    i,
                                    rid,
                                    true,
                                    8. * k,
                                    bh - 38. * k,
                                    bw / 2. - 12. * k,
                                    k,
                                    cx,
                                ))
                                .child(self.answer(
                                    i,
                                    rid,
                                    false,
                                    bw / 2. + 2. * k,
                                    bh - 38. * k,
                                    bw / 2. - 12. * k,
                                    k,
                                    cx,
                                )),
                        );
                    bubbles.push(bubble);
                    let arrow = if side {
                        pointer(left, y.clamp(top + 15., top + bh - 15.), false, true)
                    } else {
                        pointer(tip, top + if below { 0. } else { bh }, !below, false)
                    };
                    bubbles.push(arrow.opacity(alpha));
                }
            } else {
                let (x, y, width, height) = if grid {
                    (
                        (i%2) as f32*(w+12.)/2.,
                        (i/2) as f32*156.,
                        (w-12.)/2.,
                        144.,
                    )
                } else {
                    (0.,i as f32*72.,w,60.)
                };
                let mut row = panel(x, y + 4.*(1.-enter), width, height, 8., if waiting { TINT } else { CARD })
                    .border_color(rgb(if waiting { TEAL } else { EDGE }))
                    .opacity(if unsupported && !incoming && !busy { 0.75 * enter } else { enter });
                if hover>0. && !waiting && !unsupported {
                    row=row.child(at(0.,0.,width-2.,height-2.).rounded(px(7.)).bg(rgb(TINT)).opacity(hover*0.6));
                }
                let a = if grid { width / 2. } else { 30. };
                row = row
                    .child(disc(a, 29., 18.*(0.9+0.1*enter), if unsupported { BG } else { TINT }))
                    .child(icon(a, 29., glyph, 15.*(0.9+0.1*enter), if unsupported { SUB } else { TEAL }));
                if grid {
                    if p["isDefault"]==true {row=row.child(default_badge(a+13.,16.));}
                    row = row
                        .child(strong(center(a, 62., width, name, 13., INK)))
                        .child(numeric(center(a, 82., width-8., status, 12., color)))
                } else {
                    let pinned=p["isDefault"]==true;
                    let mut title=at(60.,8.,width-184.,22.).flex().items_center().gap(px(5.)).overflow_hidden();
                    if pinned {title=title.child(div().font_family(icon_face()).child(label("\u{e735}",11.,TEAL)));}
                    title=title.child(label(name,13.,INK).font_weight(FontWeight::SEMIBOLD).truncate());
                    if pinned {title=title.child(div().flex_none().px(px(5.)).rounded(px(4.)).bg(rgb(TINT)).child(label(nekodrop_core::l10n::L::t("def.badge"),10.,TEAL)));}
                    row = row
                        .child(title)
                        .child(numeric(txt(
                            60.,
                            39.,
                            width - 184.,
                            if status.is_empty() {
                                field(p, "protocolLabel").into()
                            } else {
                                status
                            },
                            12.,
                            color,
                        )))
                }
                let by = if grid { 102. } else { 16. };
                let action_x = if grid { (width - 106.) / 2. } else { width - 118. };
                if waiting {
                    row = row
                        .child(self.answer(i, rid, true, action_x, by, 48., 1., cx))
                        .child(self.answer(i, rid, false, action_x + 56., by, 50., 1., cx))
                } else if receiving || busy {
                    row = row.child(
                        at(if grid { a - 48. } else { width - 110. }, by + 10., 96., 6.)
                            .bg(rgb(EDGE))
                            .rounded_full()
                            .child(at(0., 0., 96. * progress, 6.).rounded_full().bg(rgb(TEAL))),
                    )
                } else if done {
                    row = row.child(icon(if grid { a } else { width - 36. },
                        by + 12., "\u{e73e}", 15., GREEN))
                } else if !incoming && !unsupported {
                    row = row.child(button(
                        if grid { a - 32. } else { width - 75. }, by, 64., 26.,
                        nekodrop_core::l10n::L::t("dev.send"), false,
                    ))
                }
                if waiting || incoming {
                    list = list.child(row)
                } else {
                    list = list.child(self.device(row, i, p, cx))
                }
            }
        }
        if !radar {
            return d.child(
                at(0., 0., w, h)
                    .id("peers")
                    .track_scroll(&self.peers)
                    .overflow_y_scroll()
                    .child(list.on_scroll_wheel(cx.listener(Self::wheel_peer))),
            );
        }
        d.children(bubbles)
    }
}
