// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_core::{l10n::L, relay::Relay, settings::Settings as Config};
use serde_json::json;

pub fn has_battery() -> bool {
    static BATTERY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *BATTERY.get_or_init(|| {
        use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        // SAFETY: SYSTEM_POWER_STATUS contains only integer fields.
        let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        // SAFETY: the output buffer is a live SYSTEM_POWER_STATUS for this call.
        unsafe { GetSystemPowerStatus(&mut status) != 0 && status.BatteryFlag & 128 == 0 }
    })
}
pub fn relay_label(s: &Config) -> String {
    let rules = Relay::load(&s.relay_rules);
    let n = rules.len();
    if n == 0 {
        return String::new();
    }
    let valid = Relay::working(&rules, s).len();
    if valid < n {
        L::f("relay.rulesSome", &[&valid, &n])
    } else if n == 1 {
        format!("{} → {}", rules[0].from.name, rules[0].to.name)
    } else {
        L::f("relay.rulesCount", &[&n])
    }
}
fn auto_patch(enabled: bool) -> serde_json::Value {
    json!({"AutoAcceptMode":if enabled{"everyone"}else{"off"},"Ask":!enabled})
}
// GPUI receives raw service state, not the desktop projection's "air" field.
fn channel_tip(wifi: &serde_json::Value, demo: bool) -> String {
    if wifi["modeChanging"] == true {
        return L::t("mode.switching");
    }
    if let Some(note) = wifi["modeNotice"].as_str().filter(|v| !v.is_empty()) {
        return note.to_owned();
    }
    if !demo && (wifi.is_null() || wifi["radio"] == "service_stopped") {
        return L::t("status.noService");
    }
    if wifi["mode"] == "off" {
        return L::t("pill.off");
    }
    if demo || matches!(wifi["radio"].as_str(), Some("on" | "ready")) {
        return match wifi["channel"].as_u64().filter(|c| *c > 0) {
            Some(channel) => L::f("status.on", &[&channel]),
            None => L::t("pill.ready"),
        };
    }
    L::t("status.connecting")
}

