// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::card_catalog::ChipKind;
#[derive(Default)]
struct Sim {
    ops: Vec<String>,
    lines: Vec<Output>,
    generation: u64,
    radio: bool,
    awdl: bool,
    proxy: bool,
    /// The next radio stop is unclean.
    dirty: bool,
    /// Device restarts until the Windows driver starts.
    code10: u32,
    busy: bool,
    current: Option<WlanNetwork>,
    silent: bool,
    no_gateway: bool,
    restore_fail: bool,
    fail_proxy: bool,
    last_launch: Option<RadioLaunch>,
}
pub struct MockHardwareBackend {
    profile: AdapterProfile,
    sim: Mutex<Sim>,
}
impl MockHardwareBackend {
    pub fn new(chip: ChipKind) -> Self {
        Self::with_profile(
            builtin_profiles()
                .into_iter()
                .find(|p| p.chip == chip)
                .unwrap(),
        )
    }
    pub fn with_profile(profile: AdapterProfile) -> Self {
        Self {
            profile,
            sim: Default::default(),
        }
    }
    fn state(&self) -> std::sync::MutexGuard<'_, Sim> {
        self.sim.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn record(&self, name: &str) {
        self.state().ops.push(name.into())
    }
    pub fn line(&self, line: &str) {
        let mut m = self.state();
        let generation = m.generation;
        m.lines.push(Output {
            generation,
            radio: true,
            line: line.into(),
        })
    }
    fn ordered(&self, ops: &[&str]) {
        let m = self.state();
        let mut all = m.ops.iter();
        for op in ops {
            assert!(all.any(|x| x == op), "missing {op} in {:?}", m.ops)
        }
    }
}
impl HardwareBackend for MockHardwareBackend {
    fn bind_pending(&self, _: &CardInfo) -> bool {
        false
    }
    fn background(&self, job: Box<dyn FnOnce() + Send>) -> Option<std::thread::JoinHandle<()>> {
        job();
        None
    }
    fn repair_awdl_ipv6(&self) -> crate::awdl_ipv6::Ipv6 {
        self.record("repair-ipv6");
        crate::awdl_ipv6::Ipv6::Repaired
    }
    fn still_off_bus(&self, _: &CardInfo) -> bool {
        self.record("probe-off-bus");
        true
    }
    fn initialize(&self) -> Result<()> {
        self.record("initialize");
        Ok(())
    }
    fn known(&self) -> KnownNetworks {
        self.record("load");
        KnownNetworks::memory()
    }
    fn persist(&self, _: &ServiceConfig) {
        self.record("save")
    }
    fn find(&self, _: Option<&str>) -> Option<CardInfo> {
        self.record("find");
        let proxy = self.state().proxy;
        Some(CardInfo {
            instance_id: "PCI\\mock".into(),
            hardware_id: self.profile.hardware_id(),
            profile: self.profile.clone(),
            service: if proxy {
                self.profile.proxy_service.clone()
            } else {
                "vendor".into()
            },
            inf_path: if proxy { "proxy.inf" } else { "vendor.inf" }.into(),
            provider: "vendor".into(),
            network_interface_id: Some(Uuid::nil()),
            problem: 0,
            started: true,
        })
    }
    fn candidates(&self) -> Vec<CardCandidate> {
        self.record("candidates");
        vec![CardCandidate {
            hardware_id: self.profile.hardware_id(),
            name: "mock".into(),
            recognized: true,
        }]
    }
    fn manual(&self, _: &str, _: &str) {
        self.record("manual")
    }
    fn native(&self, _: &CardInfo) -> Native {
        self.record("current");
        self.record("profiles");
        self.record("radio-state");
        self.record("windows-mac");
        Native {
            current_denied: false,
            current: self.state().current.clone(),
            saved: vec![SavedProfile {
                ssid: "Home".into(),
                auto_connect: true,
                passphrase: Some("password".into()),
                ..Default::default()
            }],
            mac: Some("123456789abc".into()),
            radio: Some(true),
        }
    }
    fn wired(&self) -> bool {
        self.record("wired");
        false
    }
    fn backup(&self, _: &CardInfo) -> Result<()> {
        self.record("backup");
        self.record("save-ipv4");
        self.record("save-wake");
        Ok(())
    }
    fn bind_proxy(&self, _: &CardInfo) -> Result<()> {
        self.record("proxy");
        let mut m = self.state();
        if m.fail_proxy {
            return Err("proxy failed".into());
        }
        m.proxy = true;
        Ok(())
    }
    fn bind_vendor(&self, _: &CardInfo, _: &str) -> Result<()> {
        self.record("vendor");
        let mut m = self.state();
        if std::mem::take(&mut m.busy) {
            return Err("driver bind pending".into());
        }
        m.proxy = false;
        if m.code10 > 0 {
            return Err("driver did not start".into());
        }
        Ok(())
    }
    fn restart(&self, _: &CardInfo) -> bool {
        self.record("restart");
        let mut m = self.state();
        m.code10 = m.code10.saturating_sub(1);
        true
    }
    fn vendor_running(&self, _: &CardInfo) -> bool {
        self.state().code10 == 0
    }
    fn restore(
        &self,
        _: &CardInfo,
        preferred: &str,
        r: Option<bool>,
        connect: bool,
        _: &dyn Fn() -> bool,
    ) -> bool {
        self.record("restore-ipv4");
        if r.is_some() {
            self.record("restore-radio")
        }
        self.record("restore-wlan");
        if connect {
            self.state().ops.push(format!("prefer {preferred}"));
            self.record("connect-default")
        }
        !std::mem::take(&mut self.state().restore_fail)
    }
    fn sync_wake(&self, _: &CardInfo, _: &dyn Fn() -> bool) {
        self.record("sync-wake")
    }
    fn tap(&self) -> Option<Adapter> {
        self.record("tap");
        Some(Adapter {
            id: Uuid::from_u128(10),
            ..Default::default()
        })
    }
    fn station(&self, _: &Adapter, n: &WlanNetwork, _: &ServiceConfig, _: &str) -> Result<String> {
        self.record(&format!("station:{}", n.bssid));
        self.record("apply-ipv4");
        Ok("sta.conf".into())
    }
    fn release(&self, _: Uuid) -> Result<()> {
        self.record("release");
        Ok(())
    }
    fn has_gateway(&self, _: Uuid) -> bool {
        self.record("gateway");
        !self.state().no_gateway
    }
    fn ping(&self, _: Uuid) -> Gateway {
        self.record("ping");
        let ip = std::net::Ipv4Addr::new(192, 168, 1, 1);
        let m = self.state();
        if m.no_gateway {
            Gateway::Missing
        } else if m.silent {
            Gateway::Silent(ip)
        } else {
            Gateway::Alive(ip)
        }
    }
    fn dns(&self, _: Uuid, _: Instant) {
        self.record("dns")
    }
    fn radio(&self, launch: RadioLaunch, g: u64) -> Result<()> {
        self.record("radio");
        let mut m = self.state();
        m.last_launch = Some(launch);
        m.radio = true;
        m.generation = g;
        Ok(())
    }
    fn awdl(&self, _: i32, _: bool, _: bool, _: bool, _: u64) -> Result<()> {
        self.record("awdld");
        self.state().awdl = true;
        Ok(())
    }
    fn stop(&self, _: ChipTraits, only: bool) -> bool {
        let mut m = self.state();
        let mut clean = true;
        if only {
            m.ops.push("stop-awdl".into())
        } else if m.radio || m.awdl {
            m.ops.push("kill".into());
            clean = !(m.radio && std::mem::take(&mut m.dirty));
            m.radio = false
        }
        m.awdl = false;
        clean
    }
    fn command(&self, line: &str) {
        self.record(line)
    }
    fn alive(&self, r: bool) -> bool {
        let m = self.state();
        if r {
            m.radio
        } else {
            m.awdl
        }
    }
    fn output(&self) -> Vec<Output> {
        std::mem::take(&mut self.state().lines)
    }
}
fn setup(cfg: ServiceConfig, chip: ChipKind) -> (Supervisor, Arc<MockHardwareBackend>, Instant) {
    let h = Arc::new(MockHardwareBackend::new(chip));
    let s = Supervisor::with_backend(cfg, &RadioPluginHost::default(), h.clone());
    (s, h, Instant::now())
}
fn sec(n: u64) -> Duration {
    Duration::from_secs(n)
}
fn boot(s: &Supervisor, h: &MockHardwareBackend, t: Instant) {
    s.boot();
    s.tick(t);
    h.line(r#"{"v":1,"event":"ready","channel":6}"#);
    s.tick(t);
    assert_eq!(s.snapshot()["radio"], "on")
}
/// awdld without IPv6 on awdl0: looked into once, and started again once mended (#504).
#[cfg_attr(test, test)]
fn awdl_ipv6_is_mended_once() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    let missing = || {
        let mut m = h.state();
        let generation = m.generation;
        m.lines.push(Output {
            generation,
            radio: false,
            line: "WARN : no host interface, AWDL data will be dropped: cannot configure IPv6 on the adapter (error 1168)".into(),
        })
    };
    let count = |op: &str| h.state().ops.iter().filter(|o| *o == op).count();
    let started = count("awdld");
    missing();
    s.tick(t + sec(1));
    h.line("ready on channel 6");
    s.tick(t + sec(2));
    s.tick(t + sec(3));
    assert_eq!((count("repair-ipv6"), count("awdld")), (1, started + 1));
    missing();
    s.tick(t + sec(4));
    assert_eq!(count("repair-ipv6"), 1);
}
#[cfg(test)]
#[test]
fn width_persists_only_for_matching_adapter() {
    let (s,_h,t) = setup(ServiceConfig::default(), ChipKind::Rtl8821);
    s.boot(); // On-demand adapters stay off until a transfer is requested.
    let initial = s.snapshot();
    assert_eq!(initial["supportedWidths"], json!([20,40]));
    assert_eq!(initial["channelWidth"], 0);
    let mut req = json!({"do":"channel-width","width":20,"card":"different"});
    s.dispatch(17,&req,t+sec(2));
    assert_eq!(s.snapshot()["channelWidth"], 0);
    req["card"] = initial["hardwareId"].clone();
    for invalid in [json!(80), json!(-1), json!("40"), json!(4294967316u64)] {
        req["width"] = invalid;
        s.dispatch(17,&req,t+sec(3));
        assert_eq!(s.snapshot()["channelWidth"], 0);
    }
    req["width"] = json!(20);
    s.dispatch(17,&req,t+sec(4));
    assert_eq!(s.snapshot()["channelWidth"], 20);
    let cfg:ServiceConfig = serde_json::from_value(json!(s.lock().config)).unwrap();
    assert_eq!(cfg.channel_widths[initial["hardwareId"].as_str().unwrap()],20);
    req["width"] = json!(0);
    s.dispatch(17,&req,t+sec(5));
    assert!(s.lock().config.channel_widths.is_empty());
}

