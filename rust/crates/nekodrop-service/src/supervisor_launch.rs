// SPDX-License-Identifier: GPL-2.0-only
use super::*;
impl SupervisorInner {
    pub(super) fn relaunch(&mut self) {
        if self.rt.wanted
            && !self.rt.retained
            && !self.rt.stopping
            && self.effective_mode() != NetMode::Off
        {
            self.queue(Work::Launch(self.channel()))
        }
    }
    pub(super) fn unsupported(&mut self, ssid: String, reason: String) {
        self.config.unsupported_networks.insert(
            ssid,
            crate::config::UnsupportedNetwork {
                reason: reason.clone(),
                seen_utc: utc(now_ms()),
            },
        );
        self.note(format!(
            "Wi-Fi: this network cannot be joined beside AirDrop ({reason}); AirDrop runs on demand"
        ));
        self.concurrent_fallback = reason;
        self.stop()
    }
}
impl Supervisor {
    pub(super) fn launch(&self, epoch: u64, requested: i32, now: Instant) -> Result<()> {
        self.wait_restore();
        let (old, traits) = {
            let mut s = self.lock();
            if s.rt.epoch != epoch {
                return Ok(());
            }
            s.state = RadioState::Starting;
            s.detail.clear();
            s.rt.generation += 1;
            s.rt.station = false;
            s.rt.retained = false;
            s.awdl_attached = false;
            s.scanning = false;
            s.rt.rows.clear();
            s.rt.joined = None;
            s.wifi.clear();
            s.rt.confirmed = false;
            s.rt.probe = None;
            s.rt.passive = None;
            s.rt.awdl_data = None;
            s.rt.unicast = None;
            s.rt.unhandled_at = None;
            s.rt.unhandled_count = 0;
            (s.rt.card.clone(), s.traits())
        };
        self.publish();
        if !self.hw.stop(traits, false) && traits.finish_scan_before_stop {
            // hand_back stops again, finds no radio left, and must still know (#474).
            let mut s = self.lock();
            s.rt.unclean = true;
            s.rt.hold = true;
            return Err("unclean station radio shutdown".into());
        }
        let fresh = old.is_none();
        let c = match old.or_else(|| self.hw.find(None)) {
            Some(c) => c,
            None => {
                // A power cycle while taken leaves a Realtek USB adapter in
                // driver-CD mode with no vendor driver to switch it; eject it
                // back to the Wi-Fi function before giving up.
                if !card::switch_realtek_cd_mode() {
                    return Err("no supported Wi-Fi card".into());
                }
                self.hw.find(None).ok_or("no supported Wi-Fi card")?
            }
        };
        let concurrent = {
            let mut s = self.lock();
            if s.rt.epoch != epoch {
                return Ok(());
            }
            s.card(&c);

            s.effective_mode() == NetMode::Concurrent
        };
        let native = fresh && !card::bound_to_proxy(&c);
        if native {
            let data = self.hw.native(&c);
            let wired = data.current.is_none() && self.hw.wired();
            {
                let mut s = self.lock();
                if s.rt.epoch != epoch {
                    return Ok(());
                }
                if !c.inf_path.is_empty() {
                    s.config.vendor_inf = c.inf_path.clone()
                }
                if let Some(mac) = data.mac {
                    s.config.windows_mac = mac;
                    s.config.windows_mac_card = c.instance_id.clone()
                }
                s.rt.radio_before = if concurrent { None } else { data.radio };
                // Not connected now (a wake right after a hand-back): keep the last one.
                if let Some(net) = &data.current {
                    s.rt.windows_ssid = net.ssid.clone()
                }
                if concurrent {
                    s.rt.known.import_profiles(data.saved);
                    if data.current_denied {
                        s.note("Wi-Fi: Windows denied access to the current network (5); enable Location services in Settings > Privacy & security > Location");
                    }
                    if wired {
                        s.note("Wi-Fi: a wired connection is up; not joining a saved network on its own");
                    } else if !s.rt.user_off && !s.rt.manual {
                        if let Some(net) = data.current {
                            let expired = utc(now_ms() - 604800000);
                            s.config
                                .unsupported_networks
                                .retain(|_, v| v.seen_utc > expired);
                            if let Some(reason) =
                                s.config.unsupported_networks.get(&net.ssid).map(|b| b.reason.clone())
                            {
                                s.note(format!(
                                    "Wi-Fi: this network is remembered as unsupported ({reason}); AirDrop runs on demand"
                                ));
                                s.concurrent_fallback = reason;
                                s.stop();
                                return Ok(());
                            }
                            let bad = crate::wlan::unjoinable(&net).map(str::to_owned);
                            if let Some(reason) = bad {
                                s.unsupported(net.ssid, reason);
                                self.save(&s);
                                return Ok(());
                            }
                            s.rt.known.remember(
                                &net.ssid,
                                net.passphrase.clone(),
                                net.psk_hex.clone(),
                                net.open,
                                None,
                                true,
                                None,
                            );
                            if !s.caps.station_on_24ghz && net.channel <= 14 {
                                s.note(format!(
                                    "Wi-Fi: Windows is on 2.4 GHz (channel {}); scanning for a 5 GHz AP",
                                    net.channel
                                ));
                                s.rt.pending_join = Some(json!({"ssid":net.ssid,"inherited":true}));
                                s.rt.pending_scan = Some(net.ssid)
                            } else {
                                s.rt.net = Some(net)
                            }
                        } else if s
                            .rt
                            .known
                            .all()
                            .iter()
                            .any(|k| k.auto_connect && k.has_key())
                        {
                            s.note("Wi-Fi: no current network available; scanning saved networks");
                            s.rt.pending_scan = Some(String::new())
                        } else {
                            s.note("Wi-Fi: no current network available; AirDrop runs without it");
                        }
                    }
                }
                self.save(&s)
            }
            self.hw.backup(&c)?;
        }
        let (net, cfg, gen) = {
            let mut s = self.lock();
            if s.rt.epoch != epoch {
                return Ok(());
            }
            s.rt.card = Some(c.clone());
            s.rt.vendor_returned = false;
            let n = if concurrent && !s.rt.user_off {
                s.rt.net.clone()
            } else {
                None
            };
            s.ssid = n.as_ref().map(|n| n.ssid.clone()).unwrap_or_default();
            (n, s.launch_config(), s.rt.generation)
        };
        let tap = net.as_ref().and_then(|_| self.hw.tap());
        if self.lock().rt.epoch != epoch {
            return Ok(());
        }
        if let Err(e) = self.hw.ensure_firmware(&c) {
            self.log(&format!("firmware check failed: {e}"));
            return Err(e);
        }
        if !(self.lock().rt.proxy_ready || (c.started && card::taken_by_our_proxy(&c))) {
            let inf = c.inf_path.rsplit(['\\', '/']).next().unwrap_or_default();
            self.log(&format!("taking the card from {inf}"));
            if let Err(e) = self.hw.bind_proxy(&c) {
                self.log(&format!("taking the card failed: {e}"));
                let mut s = self.lock();
                if s.rt.epoch == epoch {
                    s.rt.hold = true
                }
                return Err(e);
            }
        }
        self.lock().rt.proxy_ready = true;
        if self.lock().rt.epoch != epoch {
            return Ok(());
        }
        let id = tap.as_ref().map(|t| t.id);
        if let Some(old) = cfg.station_tap_id.filter(|i| Some(*i) != id) {
            self.hw.release(old)?
        }
        // Persist ownership before applying a static address. A superseding
        // stop must release this TAP even if it cancels the launch during netsh.
        {
            let mut s = self.lock();
            s.config.station_tap_id = id;
            self.save(&s);
            if s.rt.epoch != epoch {
                return Ok(());
            }
        }
        let mut sta = None;
        if let (Some(n), Some(t)) = (&net, &tap) {
            sta = Some(self.hw.station(t, n, &cfg, &c.instance_id)?)
        } else if net.is_some() {
            let mut s = self.lock();
            s.wifi = "failed".into();
            s.wifi_error = "a dedicated TAP-Windows adapter was not found".into()
        }

        let ch = radio_backends::chip_channel_for(
            c.profile.chip,
            if cfg.pin_channel != 0 {
                cfg.pin_channel
            } else {
                requested
            },
            Some(&cfg.country),
        );
        let mut start = RadioStart::new(c.profile.clone(), ch);
        start.country = cfg.country;
        start.sta_conf = sta;
        start.aggregate = true;
        start.fast_unlock = cfg.fast_unlock;
        start.coex_plan = cfg.coex_plan;
        start.bt_coex_balanced = true;
        start.high_throughput = cfg.high_throughput;
        start.ax201_sof_narrow_149 = cfg
            .ax201_sof_narrow_149
            .unwrap_or(!crate::card_catalog::is_ax201_sof_hr_7a70(&c.profile));
        let width = cfg.channel_widths.get(&c.profile.hardware_id()).copied().unwrap_or(0);
        let launch = radio_backends::build_radio_launch_with_width(&start, width);
        {
            let mut s = self.lock();
            if s.rt.epoch != epoch {
                return Ok(());
            }
            s.rt.he = launch.awdl_he80_override.unwrap_or(cfg.high_throughput);
            s.channel = ch;
            if s.rt.peer.is_some_and(|p| p.0 == ch) && s.effective_pin() == 0 {
                s.config.peer_channel = ch
            }
            s.started_at = now;
            s.last_awdl_heard = now;
            s.rx_to_us = 0;
            s.rx_awdl = 0;
            s.tx_stall.reset();
            s.rx_deaf.reset();
            s.rt.station = id.is_some();
            self.save(&s)
        }
        self.log(&format!("starting {} on channel {ch}", launch.exe_name));
        if let Err(e) = self.hw.radio(launch, gen) {
            if chip_traits(c.profile.chip).restore_driver_on_failed_start {
                self.lock().rt.hold = true
            }
            return Err(e);
        }
        if self.lock().rt.epoch != epoch {
            return Ok(());
        }
        let mut s = self.lock();
        if !s.visible_panels.is_empty() && s.traits().panel_hints {
            s.rt.commands.push_back("panel-open".into())
        }
        Ok(())
    }
    pub(super) fn start_awdl(&self) -> Result<()> {
        let (ch, he, single, stable, g) = {
            let s = self.lock();
            (
                s.channel,
                s.rt.he,
                s.traits().single_stream,
                s.config.stable_awdl_address,
                s.rt.generation,
            )
        };
        self.hw.awdl(ch, he, single, stable, g)
    }
    pub(super) fn switch(&self, epoch: u64, resume: bool, now: Instant) {
        let (id, traits, version, attached) = {
            let s = self.lock();
            (
                s.config.station_tap_id,
                s.traits(),
                s.rt.version,
                s.awdl_attached,
            )
        };
        let changed = self.hw.alive(false) != resume;
        let ok = id.is_some_and(|id| self.hw.has_gateway(id))
            && self.hw.alive(true)
            && (!changed
                || if resume {
                    !attached && self.start_awdl().is_ok()
                } else {
                    self.hw.stop(traits, true)
                });
        let mut s = self.lock();
        if s.rt.epoch != epoch {
            return;
        }
        if !ok {
            s.switch_failed()
        } else if awdl_pipe_confirmed(resume, attached, changed, version, version) {
            s.switched(resume)
        } else {
            s.rt.switch = Some((resume, version, now))
        }
    }
}
impl SupervisorInner {
    pub(super) fn switch_failed(&mut self) {
        if self.effective_mode() == NetMode::Off {
            self.stop()
        } else {
            self.start(true)
        }
    }
    pub(super) fn switched(&mut self, resume: bool) {
        self.rt.retained = !resume;
        self.state = if resume {
            RadioState::On
        } else {
            RadioState::Off
        };
        self.mode_changing = false;
        self.rt.switch = None;
        self.detail.clear()
    }
}
