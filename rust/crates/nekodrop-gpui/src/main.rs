// SPDX-License-Identifier: GPL-2.0-only
#![windows_subsystem = "windows"]
use gpui::{prelude::*, *};
use nekodrop_core::{
    history::TransferHistory,
    l10n::L,
    persistence::{AppPaths, SettingsRepository},
};
use std::{f32::consts::TAU, time::Instant};
mod about;
mod identity;
mod general;
mod forms;
mod targets;
mod hardware;
mod network;
mod module_fields;
mod pages;
mod navigation;
mod placement;
#[cfg(windows)]
mod touch;
mod quick;
mod radar;
mod receive;
mod plugin_views;
mod confirm;
mod shop;
mod skin;
mod material;
use skin::{ON_ACCENT, rgb};
const BG: u32 = 0xf3f5f9;
const PANEL: u32 = 0xf9fafc;
const CARD: u32 = 0xfdfdfe;
const INK: u32 = 0x1a1a1a;
const SUB: u32 = 0x595959;
const EDGE: u32 = 0xe0e2e5;
const TEAL: u32 = 0x0f766e;
const TINT: u32 = 0xe3eeee;
const GREEN: u32 = 0x008000;
const RED: u32 = 0xc42b1c;
fn at(x: f32, y: f32, w: f32, h: f32) -> Div {
    div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h))
}
fn panel(x: f32, y: f32, w: f32, h: f32, r: f32, c: u32) -> Div {
    let surface=w>=200. && h>=40. && r>=8. && matches!(c,CARD|PANEL);
    let d=at(x, y, w, h)
        .bg(if surface {
            material::surface(c)
        } else { solid_background(rgb(c)) })
        .rounded(px(if surface{skin::card_radius(r)}else{r}))
        .border_1()
        .border_color(rgb(EDGE));
    if c==CARD && r==8. && w>=200. { skin::card(d) } else { d }
}
fn label(t: impl Into<SharedString>, sz: f32, c: u32) -> Div {
    div()
        .text_size(px(sz))
        .line_height(px(sz + 5.))
        .text_color(rgb(c))
        .whitespace_nowrap()
        .child(t.into())
}
fn txt(x: f32, y: f32, w: f32, t: impl Into<SharedString>, sz: f32, c: u32) -> Div {
    at(x, y - 10., w, 20.)
        .flex()
        .items_center()
        .overflow_hidden()
        .child(label(t, sz, c).min_w_0().truncate())
}
fn center(x: f32, y: f32, w: f32, t: impl Into<SharedString>, sz: f32, c: u32) -> Div {
    txt(x - w / 2., y, w, t, sz, c).justify_center()
}
fn icon(x: f32, y: f32, t: &'static str, sz: f32, c: u32) -> Div {
    // Keep the icon's em box and line box concentric; do not crop larger
    // animated glyphs to a fixed 20px text row.
    let side = sz.ceil() + 6.;
    at(x - side / 2., y - side / 2., side, side)
        .flex()
        .items_center()
        .justify_center()
        .font_family(icon_face())
        .child(label(t, sz, c).line_height(px(sz)))
}
mod fonts;
use fonts::{icon_face, ui_face};
fn numeric(d:Div)->Div {
    static FEATURES: std::sync::OnceLock<FontFeatures> = std::sync::OnceLock::new();
    let mut face=font(ui_face());
    face.features=FEATURES.get_or_init(||FontFeatures(std::sync::Arc::new(vec![("tnum".into(),1)]))).clone();
    d.font(face)
}
fn strong(d: Div) -> Div {
    d.font_weight(FontWeight::SEMIBOLD)
}
fn button(x: f32, y: f32, w: f32, h: f32, t: impl Into<SharedString>, primary: bool) -> Div {
    panel(x, y, w, h, skin::button_radius().min(h/2.), if primary { TEAL } else { skin::DIALOG })
        .border_color(rgb(if primary { TEAL } else { 0xd6d6d6 }))
        .flex()
        .items_center()
        .justify_center().overflow_hidden().px(px(4.)).child(label(t, 12., if primary { ON_ACCENT } else { INK }).min_w_0().truncate().when(primary, |a| a.font_weight(FontWeight::SEMIBOLD)),
        )
}
// A synchronous Win32 file chooser pumps messages while GPUI still has
// the window/entity borrowed. Run the dialog on rfd's STA and only apply
// the result after returning to the owning window's event loop.
fn pick_path<T: 'static>(
    window: &mut Window,
    cx: &mut Context<T>,
    dialog: rfd::AsyncFileDialog,
    folder: bool,
    apply: impl FnOnce(&mut T, &std::path::Path, &mut Context<T>) + 'static,
) {
    // GPUI 0.2.2 implements HWND but panics on Windows display_handle().
    // rfd requests both, so provide the stateless Windows display directly.
    use raw_window_handle::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle};
    struct Owner<'a>(&'a Window);
    impl HasWindowHandle for Owner<'_> {
        fn window_handle(&self) -> Result<raw_window_handle::WindowHandle<'_>, HandleError> {
            HasWindowHandle::window_handle(self.0)
        }
    }
    impl HasDisplayHandle for Owner<'_> {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            Ok(DisplayHandle::windows())
        }
    }
    let dialog = dialog.set_parent(&Owner(window));
    cx.spawn_in(window, async move |weak, cx| {
        let selected = if folder {
            dialog.pick_folder().await
        } else {
            dialog.pick_file().await
        };
        if let Some(selected) = selected {
            let _ = weak.update_in(cx, |ui, _, cx| {
                apply(ui, selected.path(), cx);
                cx.notify();
            });
        }
    }).detach();
}