#[test]
fn width_reaches_on_demand_launch_and_auto_restores_default() {
    let cfg = ServiceConfig { pin_channel: 44, ..Default::default() };
    let (s, h, t) = setup(cfg, ChipKind::Rtl8821);
    s.boot();
    s.tick(t); // Finish the initial hand-back before requesting an on-demand wake.
    let card = s.snapshot()["hardwareId"].clone();
    let set = |width| s.dispatch(1, &json!({"do":"channel-width","card":card,"width":width}), t);
    let width_arg = || h.state().last_launch.as_ref().unwrap().args[2].clone();
    set(20);
    assert!(h.state().last_launch.is_none());
    s.dispatch(1, &json!({"do":"wake"}), t);
    s.tick(t);
    assert_eq!(width_arg(), "20");
    h.line("ready on channel 44");
    s.tick(t + sec(1));
    set(0);
    s.tick(t + sec(2));
    assert_eq!(width_arg(), "40");
}

#[cfg_attr(test, test)]
fn imported_radio_profile() {
    let (s,h,t)=setup(ServiceConfig::default(),ChipKind::Iwx);
    boot(&s,&h,t);
    h.line("ready on channel 6");
    s.tick(t+sec(2));
    let initial=s.snapshot();
    let on=!initial["highThroughput"].as_bool().unwrap();
    let mut req=json!({"do":"radio-profile","card":"wrong","options":{"highThroughput":on,"pinChannel":44}});
    s.dispatch(17,&req,t+sec(3));
    assert_eq!(s.snapshot()["radioSaved"],false);
    req["card"]=initial["hardwareId"].clone();
    req["options"]["pinChannel"]=json!(36);
    s.dispatch(17,&req,t+sec(3));
    assert_eq!(s.snapshot()["radioSaved"],false);
    req["options"]["pinChannel"]=json!(44);
    s.dispatch(17,&req,t+sec(3));
    assert_eq!(s.snapshot()["highThroughput"],on);
    assert_eq!(s.snapshot()["pinChannel"],44);
    s.dispatch(17,&json!({"do":"radio-profile","reset":true}),t+sec(4));
    for k in ["pinChannel","highThroughput","radioSaved"]{assert_eq!(s.snapshot()[k],initial[k]);}
}
#[cfg_attr(test, test)]
fn mcp_channel_trial() {
    let (s,h,t)=setup(ServiceConfig::default(),ChipKind::Iwx);
    boot(&s,&h,t);
    h.line("ready on channel 6");
    s.tick(t+sec(2));
    for ch in [36,149]{
        s.dispatch(17,&json!({"do":"radio-trial","key":"pinChannel","on":ch}),t+sec(3));
        assert_eq!(s.lock().effective_pin(),if ch==149{149}else{0});
    }
    assert_eq!(s.snapshot()["pinChannel"],0);
    assert_eq!(s.snapshot()["radioTrial"]["on"],149);
    assert_eq!(s.lock().launch_config().pin_channel,149);
    s.on_client_disconnect(17);
    assert_eq!(s.lock().effective_pin(),0);
}
#[cfg_attr(test, test)]
fn mcp_radio_trial() {
    for disconnect in [true, false] {
        let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
        boot(&s, &h, t);
        h.line("ready on channel 6");
        s.tick(t + sec(2));
        let baseline = s.lock().config.high_throughput;
        let req = json!({"do":"radio-trial","key":"highThroughput","on":!baseline});
        s.dispatch(17, &req, t + sec(3));
        assert_eq!(s.lock().launch_config().high_throughput, !baseline);
        assert_eq!(s.lock().config.high_throughput, baseline);
        s.on_client_disconnect(18);
        assert!(s.lock().trial.is_some());
        if disconnect { s.on_client_disconnect(17); } else { s.tick(t + sec(124)); }
        assert_eq!(s.lock().launch_config().high_throughput, baseline);
        assert!(s.lock().trial.is_none());
    }
}
#[cfg_attr(test, test)]
fn concurrent() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    assert!(s.lock().rt.down.is_some());
    boot(&s, &h, t);
    assert_eq!(s.lock().rt.down, None);
    h.line("event: bss 11:22:33:44:55:66 6 -42 wpa2-psk 486F6D65");
    h.line(r#"{"event":"bss","ssid":"Home","channel":36,"dbm":-55,"security":"wpa2-psk","bssid":"11:22:33:44:55:77"}"#);
    h.line("event: scan-done");
    s.tick(t + sec(1));
    assert_eq!(s.snapshot()["networks"].as_array().unwrap().len(), 1);
    h.line("ready on channel 6");
    h.line("event: wifi connected");
    s.tick(t + sec(2));
    assert_eq!(s.lock().rt.known.find("Home").unwrap().last_success_ms, 0);
    s.tick(t + sec(23));
    assert!(s.lock().rt.known.find("Home").unwrap().last_success_ms > 0);
    assert!(!s.snapshot().to_string().contains("password"));
    h.line("event: wifi disconnected");
    s.tick(t + sec(24));
    assert_eq!(s.lock().rt.down, Some(t + sec(24)));
    h.state().restore_fail = true;
    s.handle_command(1, &json!({"do":"stop"}));
    s.tick(t + sec(24));
    h.ordered(&[
        "backup",
        "save-ipv4",
        "save-wake",
        "proxy",
        "radio",
        "awdld",
        "scan",
        "kill",
        "station:11:22:33:44:55:77",
        "apply-ipv4",
        "radio",
        "awdld",
        "ping",
        "dns",
        "kill",
        "release",
        "vendor",
        "restore-ipv4",
        "restore-wlan",
        "restart",
        "connect-default",
        "sync-wake",
    ]);
    assert_eq!(s.snapshot()["radio"], "off");
}
#[cfg_attr(test, test)]
fn demand() {
    let (s, h, t) = setup(
        ServiceConfig {
            mode: NetMode::OnDemand,
            quick_release_ondemand: true,
            idle_seconds: 15,
            ..Default::default()
        },
        ChipKind::Iwx,
    );
    s.boot();
    s.tick(t);
    let wake = json!({"do":"wake","fromBle":true});
    s.dispatch(1, &wake, t);
    s.tick(t);
    h.line("ready on channel 6");
    s.tick(t);
    s.dispatch(1, &json!({"do":"transfer-done"}), t);
    s.tick(t + sec(4));
    assert!(h.state().radio);
    s.tick(t + sec(5));
    assert!(!h.state().radio);
    s.dispatch(1, &wake, t + sec(10));
    s.tick(t + sec(10));
    assert!(!h.state().radio);
    s.dispatch(1, &wake, t + sec(42));
    s.tick(t + sec(42));
    h.line("ready on channel 6");
    s.tick(t + sec(42));
    s.tick(t + sec(58));
    assert!(!h.state().radio);
    h.ordered(&[
        "proxy",
        "radio",
        "kill",
        "vendor",
        "restore-radio",
        "proxy",
        "radio",
        "kill",
        "vendor",
    ])
}
#[cfg_attr(test, test)]
fn modes() {
    use NetMode::*;
    assert!(should_resume_after_quit(Concurrent, false));
    assert!(should_resume_after_quit(OnDemand, true));
    assert!(!should_resume_after_quit(Off, true));
    assert!(!should_resume_after_quit(OnDemand, false));
    assert!(!wake_can_start(true, false, true, false, false));
    assert!(wake_can_start(true, true, false, true, true));
    assert!(!wake_can_start(false, false, false, true, false));
    assert!(can_skip_start(false, true, false, true, RadioState::Off));
    assert!(!can_skip_start(true, true, false, true, RadioState::Off));
    assert!(keep_user_wifi_off(Concurrent, true));
    assert!(!keep_user_wifi_off(OnDemand, true));
    assert!(!keep_user_wifi_off(Off, true));
    assert!(can_switch_awdl(Concurrent, Off, true, true, false, true));
    assert!(!can_switch_awdl(Off, OnDemand, true, true, true, false));
    assert!(!awdl_pipe_confirmed(true, true, true, 4, 4));
    assert!(awdl_pipe_confirmed(false, false, true, 4, 5));
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Mt7925);
    h.state().current = Some(WlanNetwork {
        ssid: "Home".into(),
        channel: 36,
        passphrase: Some("password".into()),
        ..Default::default()
    });
    boot(&s, &h, t);
    h.line("client connected");
    h.line("event: wifi connected");
    s.tick(t);
    assert!(s.lock().mode_selection_noop(Concurrent));
    s.handle_command(1, &json!({"do":"mode","mode":"off"}));
    s.tick(t);
    h.line("client gone");
    s.tick(t);
    assert_eq!(s.snapshot()["stationRetained"], true);
    assert!(h.state().radio);
    s.handle_command(1, &json!({"do":"mode","mode":"concurrent"}));
    s.tick(t);
    h.line("client connected");
    s.tick(t);
    assert_eq!(s.snapshot()["stationRetained"], false);
    h.state().busy = true;
    assert_eq!(
        s.handle_command(1, &json!({"do":"client-quit"})),
        [json!({"event":"client-quit"})]
    );
    s.tick(t);
    s.handle_command(2, &json!({"do":"client-open"}));
    s.tick(t + sec(2));
    s.tick(t + sec(3));
    h.ordered(&[
        "stop-awdl",
        "awdld",
        "kill",
        "vendor",
        "vendor",
        "restore-wlan",
        "proxy",
        "radio",
    ]);
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().current = Some(WlanNetwork {
        ssid: "Campus".into(),
        security: "WPA2-Enterprise".into(),
        ..Default::default()
    });
    s.boot();
    s.tick(t);
    assert_eq!(s.snapshot()["concurrentFallback"], "enterprise");
    assert_eq!(s.snapshot()["effectiveMode"], "ondemand");
    assert!(!h.state().proxy);
    // On demand, the hand-back returns to the network Windows was on (#473).
    s.tick(t);
    s.handle_command(1, &json!({"do":"wake"}));
    s.tick(t + sec(1));
    h.line("ready on channel 6");
    s.tick(t + sec(2));
    assert!(h.state().proxy);
    s.tick(t + sec(200));
    s.tick(t + sec(201));
    assert!(!h.state().proxy);
    h.ordered(&["prefer Campus", "connect-default"]);
}
/// The periodic "wifi: connected, ..." statistics must not read as a lost connection:
/// in 3.0.5-alpha they did, and the service scanned, joined again and restarted the radio
/// about every 40 s.
#[cfg_attr(test, test)]
fn wifi_statistics_keep_the_connection() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().current = Some(WlanNetwork {
        ssid: "Home".into(),
        security: "WPA2-Personal".into(),
        passphrase: Some("password".into()),
        channel: 36,
        ..Default::default()
    });
    s.boot();
    s.tick(t);
    h.line("ready on channel 6");
    h.line("event: wifi connected");
    s.tick(t + sec(1));
    assert_eq!(s.snapshot()["wifi"], "connected");
    let generation = h.state().generation;
    for n in (6..180).step_by(5) {
        h.line("wifi: connected, 1352 packets in, 1450 out; frames to the AP 1457 submitted");
        s.tick(t + sec(n));
        assert_eq!(s.snapshot()["wifi"], "connected");
    }
    let m = h.state();
    assert_eq!(m.generation, generation);
    assert!(!m.ops.iter().any(|o| o.starts_with("scan")), "{:?}", m.ops)
}
#[cfg_attr(test, test)]
fn watchdog() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    h.line(r#"{"event":"stats","rx":0}"#);
    s.tick(t);
    h.line(r#"{"event":"stats","rx":0}"#);
    s.tick(t + sec(61));
    assert_eq!(s.snapshot()["deaf"], true);
    h.line("event: peer-sequence 3 6,44,149");
    h.line("event: peer-channel 44");
    s.tick(t + sec(62));
    h.line("ready on channel 44");
    s.tick(t + sec(63));
    s.tick(t + sec(154));
    assert_eq!(s.snapshot()["channel"], 6);
    h.line("ready on channel 44");
    for n in [155, 171, 172, 188] {
        if n == 172 {
            h.line("ready on channel 44")
        }
        h.line("tx: 50 submitted, 0 done, 0 failed");
        s.tick(t + sec(n))
    }
    assert_eq!(s.snapshot()["channel"], 6);
    h.line("ready on channel 6");
    s.tick(t + sec(189));
    h.state().radio = false;
    s.tick(t + sec(190));
    assert_eq!(s.snapshot()["radio"], "error");
    s.tick(t + sec(194));
    assert!(!h.state().radio);
    s.tick(t + sec(195));
    assert!(h.state().radio);
    h.line(r#"{"event":"fault","kind":"off_bus","detail":"off bus"}"#);
    s.tick(t + sec(196));
    assert!(s.lock().config.card_off_bus);
    assert!(!h.state().ops.contains(&"vendor".into()));
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    h.line("firmware/DMA error: failed");
    s.tick(t + sec(1));
    assert!(s.lock().rt.hold);
    assert!(!h.state().proxy);
    s.handle_command(1, &json!({"do":"wake","retry":true}));
    s.tick(t + sec(2));
    assert!(h.state().proxy);
}
#[cfg_attr(test, test)]
fn commands() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    let send = |cmd| s.dispatch(1, &cmd, t);
    let cards = send(json!({"do":"cards"}));
    assert!(cards[0]["models"][0]["vendor"].is_string());
    assert!(cards[0]["candidates"][0]["hw"].is_string());
    assert_eq!(
        send(json!({"do":"card-manual","hw":"bad"}))[0]["error"],
        "this model does not fit this card"
    );
    send(json!({"do":"panel-visible","on":true}));
    assert!(s.lock().visible_panels.contains(&1));
    s.on_client_disconnect(1);
    assert!(s.lock().visible_panels.is_empty());
    send(json!({"do":"wifi-disconnect"}));
    s.tick(t);
    h.line("ready on channel 6");
    s.tick(t);
    send(json!({"do":"wifi-scan","ssid":"Cafe"}));
    s.tick(t);
    h.line("event: bss 01:02:03:04:05:06 6 -55 wpa2-psk 43616665");
    h.line("event: scan-done");
    s.tick(t);
    assert_ne!(
        send(json!({"do":"wifi-connect","ssid":"Cafe","password":"a\nbad"}))[0]["error"],
        ""
    );
    assert_eq!(
        send(json!({"do":"wifi-connect","ssid":"Cafe","password":"password","hidden":true}))[0],
        json!({"event":"wifi-connect","ssid":"Cafe","error":""})
    );
    send(json!({"do":"wifi-auto","ssid":"Cafe","on":false}));
    assert_eq!(s.snapshot()["known"][0]["auto"], false);
    send(json!({"do":"wifi-forget","ssid":"Cafe"}));
    assert!(s.lock().rt.user_off);
    for opt in [
        "fast-unlock",
        "coex-plan",
        "high-throughput",
        "data-plane-accel",
        "station-wifi6",
        "quick-release-ondemand",
        "keep-windows-mac",
    ] {
        send(json!({"do":opt,"on":opt!="keep-windows-mac"}));
    }
    send(json!({"do":"pin-channel","channel":44}));
    send(json!({"do":"idle-seconds","seconds":9999}));
    let v = send(json!({"do":"status"}));
    assert_eq!(v[0]["idleSeconds"], 600);
    assert_eq!(v[0]["pinChannel"], 44);
    assert_eq!(v[0]["keepWindowsMac"], false);
    assert_eq!(v[0]["stationWifi6"], true);
    for (command,key) in [
        ("data-plane-accel","dataPlaneAccel"),
        ("station-wifi6","stationWifi6"),
        ("coex-plan","coexPlan"),
        ("fast-unlock","fastUnlock"),
        ("high-throughput","highThroughput"),
    ] {
        assert_eq!(v[0][key], true, "{command}");
        send(json!({"do":command,"on":false}));
        assert_eq!(send(json!({"do":"status"}))[0][key],false,"{command}");
    }
    for channel in [6,44,149,0] {
        send(json!({"do":"pin-channel","channel":channel}));
        assert_eq!(send(json!({"do":"status"}))[0]["pinChannel"],channel);
    }
    s.shutdown();
    assert!(!h.state().radio)
}

#[cfg_attr(test, test)]
fn retry_and_cancel() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    let old = h.state().generation;
    h.state().awdl = false;
    s.tick(t + sec(1));
    assert_eq!(s.snapshot()["radio"], "error");
    s.dispatch(1, &json!({"do":"wake","fromBle":true}), t + sec(2));
    s.tick(t + sec(2));
    assert_eq!(h.state().generation, old);
    s.tick(t + sec(6));
    assert!(h.state().generation > old);
    h.state().lines.push(Output {
        generation: old,
        radio: true,
        line: "ready on channel 149".into(),
    });
    s.tick(t + sec(7));
    assert_eq!(s.snapshot()["radio"], "starting");
    let mut now = t + sec(8);
    for delay in [10, 20, 30, 30] {
        h.line("bring-up failed: out of DMA memory");
        s.tick(now);
        assert_eq!(s.lock().rt.retry_at, Some(now + sec(delay)));
        now += sec(delay);
        s.tick(now);
        now += sec(1)
    }
    h.line("bring-up failed: DMA memory below 4 GiB: only 123 pages");
    s.tick(now);
    assert!(s.lock().rt.dma_until.is_some());
    assert!(!h.state().proxy);
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().fail_proxy = true;
    s.boot();
    s.tick(t);
    s.tick(t + sec(1));
    assert!(!h.state().radio);
    assert_eq!(s.snapshot()["radio"], "error");
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    s.boot();
    s.handle_command(1, &json!({"do":"mode","mode":"off"}));
    s.tick(t);
    assert!(!h.state().ops.contains(&"proxy".into()));
}
#[cfg_attr(test, test)]
fn manual_join() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    let connect = json!({"do":"wifi-connect","ssid":"Office","password":"a secret","hidden":true});
    assert_eq!(s.dispatch(1, &connect, t)[0]["error"], "");
    h.line(r#"{"event":"bss","ssid_hex":"4F6666696365","channel":36,"dbm":-50,"security":"wpa3-sae","bssid":"10:00:00:00:00:01"}"#);
    h.line(r#"{"event":"scan","state":"done"}"#);
    s.tick(t);
    h.line("ready on channel 6");
    h.line("event: wifi connected");
    s.tick(t + sec(1));
    h.state().silent = true;
    s.tick(t + sec(23));
    assert_eq!(
        s.lock()
            .rt
            .known
            .find("Office")
            .unwrap()
            .last_manual_success_ms,
        0
    );
    h.state().silent = false;
    s.tick(t + sec(40));
    assert!(
        s.lock()
            .rt
            .known
            .find("Office")
            .unwrap()
            .last_manual_success_ms
            > 0
    );
    h.state().silent = true;
    for i in 1..=4 {
        s.tick(t + sec(40 + 15 * i))
    }
    h.ordered(&["ping", "dns", "rejoin"]);
    h.line("event: wifi failed");
    s.tick(t + sec(101));
    assert_eq!(s.lock().rt.failed.len(), 1);
    s.dispatch(1, &json!({"do":"wifi-disconnect"}), t + sec(102));
    s.tick(t + sec(102));
    assert!(s.snapshot()["stationTapId"].is_null());
}
#[cfg_attr(test, test)]
fn control_contract() {
    let (s, h, t) = setup(
        ServiceConfig {
            mode: NetMode::OnDemand,
            quick_release_ondemand: true,
            ..Default::default()
        },
        ChipKind::Iwx,
    );
    s.boot();
    s.tick(t);
    let send = |cmd| s.dispatch(1, &cmd, t);
    send(json!({"do":"wake"}));
    s.tick(t);
    h.line("ready on channel 6");
    s.tick(t);
    send(json!({"do":"transfer-done"}));
    send(json!({"do":"touch"}));
    s.tick(t + sec(6));
    assert!(h.state().radio);
    send(json!({"do":"idle-seconds","seconds":-1}));
    assert_eq!(s.snapshot()["idleSeconds"], 15);
    send(json!({"do":"panel-visible","visible":true}));
    s.tick(t + sec(20));
    assert!(h.state().radio);
    send(json!({"do":"panel-visible","on":false}));
    send(json!({"do":"client-quit"}));
    send(json!({"do":"wake","retry":true}));
    assert!(s.lock().config.paused_after_quit);
    send(json!({"do":"client-open"}));
    send(json!({"do":"wake"}));
    s.tick(t + sec(21));
    s.tick(t + sec(22));
    h.ordered(&["proxy", "kill", "vendor", "proxy"]);
    let reply = send(json!({"do":"card-manual","hw":r"PCI\VEN_14C3&DEV_7961","model":"mt7922"}));
    assert_eq!(reply[0], json!({"event":"card-manual","error":""}));
    assert_eq!(s.snapshot()["manualModel"], "mt7922");
    let snapshot = s.snapshot();
    assert_eq!(snapshot["channelWidth"], 0);
    assert_eq!(snapshot["supportedWidths"], json!([20, 40, 80]));
    let expected="event radio mode modeChanging stationRetained effectiveMode channel country fastUnlock coexPlan pinChannel supportedWidths channelWidth highThroughput dataPlaneAccel stationWifi6 radioSaved radioTrial supportedOptions keepWindowsMac quickReleaseOnDemand idleSeconds card hardwareId manualCard manualModel wifi stationTapId detail deaf ssid scanning wifiError concurrentFallback networks known";
    assert_eq!(
        snapshot.as_object().unwrap().len(),
        expected.split_whitespace().count()
    );
    for key in expected.split_whitespace() {
        assert!(snapshot.get(key).is_some(), "{key}")
    }
}
#[cfg_attr(test, test)]
fn sleep_and_wake() {
    let cfg = |off_bus| ServiceConfig {
        mode: if off_bus {
            NetMode::Off
        } else {
            NetMode::Concurrent
        },
        card_off_bus: off_bus,
        ..Default::default()
    };
    let launches = |h: &MockHardwareBackend| {
        let m = h.state();
        m.ops.iter().filter(|o| *o == "radio").count()
    };
    let (s, h, t) = setup(cfg(false), ChipKind::Iwx);
    boot(&s, &h, t);
    let before = launches(&h);
    s.tick(t + sec(1));
    assert_eq!(launches(&h), before);
    // Started before the sleep: once, however many times Windows reports it.
    s.woke(t + sec(10));
    s.tick(t + sec(11));
    assert_eq!(launches(&h), before + 1);
    s.woke(t + sec(12));
    s.tick(t + sec(13));
    assert_eq!(launches(&h), before + 1);

    // Off and healthy: nothing to do. Off the bus: look at the card again.
    let (s, h, t) = setup(cfg(true), ChipKind::Iwx);
    h.state().proxy = true;
    s.lock().rt.vendor_returned = true;
    s.woke(t);
    s.tick(t);
    h.ordered(&["probe-off-bus"]);
    s.lock().config.card_off_bus = false;
    let quiet = h.state().ops.len();
    s.woke(t + sec(1));
    s.tick(t + sec(1));
    assert!(!h.state().ops[quiet..].iter().any(|o| o == "kill"));
}
/// Sleep wiped the MT7922: the radio cannot reset it and the Windows driver fails
/// with Code 10 until the device is restarted (#474).
fn sleep_wipes_the_card() {
    for (code10, works) in [(0, true), (1, true), (2, true), (3, false)] {
        let (s, h, t) = setup(
            ServiceConfig {
                mode: NetMode::Concurrent,
                ..Default::default()
            },
            ChipKind::Mt792x,
        );
        boot(&s, &h, t);
        {
            let mut m = h.state();
            m.dirty = true;
            m.code10 = code10;
            m.ops.clear();
        }
        s.woke(t + sec(10));
        s.tick(t + sec(11));
        s.tick(t + sec(12));
        s.tick(t + sec(13));
        h.ordered(&["kill", "vendor", "restart"]);
        let restored = h.state().ops.iter().any(|o| o == "restore-wlan");
        assert_eq!(restored, works, "code10={code10}");
        assert_eq!(s.lock().rt.unclean, !works, "code10={code10}");
    }
}
/// MT7922/RZ616 can hit Code 10 on hand-back even when the radio stopped cleanly (#598):
/// hand_back must still restart the device so Windows Wi-Fi recovers.
#[cfg_attr(test, test)]
fn clean_handback_code10_restarts_device() {
    for (code10, works) in [(1, true), (2, true), (3, false)] {
        let (s, h, t) = setup(
            ServiceConfig {
                mode: NetMode::Concurrent,
                ..Default::default()
            },
            ChipKind::Mt792x,
        );
        boot(&s, &h, t);
        {
            let mut m = h.state();
            m.dirty = false;
            m.code10 = code10;
            m.ops.clear();
        }
        s.dispatch(1, &json!({"do": "mode", "mode": "off"}), t + sec(10));
        s.tick(t + sec(11));
        h.ordered(&["vendor", "restart"]);
        let restored = h.state().ops.iter().any(|o| o == "restore-wlan");
        assert_eq!(restored, works, "code10={code10}");
    }
}
/// AX201 SoF/HR2: 7A70 starts at 80 MHz and persists 20 MHz only if 5 GHz TX
/// actually stalls (#478), while 7AF0 still starts at 20 MHz and explicit false stays 80 MHz.
#[cfg_attr(test, test)]
fn ax201_sof_7a70_adaptive_width() {
    let width_of = |h: &MockHardwareBackend| {
        h.state()
            .last_launch
            .as_ref()
            .unwrap()
            .args
            .windows(2)
            .find(|w| w[0] == "--width")
            .unwrap()[1]
            .clone()
    };

    // a. 7A70 with None launches on channel 149 at 80 MHz
    let cfg = ServiceConfig {
        start_channel: 149,
        ..Default::default()
    };
    let h = Arc::new(MockHardwareBackend::with_profile(
        crate::card_catalog::ax201_sof_hr_7a70_profile(),
    ));
    let s = Supervisor::with_backend(cfg, &RadioPluginHost::default(), h.clone());
    let t = Instant::now();
    s.boot();
    s.tick(t);
    h.line(r#"{"v":1,"event":"ready","channel":149}"#);
    s.tick(t);
    assert_eq!(width_of(&h), "80");
    assert_eq!(s.lock().config.ax201_sof_narrow_149, None);

    // b. 5 GHz TX stall on 7A70 persists Some(true) and relaunches on 149 at 20 MHz
    h.line("tx: 50 submitted, 0 done, 0 failed");
    s.tick(t + sec(1));
    h.line("tx: 50 submitted, 0 done, 0 failed");
    s.tick(t + sec(17));
    assert_eq!(s.lock().config.ax201_sof_narrow_149, Some(true));
    assert_eq!(s.snapshot()["channel"], 149);
    assert_eq!(width_of(&h), "20");

    // c. 7AF0 with None still launches on channel 149 at 20 MHz
    let cfg_7af0 = ServiceConfig {
        start_channel: 149,
        ..Default::default()
    };
    let h_7af0 = Arc::new(MockHardwareBackend::with_profile(
        crate::card_catalog::ax201_sof_hr_profile(),
    ));
    let s_7af0 = Supervisor::with_backend(cfg_7af0, &RadioPluginHost::default(), h_7af0.clone());
    s_7af0.boot();
    s_7af0.tick(t);
    assert_eq!(width_of(&h_7af0), "20");

    // d. Explicit Some(false) on 7A70 is never overridden on stall
    let cfg_false = ServiceConfig {
        start_channel: 149,
        ax201_sof_narrow_149: Some(false),
        ..Default::default()
    };
    let h_false = Arc::new(MockHardwareBackend::with_profile(
        crate::card_catalog::ax201_sof_hr_7a70_profile(),
    ));
    let s_false = Supervisor::with_backend(cfg_false, &RadioPluginHost::default(), h_false.clone());
    s_false.boot();
    s_false.tick(t);
    h_false.line(r#"{"v":1,"event":"ready","channel":149}"#);
    s_false.tick(t);
    assert_eq!(width_of(&h_false), "80");
    h_false.line("tx: 50 submitted, 0 done, 0 failed");
    s_false.tick(t + sec(1));
    h_false.line("tx: 50 submitted, 0 done, 0 failed");
    s_false.tick(t + sec(17));
    assert_eq!(s_false.lock().config.ax201_sof_narrow_149, Some(false));
    assert_eq!(width_of(&h_false), "80");
}
#[cfg_attr(test, test)]
fn hold_radio_blocks_ondemand_wake_until_released_or_disconnected() {
    let (s, h, t) = setup(
        ServiceConfig {
            mode: NetMode::OnDemand,
            ..Default::default()
        },
        ChipKind::Iwx,
    );
    s.boot();
    s.tick(t);

    s.dispatch(7, &json!({"do":"hold-radio","on":true}), t);
    s.dispatch(7, &json!({"do":"wake"}), t);
    s.tick(t);
    assert!(!h.state().radio);

    s.dispatch(7, &json!({"do":"hold-radio","on":false}), t);
    s.dispatch(7, &json!({"do":"wake"}), t + sec(1));
    s.tick(t + sec(1));
    assert!(h.state().radio);
    h.line("ready on channel 6");
    s.tick(t + sec(1));

    // Holding while OnDemand radio is active returns the card, and disconnect clears the hold.
    s.dispatch(9, &json!({"do":"hold-radio","on":true}), t + sec(2));
    s.tick(t + sec(2));
    assert!(!h.state().radio);
    s.on_client_disconnect(9);
    s.dispatch(7, &json!({"do":"wake"}), t + sec(3));
    s.tick(t + sec(3));
    assert!(h.state().radio);
}
pub fn selftest() {
    ax201_sof_7a70_adaptive_width();
    hold_radio_blocks_ondemand_wake_until_released_or_disconnected();
    sleep_and_wake();
    sleep_wipes_the_card();
    awdl_ipv6_is_mended_once();
    concurrent();
    demand();
    modes();
    watchdog();
    wifi_statistics_keep_the_connection();
    commands();
    manual_join();
    retry_and_cancel();
    control_contract()
}
