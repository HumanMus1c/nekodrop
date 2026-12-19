// SPDX-License-Identifier: GPL-2.0-only
use super::*;
impl Supervisor {
    /// Restarts the device after an unclean radio stop or vendor Code 10; true when
    /// the Windows driver runs afterwards. `failed`: it did not start, so try a second time.
    fn reset_card(&self, c: &CardInfo, failed: bool) -> bool {
        for _ in 0..if failed { 2 } else { 1 } {
            self.log(if failed {
                "restarting the Wi-Fi device after the Windows driver failed to start"
            } else {
                "restarting the Wi-Fi device after an unclean radio shutdown"
            });
            if self.hw.restart(c) && self.hw.vendor_running(c) {
                return true;
            }
        }
        false
    }
    pub(super) fn hand_back(&self, epoch: u64, now: Instant) -> Result<()> {
        self.wait_restore();
        let (card, traits, cfg, before, preferred, reconnect, taken) = {
            let mut s = self.lock();
            s.rt.generation += 1;
            s.rt.station = false;
            s.rt.retained = false;
            let preferred =
                s.rt.net
                    .as_ref()
                    .map(|n| n.ssid.clone())
                    .or_else(|| Some(s.rt.windows_ssid.clone()).filter(|n| !n.is_empty()))
                    .or_else(|| {
                        s.rt.known
                            .all()
                            .into_iter()
                            .filter(|e| e.auto_connect)
                            .min_by_key(|e| e.hidden)
                            .map(|e| e.ssid.clone())
                    })
                    .unwrap_or_default();
            (
                s.rt.card.clone(),
                s.traits(),
                s.config.clone(),
                s.rt.radio_before,
                preferred,
                !s.rt.user_off,
                s.rt.card.is_some(),
            )
        };
        let stopped = self.hw.stop(traits, false);
        let reset = {
            let mut s = self.lock();
            s.rt.unclean |= !stopped && traits.finish_scan_before_stop;
            if s.rt.epoch != epoch {
                return Ok(());
            }
            s.rt.unclean
        };
        if let Some(id) = cfg.station_tap_id {
            match self.hw.release(id) {
                Ok(()) => {
                    let mut s = self.lock();
                    s.config.station_tap_id = None;
                    self.save(&s)
                }
                Err(e) => self.log(&e),
            }
        }
        if let Some(c) = card.or_else(|| self.hw.find(None)) {
            let current = self.hw.find(Some(&c.instance_id));
            let ours = card::bound_to_proxy(&c)
                || current.as_ref().is_some_and(card::bound_to_proxy)
                || taken;
            if ours && !c.profile.proxy_inf_name.is_empty() {
                if cfg.card_off_bus {
                    if self.hw.still_off_bus(&c) {
                        return Err("The Wi-Fi card stopped responding (it is off the PCIe bus). Shut the PC down, unplug its power for a minute, then start it again.".into());
                    }
                    let mut s = self.lock();
                    s.config.card_off_bus = false;
                    s.rt.hold = false;
                    self.save(&s)
                }
                if self.hw.bind_pending(&c) {
                    let mut s = self.lock();
                    if s.rt.epoch == epoch {
                        s.rt.retry_at = Some(now + Duration::from_secs(2));
                        s.rt.stopping = true;
                    }
                    return Ok(());
                }
                let vendor = current.as_ref().is_some_and(|o| {
                    card::vendor_driver_started(Some(o), &c.instance_id, &cfg.vendor_inf)
                });
                if !vendor {
                    self.log("returning Wi-Fi card to Windows");
                    if let Err(e) = self.hw.bind_vendor(&c, &cfg.vendor_inf) {
                        if !self.hw.bind_pending(&c) && e != "driver bind pending" {
                            // A card that lost its state (sleep #474, or MT7922 after failed
                            // firmware start #598) can fail the vendor driver's first start
                            // with Code 10; restart the device even after a clean stop.
                            if !self.reset_card(&c, true) {
                                return Err(e);
                            }
                            self.log("the Windows driver started after a device restart");
                        } else {
                            let mut s = self.lock();
                            if s.rt.epoch == epoch {
                                s.rt.retry_at = Some(now + Duration::from_secs(2));
                                s.rt.stopping = true;
                                s.detail = e;
                                s.state = RadioState::Error;
                            }
                            return Ok(());
                        }
                    } else if reset {
                        self.reset_card(&c, false);
                    } else if !self.hw.vendor_running(&c) {
                        // SetupAPI UpdateDriverForPlugAndPlayDevices can return success
                        // while the vendor driver fails to start with Code 10 (#598).
                        if !self.reset_card(&c, true) {
                            return Err("the Windows Wi-Fi driver failed to start (Code 10)".into());
                        }
                        self.log("the Windows driver started after a device restart");
                    }
                } else if reset {
                    self.reset_card(&c, false);
                }
                self.lock().rt.unclean = false;
            }
            let hw = self.hw.clone();
            let inner = self.inner.clone();
            let task = self.hw.background(Box::new(move || {
                let cancel = || inner.lock().unwrap_or_else(|e| e.into_inner()).rt.epoch != epoch;
                if !cancel()
                    && !hw.restore(&c, &preferred, before, reconnect && ours, &cancel)
                    && ours
                    && !cancel()
                    && hw.restart(&c)
                    && !cancel()
                {
                    hw.restore(&c, &preferred, before, reconnect, &cancel);
                }
                if !cancel() {
                    hw.sync_wake(&c, &cancel)
                }
            }));
            *self.reconnect.lock().unwrap_or_else(|e| e.into_inner()) = task;
        }
        let mut s = self.lock();
        s.rt.proxy_ready = false;
        s.rt.card = None;
        s.rt.radio_before = None;
        s.rt.vendor_returned = true;
        if s.rt.epoch != epoch {
            return Ok(());
        }
        s.rt.stopping = false;
        s.mode_changing = false;
        s.awdl_attached = false;
        s.channel = 0;
        s.wifi.clear();
        s.ssid.clear();
        s.scanning = false;
        s.rt.net = None;
        s.rt.manual = false;
        s.rt.joined = None;
        s.rt.scan.clear();
        s.rt.scan_at = None;
        if s.rt.hold {
            s.state = RadioState::Error
        } else {
            s.state = RadioState::Off;
            s.detail.clear()
        }
        s.rt.quit_return = false;
        if std::mem::take(&mut s.rt.resume) && !s.rt.shutdown {
            s.start(false)
        }
        Ok(())
    }
}