fn click<T: 'static>(
    d: Div,
    id: usize,
    cx: &mut Context<T>,
    f: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
) -> Stateful<Div> {
    // Keep the label opaque; give filled controls a quiet edge on hover.
    let mut d=d;
    let filled=d.style().background.is_some();
    let hover=if filled { d.hover(|s|s.border_color(rgb(SUB)).opacity(0.96)) }
        else {d.hover(|s|s.opacity(0.8))};
    press(hover,id,cx,f)
}
fn press<T:'static>(
    d:Div,id:usize,cx:&mut Context<T>,
    f:impl Fn(&mut T,&mut Window,&mut Context<T>)+'static,
)->Stateful<Div>{
    d.id(("control", id))
        .cursor_pointer()
        .active(|s|s.opacity(0.82))
        .on_click(cx.listener(move |s, _, w, c| {
            f(s, w, c);
            c.notify()
        }))
}
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Main,
    History,
    Settings,
    Wifi,
    Send,
}
use Page::*;
#[derive(Clone)]
struct Record {
    id: String,
    peer: String,
    name: String,
    detail: String,
    path: String,
    sent: bool,
    failed: bool,
    link: bool,
}
#[derive(Clone)]
struct Ui {
    edit: input::Edit,
    live: Option<live::Live>,
    state: live::Snapshot,
    tracks: motion::Tracks,
    panel: placement::Panel,
    prefs: identity::Profile,
    nav:navigation::Nav,
    race_nav:Option<bool>,
    app_fields: apps::Drafts,
    still: bool,
    options: Vec<bool>,