impl Ui {
    pub fn quick_menu(&self, mut root: Div, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let open = self.quick_popup.is_some();
        let p = motion::glide_to(
            w,
            cx,
            "quick-popup",
            if open { 1. } else { 0. },
            self.still,
            if open { 0.21 } else { 0.15 },
        );
        if !open && p <= 0.005 {
            return root;
        }
        let (surface, content) = motion::popup_alphas(p);
        let allow = self.options.first() == Some(&true);
        let auto = self.state.auto_accept.as_str();
        let accept = matches!(auto, "contacts" | "everyone");
        let description = match auto {
            "everyone" => L::t("set.autoAccept.everyone"),
            "contacts" => L::t("set.autoAccept.contacts"),
            _ => L::t("set.autoAccept.off"),
        };
        let mut menu = div()
            .child(strong(txt(12., 22., 190., L::t("tray.receive"), 12., INK)))
            .child(click(
                pages::toggle(212., 12., allow,self.still),
                71101,
                cx,
                move |s, _, _| {
                    if s.demo {
                        s.options[0] = !allow
                    } else {
                        s.dispatch(live::Action::Settings(json!({"Discoverable":!allow})))
                    }
                },
            ))
            .child(strong(txt(12., 50., 190., L::t("set.autoAccept"), 12., INK)))
            .child(txt(12., 66., 190., description, 11., SUB))
            .child(click(
                pages::toggle(212., 48., accept,self.still),
                71102,
                cx,
                move |s, w, cx| {
                    if s.demo {
                        s.state.auto_accept = if accept { "off" } else { "everyone" }.into()
                    } else if accept {
                        s.dispatch(live::Action::Settings(auto_patch(!accept)))
                    } else {
                        confirm::open(
                            cx,
                            w,
                            L::t("recv.autoAcceptAsk"),
                            L::t("dialog.confirm"),
                            move |s, _cx| {
                                s.dispatch(live::Action::Settings(auto_patch(!accept)))
                            },
                        )
                    }
                },
            ));
        let mut y = 84.;
        if !self.state.relay_label.is_empty() {
            let on = self.state.relay_on;
            menu = menu
                .child(strong(txt(12., 92., 190., L::t("tray.mtaRelay"), 12., INK)))
                .child(txt(
                    12.,
                    108.,
                    190.,
                    self.state.relay_label.clone(),
                    11.,
                    SUB,
                ))
                .child(click(
                    pages::toggle(212., 90., on,self.still),
                    71103,
                    cx,
                    move |s, _, _| s.dispatch(live::Action::Settings(json!({"RelayOn":!on}))),
                ));
            y += 42.;
        }
        menu = menu.child(at(12., y, 238., 1.).bg(rgb(EDGE))).child(txt(
            12.,
            y + 16.,
            230.,
            L::t("tray.mode"),
            11.,
            SUB,
        ));
        y += 28.;
        let wifi = &self.state.wifi;
        let lan_only = !self.demo && std::env::current_exe().ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join("lan-share-only").is_file()))
            .unwrap_or(false);
        if lan_only {
            menu = menu.child(txt(16., y + 20., 226., "Intel AC 3165 · LAN only".to_string(), 12., INK))
                .child(txt(16., y + 48., 226., "AirDrop unavailable".to_string(), 12., SUB));
            y += 96.;
        } else {
        let mode = wifi["mode"]
            .as_str()
            .unwrap_or(if self.demo { "concurrent" } else { "off" });
        for (i, (key, label)) in [
            ("concurrent", L::t("mode.concurrent")),
            ("ondemand", L::t("mode.ondemand")),
            ("off", L::t("mode.off")),
        ]
        .into_iter()
        .enumerate()
        {
            let on = key == mode;
            let mut row = at(12., y, 238., 32.).rounded(px(6.)).child(
                at(8., 10., 12., 12.)
                    .rounded_full()
                    .border(px(1.5))
                    .border_color(rgb(if on { TEAL } else { SUB })),
            );
            let text = txt(28., 16., 208., label, 12., if on { TEAL } else { INK });
            row = if on {
                row.child(radar::disc(14., 16., 3., TEAL))
                    .child(strong(text))
            } else {
                row.child(text)
            };
            menu = menu.child(press(row.hover(|s|s.bg(rgb(TINT))), 71110 + i, cx, move |s, _, _| {
                if s.demo {
                    s.state.wifi["mode"] = json!(key)
                } else {
                    s.dispatch(live::Action::Service(json!({"do":"mode","mode":key})))
                }
            }));
            y += 32.;
        }
        }
        let status = if lan_only { format!("LAN · {}", L::t("mx.tag")) } else { channel_tip(wifi, self.demo) };
        menu = menu
            .child(at(12., y + 8., 238., 1.).bg(rgb(EDGE)))
            .child(
                at(12., y + 17., 124., 32.)
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .text_color(rgb(SUB))
                    .overflow_hidden()
                    .child(status),
            )
            .child(click(
                txt(142., y + 24., 122., L::t("tray.report"), 11., TEAL),
                71120,
                cx,
                |s, _, _| {
                    s.quick_popup = None;
                    s.dispatch(live::Action::Report)
                },
            ));
        if open {
            root = root.child(div().absolute().size_full().occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.quick_popup = None;
                    cx.notify()
                }),
            ));
        }
        let full_h = y + 54.;
        let cur_h = full_h * (0.92 + 0.08 * p);
        let mut bg = rgb(BG);
        bg.a *= surface;
        let mut edge = rgb(EDGE);
        edge.a *= surface;
        root.child(
            at(
                if skin::mac() { 188. } else { 134. },
                44. - 8. * (1. - p),
                264.,
                cur_h,
            )
            .bg(bg)
            .rounded(px(12.))
            .border_1()
            .border_color(edge)
            .overflow_hidden()
            .shadow(motion::popup_shadow(p))
            .when(open, |d| d.occlude())
            .child(menu.opacity(content)),
        )
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn channel_tip_uses_service_frames_and_never_invents_a_channel() {
        use super::channel_tip;
        use nekodrop_core::l10n::L;
        use serde_json::json;
        L::use_lang("zh");
        let mut frame = json!({"radio":"on","mode":"concurrent","channel":149});
        assert_eq!(channel_tip(&frame, false), "AirDrop 已开启 · 信道 149");
        frame["channel"] = json!(0);
        assert_eq!(channel_tip(&frame, false), "已就绪");
        frame["mode"] = json!("off");
        assert_eq!(channel_tip(&frame, false), "已暂停");
        assert_eq!(channel_tip(&frame, true), "已暂停");
        frame["modeChanging"] = json!(true);
        assert_eq!(channel_tip(&frame, false), "正在切换…");
        assert_eq!(channel_tip(&json!(null), false), "服务未运行");
    }

    #[test]
    fn auto_accept_legacy_switch_stays_consistent() {
        for enabled in [true, false] {
            let p = super::auto_patch(enabled);
            assert_eq!(p["Ask"], !enabled);
            assert_eq!(p["AutoAcceptMode"] == "everyone", enabled)
        }
    }
}