    page: Page,
    demo: bool,
    frozen: bool,
    mode: usize,
    tab: usize,
    banner: bool,
    folder: String,
    name: String,
    records: Vec<Record>,
    response: usize,
    scene: motion::Scene,
    start: Instant,
    scroll: ScrollHandle,
    glide: motion::Glide,
    thumb_drag: Option<pages::ThumbDrag>,
    peers: ScrollHandle,
    peer_glide: motion::Glide,
    #[cfg(test)]
    render_count:usize,
    frames: Option<Vec<Instant>>,
    sort: bool,
    quick_popup: Option<Instant>,
    wlan: wireless::Form,
    plugin_peer:Option<(String,String,f32,f32)>,
    recv_popup: Option<Instant>,
    contacts: bool,
    accent: String,
    hub: usize,
    tray: usize,
    float_choice: Option<&'static str>,
    offline: bool,
    finder_look: bool,
    language: String,
    sort_language: String,
    language_open: Option<u8>,
}
impl Ui {
    fn new(args: &[String]) -> Self {
        let has = |s: &str| args.iter().any(|v| v == s);
        let demo = has("--demo") || has("--snapshot") || has("--measure");
        let mut ui = Self {
            edit: Default::default(),
            live: None,
            state: Default::default(),
            tracks: Default::default(),
            panel: Default::default(),
            prefs: Default::default(),
            nav:Default::default(),
            race_nav:None,app_fields:Default::default(),
            still: has("--snapshot") || !motion::enabled(),
            options: if demo { vec![true; 14] } else { vec![] },
            page: if has("--history") {
                History
            } else if has("--settings") {
                Settings
            } else if has("--wifi") {
                Wifi
            } else if has("--send") {
                Send
            } else {
                Main
            },
            demo,
            frozen: has("--snapshot"),
            mode: if has("--list") {
                1
            } else if has("--grid") {
                2
            } else {
                0
            },
            tab: 0,
            banner: has("--snapshot") || (demo && has("--update-banner")),
            folder: String::new(),
            name: String::new(),
            records: vec![],
            response: if has("--receiving") { 1 } else { 0 },
            scene: Default::default(),
            start: Instant::now(),
            scroll: ScrollHandle::new(),
            glide: Default::default(),
            thumb_drag: None,
            peers: ScrollHandle::new(),
            peer_glide: Default::default(),
            #[cfg(test)]
            render_count:0,
            frames: (demo && has("--measure")).then(Vec::new),
            sort: false,
            quick_popup: None,
            wlan: Default::default(),
            plugin_peer:None,
            recv_popup: None,
            contacts: false,
            accent: if demo { "teal".into() } else { String::new() },
            hub: if has("--snapshot") { 2 } else { 0 },
            tray: 0,
            float_choice: None,
            offline: false,
            finder_look: false,
            language: "auto".into(),
            sort_language: "auto".into(),
            language_open: None,
        };
        if demo {
            if let Some(code)=args.iter().find_map(|arg| arg.strip_prefix("--locale=")){L::use_lang(code);}
            ui.state.themes = std::sync::Arc::new(skin::builtins());
            ui.state.accent = "teal".into();
            ui.state.system = (has("--dark"), 0x0067c0);
            if has("--dark") { ui.state.color_mode="dark".into(); }
            ui.state.materials = !ui.frozen && material::supported();
            if let Some(theme) = args.iter().find_map(|arg|arg.strip_prefix("--theme=")) {
                ui.state.accent = theme.to_owned();
            }
            ui.accent=ui.state.accent.clone();
            skin::activate(&ui.state);
            ui.fixture(ui.response);
            if has("--one-peer") {
                ui.state.devices.truncate(1);
                ui.tracks.clear();
                motion::sync(&mut ui.tracks, &ui.state.devices);
            }
            if has("--empty") { ui.state.devices.clear(); ui.state.files.clear(); }
            ui.state.wifi = wireless::example();
            ui.state.address = ("192.168.0.5".into(), "192.168.0.1".into());
            ui.folder = r"E:\nekodrop".into();
            ui.name = "DESKTOP-Q2D2CN4".into();
            for (peer, name, detail, sent, failed, link) in [
                (
                    "iPhone",
                    "IMG_0042.jpg".to_string(),
                    format!("{} · Live Photo · 3.3 MB · 14:37", L::f("hist.from", &[&"iPhone"])),
                    false,
                    false,
                    false,
                ),
                (
                    "iPhone",
                    "b23.tv/BV1xx411c7mD".to_string(),
                    format!("{} · 14:37", L::f("hist.from", &[&"iPhone"])),
                    false,
                    false,
                    true,
                ),
                (
                    "MacBook Air",
                    L::f("what.videos", &[&1]),
                    format!(
                        "{} · 14:37 · {}",
                        L::f("hist.from", &[&"MacBook Air"]),
                        L::t("main.incomplete")
                    ),
                    false,
                    true,
                    false,
                ),
                (
                    "iPad Pro",
                    "Plan.pdf".to_string(),
                    format!("{} · 1.2 MB · 14:37", L::f("hist.to", &[&"iPad Pro"])),
                    true,
                    false,
                    false,
                ),
            ] {
                ui.records.push(Record {
                    id: name.clone(),
                    peer: peer.into(),
                    name,
                    detail,
                    sent,
                    failed,
                    link,
                    path: String::new(),
                })
            }
        } else if let Ok(paths) = AppPaths::discover() {
            if let Ok(s) = SettingsRepository(paths.settings).load() {
                ui.folder = s.save_folder;
                ui.name = s.device_name;
                ui.sort = s.sort_received_files
            }
            ui.state.history = std::sync::Arc::new(TransferHistory::load(&paths.history));
            ui.records = ui
                .state
                .history
                .iter()
                .map(|r| Record {
                    id: r.id.clone(),
                    peer: r.peer.clone(),
                    name: r.name.clone(),
                    detail: format!(
                        "{} · {}",
                        if r.is_sent() {
                            L::f("hist.to", &[&r.peer])
                        } else {
                            L::f("hist.from", &[&r.peer])
                        },
                        nekodrop_core::history::TransferRecord::format_bytes(r.bytes)
                    ),
                    path: if r.is_link() {
                        r.url.clone()
                    } else {
                        r.primary_path().into()
                    },
                    sent: r.is_sent(),
                    failed: r.failed(),
                    link: r.is_link(),
                })
                .collect();
        }
        ui
    }
    fn open(&self, page: Page, cx: &mut App) {
        self.open_tab(page, None, cx)
    }
    fn open_tab(&self, page: Page, tab: Option<usize>, cx: &mut App) {
        let settings=match page {Settings=>Some(tab.unwrap_or(0)),Wifi=>Some(navigation::WIFI),_=>None};
        let page=if settings.is_some(){Main}else{page};
        if let Some(existing) = cx
            .windows()
            .iter()
            .filter_map(|h| h.downcast::<Ui>())
            .find(|h| h.read(cx).is_ok_and(|u| u.page == page))
        {
            let _ = existing.update(cx, |ui, w, cx| {
                if page==Main {
                    ui.navigate(settings,w,cx);
                }
                // Do not replay the reveal or move a panel the user already dragged.
                if page == Main && ui.panel.closing.is_some() {
                    return;
                }
                if page==Main{placement::show_main(w,cx)}else{w.activate_window()}
            });
            return;
        }
        let mut child = self.clone();
        child.page = page;
        child.nav=Default::default();
        child.scene=Default::default();
        if page==Main && !self.frozen{child.nav.hidden=placement::rail_hidden(self.demo);}
        child.scroll = ScrollHandle::new();
        child.peers = ScrollHandle::new();
        child.glide = Default::default();
        child.thumb_drag = None;
        child.peer_glide = Default::default();
        child.scene = Default::default();
        child.start = Instant::now();
        child.plugin_peer=None;
        child.recv_popup = None;
        child.quick_popup = None;
        child.language_open = None;
        child.tab = 0;
        let (w, h) = match page {
            Main if self.frozen => (
                if settings.is_some(){navigation::FULL}else{navigation::HOME},
                if self.response==0{1000.}else{700.}
            ),
            Main => placement::panel_size(self.demo,settings.is_some(),child.nav.hidden),
            Settings => unreachable!(),
            History => (520., 620.),
            Wifi => unreachable!(),
            Send => (440., 650.),
        };
        let (target, scale, edge) = placement::target(w, h, page == Main);
        let bounds = Bounds::new(
            point(
                px(target.left as f32 / scale),
                px(target.top as f32 / scale),
            ),
            size(
                px(target.width() as f32 / scale),
                px(target.height() as f32 / scale),
            ),
        );
        child.panel = placement::Panel::new(edge);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                show:page!=Main,
                titlebar: None,
                kind: if page == Main {
                    WindowKind::PopUp
                } else {
                    WindowKind::Normal
                },
                is_minimizable: false,
                is_resizable: false,
                ..Default::default()
            },
            move |win, cx| {
                placement::place(win, target);
                if page==Main{ placement::install_main(win,settings.is_some(),child.demo,child.nav.hidden); }
                else { placement::install_caption(win,false,false); }
                if page==Main{
                    if settings.is_some(){child.nav.from_settings(target,scale,edge,child.demo)}
                    placement::show_main(win,cx);
                }
                win.set_window_title(&if child.demo {
                    L::t("demo.windowTitle")
                } else {
                    "NekoDrop GPUI".to_owned()
                });
                #[cfg(test)]
                if let Ok(title)=std::env::var("NEKODROP_QA_TITLE"){win.set_window_title(&title);}
                cx.new(|cx| {
                    if page==Send {
                        if let Some(l)=child.live.clone(){
                            l.send(live::Action::SendVisible(true));
                            cx.on_release(move |_:&mut Ui,_|l.send(live::Action::SendVisible(false))).detach();
                        }
                    }
                    child.edit.init(cx,String::new());
                    child.prefs = Default::default();
                    if let Some(i)=settings{
                        if i==navigation::WIFI{child.begin_wireless(cx)}else{child.begin_editor(i,cx)}
                    }
                    child.watch(cx);
                    child
                })
            },
        )
        .unwrap();
    }
}
impl Render for Ui {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        { self.render_count+=1; }
        if self.page == Settings {
            self.bind_fields(w, cx);
        }
        let _geometry=skin::radius_scope(self.prefs.general.radius.unwrap_or(self.state.card_radius));
        self.glide.tick(&self.scroll, w);
        self.peer_glide.tick(&self.peers, w);
        if self.page==Wifi {
            let root=div().size_full().relative().font_family(ui_face()).text_color(rgb(INK));
            return self.wireless(root,w,cx);
        }
        if self.page==Settings{
            let root=div().size_full().relative().font_family(ui_face()).text_color(rgb(INK));
            let view=self.settings(root,w,cx);
            let view=self.radius_capture(view,cx);
            return self.track_thumb(view,cx)
        }
        if let Some(frames) = self.frames.as_mut() {
            let now = Instant::now();
            frames.push(now);
            if now.duration_since(frames[0]).as_secs_f32() > 5. {
                let mut ms: Vec<_> = frames
                    .windows(2)
                    .skip(12)
                    .map(|p| p[1].duration_since(p[0]).as_secs_f64() * 1000.)
                    .collect();
                if !ms.is_empty() {
                    ms.sort_by(f64::total_cmp);
                    println!(
                        "render intervals={}, avg_hz={:.1} p95_ms={:.2} max_ms={:.2}",
                        ms.len(),
                        ms.len() as f64 * 1000. / ms.iter().sum::<f64>(),
                        ms[ms.len() * 95 / 100],
                        ms[ms.len() - 1]
                    );
                }
                cx.quit();
            } else {
                w.request_animation_frame()
            }
        }
        if self.demo && self.response == 1 && !self.frozen {
            if self.start.elapsed().as_secs_f32() >= 3. {
                self.fixture(3);
            } else {
                w.request_animation_frame()
            }
        }
        if self.demo && self.response == 1 && !self.frozen && !self.state.devices.is_empty() {
            let pct =
                0.6 + 0.4 * ((self.start.elapsed().as_secs_f32() - 0.25) / 2.75).clamp(0., 1.);
            self.state.devices[0]["ask"]["progress"] = serde_json::json!(pct);
            self.state.devices[0]["ask"]["status"] =
                serde_json::json!(format!("{} · 46.2 MB/s", L::f("req.receivingPct", &[&pct])));
            motion::sync(&mut self.tracks, &self.state.devices);
        }
        let size = w.viewport_size();
        let width = if self.page==Main{self.nav.client.unwrap_or_else(||f32::from(size.width))}else{f32::from(size.width)};
        let height = f32::from(size.height);
        let (glyph, title): (&'static str, String) = match self.page {
            Main => ("\u{e93c}", "nekodrop".into()),
            History => ("\u{e81c}", L::t("hist.heading")),
            Settings => ("\u{e713}", L::t("set.heading")),
            Wifi => ("\u{e701}", "Wi-Fi".into()),
            Send => ("\u{e93c}", L::t("send.title")),
        };
        let mac=skin::mac() && matches!(self.page,Main|Settings);
        let title_x=if mac{126.}else if self.page==Main{72.}else{38.};
        let root = div()
            .size_full()
            .relative()
            .overflow_hidden()
            .text_color(rgb(INK))
            .font_family(ui_face())
            .child(
                at(
                    0.,
                    0.,
                    if self.page == Main { 66. } else { width - if mac {64.}else{42.} },
                    39.,
                )
                .when(self.page == Main, |v| v.left(px(title_x-2.)))
                .when(mac && self.page==Settings,|v|v.left(px(64.)))
                .window_control_area(WindowControlArea::Drag),
            )
            .when(self.page!=Main,|d|d.child(at(0.,39.,width,1.).bg(rgb(EDGE))))
            .child(if matches!(self.page, Main | Send) {
                if self.page == Main {
                    div()
                } else {
                    radar::mark(25., 19.5, TEAL)
                }
            } else {
                icon(title_x-16., 20., glyph, 14., INK)
            })
            .child(strong(txt(
                if self.page == Send { 42. } else { title_x },
                20.,
                180.,
                title,
                13.,
                INK,
            )))
            .when(!mac,|v|v.child(click(
                at(width - 40., 0., 40., 39.).child(icon(18., 20., "\u{e8bb}", 10., SUB)),
                1,
                cx,
                |s, w, cx| s.close_panel(w, cx),
            )));
        let mut root=root;
        if mac {
            for (i,(color,glyph)) in [(0xff5f57,"×"),(0xfebc2e,"−"),(0x28c840,"+")].into_iter().enumerate(){
                let dot=at(12.+i as f32*18.,14.,12.,12.).rounded_full().bg(gpui::rgb(color));
                root=if i==2 && self.page==Main{root.child(dot.opacity(0.45))}else{
                    root.child(click(dot.child(center(6.,6.,12.,glyph,10.,0x272727)
                        .opacity(0.).hover(|s|s.opacity(1.))),99810+i,cx,move|s,w,cx|{
                        if i==0||s.page==Main{s.close_panel(w,cx)}
                        else if i==1{w.minimize_window()}else{w.zoom_window()}
                    }))
                }
            }
        }
        let root = skin::stripe(root,width);
        let content = match self.page {
            Main => self.workspace(root,width,height,w,cx),
            Send => self.main_view(root, 440., height, w, cx),
            History => self.history(root, w, cx),
            Settings => unreachable!(),
            Wifi => unreachable!(),
        };
        let content = if self.page == Main {
            let content=self.status_button(content,cx);
            let content=self.appearance_button(content,width,cx);
            self.quick_menu(self.receive_menu(content, w, cx), w, cx)
        } else {
            content
        };
        #[cfg(test)]
        let content=content.when(self.demo && self.page==Main,|d|d.child(
            at(70.,110.,28.,28.).id("test-drag-source")
                .on_drag(ExternalPaths::default(),|paths,_,_,cx|cx.new(|_|paths.clone()))
        ));
        let content=self.peer_options(content,width,height,cx);
        let content = self.note(content, width, cx);
        let background=material::root(w,cx,matches!(self.page,Main|Send));
        let content=self.panel_frame(content,w).bg(background);
        let content = self.track_thumb(content, cx);
        if self.nav.tab.is_none() && matches!(self.page, Main | Send) {
            // MainWindow.xaml.cs:352 / SendWindow.xaml.cs:74 bind Ctrl+V to paste.
            content.on_key_down(cx.listener(|s, e: &KeyDownEvent, _w, cx| {
                if e.keystroke.modifiers.control && e.keystroke.key == "v" {
                    s.paste();
                    cx.stop_propagation();
                }
            }))
        } else {
            content
        }
    }
}
fn send_args(args:&[String])->(bool,Vec<String>){
    let pos=args.iter().position(|arg|arg=="--send");
    let files=args.iter().skip(pos.map_or(0,|i|i+1))
        .filter(|arg|!arg.starts_with("--") && (std::path::Path::new(arg).exists()
            || nekodrop_core::history::TransferHistory::is_web_url(arg)))
        .cloned().collect();
    (pos.is_some(),files)
}
fn main() {
    let mut launch = std::env::args().skip(1).collect::<Vec<_>>();
    match commands::handle(&mut launch) {
        Ok(true) => return,
        Ok(false) => {}
        Err(e) => {
            eprintln!("NekoDrop: {e}");
            std::process::exit(1)
        }
    }
    if launch.is_empty() {
        launch.extend(nekodrop_win_shell::shell_reg::shared_files())
    }
    let from_toast = launch.iter().any(|a| a.starts_with("nekodrop:"));
    let background = from_toast || launch.iter().any(|a| a == "--background");
    let mut args = vec![String::from("nekodrop")];
    args.extend(launch);
    let mut ui = Ui::new(&args);
    let (tx, rx) = std::sync::mpsc::channel();
    let mut engine = None;
    let mut guard = None;
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if !ui.demo && !args.iter().any(|a| a == "--local") {
        use nekodrop_win_shell::single_instance::*;
        match acquire_or_forward(&args[1..]) {
            Ok(SingleInstanceOutcome::Primary(g)) => guard = Some(g),
            Ok(SingleInstanceOutcome::ForwardedToExisting) => return,
            Err(e) => {
                if !background {
                    rfd::MessageDialog::new()
                        .set_title("NekoDrop")
                        .set_description(L::f("err.singleInstance", &[&e]))
                        .show();
                }
                return;
            }
        }
        let (l, thread) = live::Live::start();
        let launch = tx.clone();
        spawn_arg_pipe_listener(default_pipe_name(), stop.clone(), move |args| {
            let _ = launch.send(nekodrop_win_shell::contract::ShellEvent::SecondInstanceArgs(args));
        });
        ui.live = Some(l.clone());
        let (send,files)=send_args(&args[1..]);
        if from_toast {
            let _ = tx.send(nekodrop_win_shell::contract::ShellEvent::SecondInstanceArgs(args[1..].to_vec()));
        } else if !files.is_empty() {
            l.send(live::Action::Explorer(files,send));
            ui.page = Send
        }
        engine = Some((l, thread))
    }
    if !ui.demo {
        ui.state = live::startup_appearance();
    }
    Application::new().run(move |cx| {
        // Activate the saved palette on the UI thread before creating any
        // windows. The live snapshot will keep it in sync after startup.
        if !ui.demo {
            skin::activate(&ui.state);
        }
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();

        if let Err(e) = shell::start(&ui, cx, tx, rx) {
            ui.state.error = e
        }
        if !background || cx.windows().is_empty() {
            let preview=ui.demo && args.windows(2).find(|a|a[0]=="--app-page").is_some_and(|a|{
                let path=std::path::Path::new(&a[1]);
                if !path.metadata().is_ok_and(|m|m.is_file()&&m.len()<=65536){return false}
                let Some(page)=std::fs::read(path).ok().and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok())else{return false};
                ui.state.apps.mount("plugin:preview","Preview",&page,false).is_ok()
            });
            if preview{ui.open_tab(Settings,Some(apps::FIRST),cx)}
            else if ui.demo && args.iter().any(|a|a=="--mcp-page"){if args.iter().any(|a|a=="--mcp-active"){ui.state.mcp.enabled=true;ui.state.mcp.write=true;}ui.open_tab(Settings,Some(8),cx)}else{ui.open(ui.page, cx);}
            cx.activate(true);
        }
    });
    stop.store(true, std::sync::atomic::Ordering::Release);
    if let Some((l, thread)) = engine {
        l.send(live::Action::Stop);
        let _ = thread.join();
    }
    drop(guard);
}

mod client;
mod commands;
mod finder;
mod input;
mod live;
mod mcp;
mod apps;
mod race;
mod motion;
mod nearby;
mod preferences;
mod radio;
mod shell;
mod wireless;
mod xiaomi_panel;
mod xiaomi_share;
