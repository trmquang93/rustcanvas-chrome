//! Each piece drawn through the real runtime: what is painted, where, and what a tap, a drag or a screen reader gets.

use rustcanvas::{App, Cx, DrawCmd, Env, Insets, Phase, Rect, Runtime, Ui};
use rustcanvas_chrome::*;

#[derive(Clone, Debug, PartialEq)]
enum Act {
    Back,
    Tab(usize),
}

#[derive(Default)]
struct Demo {
    page: u8,
    subtitle: bool,
    progress: f32,
    went_back: u32,
    tab: usize,
    content: std::cell::Cell<Rect>,
    collapse: std::cell::Cell<Option<Collapse>>,
}

const BARS: u8 = 0;
const TABS: u8 = 1;
const PARALLAX: u8 = 2;
const LABELS: [&str; 3] = ["Home", "A much longer label", "Me"];

impl App for Demo {
    type Action = Act;

    fn new(_env: &Env) -> Self {
        Demo::default()
    }

    fn action_id(action: &Act) -> String {
        format!("{action:?}")
    }

    fn parse_action(id: &str) -> Option<Act> {
        (id == "Back").then_some(Act::Back)
    }

    fn view(&self, ui: &mut Ui<Act>) {
        match self.page {
            BARS => {
                let sub = self.subtitle.then_some("Under it");
                let y = inline_bar(ui, "Title", sub, Act::Back, "Go back", &BarStyle::LIGHT);
                large_title(ui, "Big", Rect::new(20.0, y, 353.0, 400.0));
                collapsed_bar(ui, "Collapsed", self.progress, &BarStyle::LIGHT);
            }
            TABS => {
                let tabs: Vec<Tab<Act>> = LABELS
                    .iter()
                    .enumerate()
                    .map(|(i, &label)| Tab {
                        label,
                        icon: "dot",
                        action: Act::Tab(i),
                        selected: i == self.tab,
                    })
                    .collect();
                let content = tab_bar(ui, &tabs, &TabStyle::LIGHT);
                self.content.set(content);
            }
            _ => {
                let area = ui.safe;
                parallax_list(
                    ui,
                    "list",
                    area,
                    100.0,
                    300.0,
                    1200.0,
                    |ui, r| ui.fill(Rect::new(r.x, r.y, r.w, 40.0), 0.0, 0xFF11_1111),
                    |ui, r, c| {
                        self.collapse.set(Some(c));
                        ui.fill(r, 0.0, 0xFF22_2222);
                    },
                );
            }
        }
    }

    fn update(&mut self, action: Act, _cx: &mut Cx) {
        match action {
            Act::Back => self.went_back += 1,
            Act::Tab(i) => self.tab = i,
        }
    }
}

type Rt = Runtime<Demo>;

const PHONE: Insets = Insets {
    top: 59.0,
    left: 0.0,
    bottom: 34.0,
    right: 0.0,
};

fn start(set: impl FnOnce(&mut Demo)) -> Rt {
    let mut rt = Rt::new(std::env::temp_dir().to_str().unwrap());
    rt.resize(393.0, 852.0, PHONE);
    set(&mut rt.app);
    rt.frame();
    rt
}

fn texts(rt: &mut Rt) -> Vec<(String, f32, bool)> {
    rt.frame()
        .cmds
        .iter()
        .filter_map(|c| match c {
            DrawCmd::Text {
                text, size, bold, ..
            } => Some((text.clone(), *size, *bold)),
            _ => None,
        })
        .collect()
}

fn backdrops(rt: &mut Rt) -> Vec<(f32, f32, f32, f32)> {
    rt.frame()
        .cmds
        .iter()
        .filter_map(|c| match *c {
            DrawCmd::Backdrop { x, y, w, h, .. } => Some((x, y, w, h)),
            _ => None,
        })
        .collect()
}

fn hits(rt: &mut Rt) -> Vec<(Act, Rect)> {
    rt.frame()
        .hits
        .iter()
        .map(|h| (h.action().unwrap().clone(), h.rect))
        .collect()
}

fn tap(rt: &mut Rt, x: f32, y: f32) {
    rt.pointer(Phase::Down, x, y);
    rt.clock.skip(50);
    rt.pointer(Phase::Up, x, y);
    rt.frame();
}

#[test]
fn the_back_button_sits_under_the_status_bar_and_goes_back() {
    let mut rt = start(|_| {});
    let back = hits(&mut rt)[0].1;
    assert_eq!((back.x, back.y, back.w, back.h), (20.0, 59.4, 44.0, 44.0));
    let labels: Vec<_> = rt
        .frame()
        .nodes
        .iter()
        .filter_map(|n| n.label.clone())
        .collect();
    assert!(labels.contains(&"Go back".to_string()), "{labels:?}");
    tap(&mut rt, 42.0, 80.0);
    assert_eq!(rt.app.went_back, 1);
}

#[test]
fn a_subtitle_stacks_under_a_bigger_title() {
    let plain = texts(&mut start(|_| {}));
    assert_eq!(plain[0], ("Title".into(), 17.0, true));
    let two = texts(&mut start(|d| d.subtitle = true));
    assert_eq!(two[0], ("Title".into(), 18.0, true));
    assert_eq!(two[1], ("Under it".into(), 12.0, false));
}

#[test]
fn the_large_title_is_34_point_bold() {
    let t = texts(&mut start(|_| {}));
    assert!(t.contains(&("Big".into(), 34.0, true)), "{t:?}");
}

#[test]
fn the_collapsed_bar_appears_only_once_the_title_has_started_to_leave() {
    let mut rest = start(|_| {});
    assert!(backdrops(&mut rest).is_empty());
    assert!(!texts(&mut rest).iter().any(|t| t.0 == "Collapsed"));
    let mut gone = start(|d| d.progress = 1.0);
    assert_eq!(backdrops(&mut gone), vec![(0.0, 0.0, 393.0, 111.4)]);
    assert!(texts(&mut gone).iter().any(|t| t.0 == "Collapsed"));
}

#[test]
fn title_collapse_starts_after_8_points_and_ends_28_later() {
    assert_eq!(title_collapse(-20.0), 0.0);
    assert_eq!(title_collapse(8.0), 0.0);
    assert_eq!(title_collapse(22.0), 0.5);
    assert_eq!(title_collapse(36.0), 1.0);
    assert_eq!(title_collapse(400.0), 1.0);
}

#[test]
fn the_tab_bar_floats_above_the_home_indicator_or_the_edge() {
    assert_eq!(tab_bar_gap(34.0), 21.0);
    assert_eq!(tab_bar_gap(20.0), 12.0);
    assert_eq!(tab_bar_gap(0.0), 12.0);
    let mut rt = start(|d| d.page = TABS);
    assert_eq!(backdrops(&mut rt), vec![(21.0, 769.0, 351.0, 62.0)]);
    let content = rt.app.content.get();
    assert_eq!(content.bottom(), 769.0 - 16.0);
}

#[test]
fn a_tab_is_as_wide_as_its_label_and_a_tap_selects_it() {
    let mut rt = start(|d| d.page = TABS);
    let tabs = hits(&mut rt);
    assert_eq!(tabs.len(), 3);
    assert!(tabs[1].1.w > tabs[0].1.w);
    assert_eq!(tabs[0].1.w, tabs[2].1.w, "short labels share a minimum");
    let (x, y) = tabs[1].1.center();
    tap(&mut rt, x, y);
    assert_eq!(rt.app.tab, 1);
    let bold: Vec<_> = texts(&mut rt).into_iter().filter(|t| t.2).collect();
    assert_eq!(bold.len(), 1);
    assert_eq!(bold[0].0, LABELS[1]);
}

#[test]
fn the_keyboard_covers_the_tab_bar_instead_of_lifting_it() {
    let mut rt = start(|d| d.page = TABS);
    let before = backdrops(&mut rt);
    rt.set_keyboard_height(336.0);
    assert_eq!(backdrops(&mut rt), before);
    assert_eq!(rt.app.content.get().bottom(), 852.0 - 336.0 - 16.0);
}

#[test]
fn collapse_shrinks_the_header_to_its_minimum() {
    let at = |o| collapse(o, 100.0, 300.0);
    assert_eq!((at(-10.0).height, at(-10.0).progress), (300.0, 0.0));
    assert_eq!((at(50.0).height, at(50.0).progress), (250.0, 0.25));
    assert_eq!((at(500.0).height, at(500.0).progress), (100.0, 1.0));
}

fn drag_up(rt: &mut Rt, dy: f32) {
    rt.pointer(Phase::Down, 200.0, 600.0);
    for i in 1..=10 {
        rt.clock.skip(16);
        rt.pointer(Phase::Move, 200.0, 600.0 - dy * i as f32 / 10.0);
        rt.frame();
    }
    // hold still so the release has no fling speed
    for _ in 0..10 {
        rt.clock.skip(16);
        rt.pointer(Phase::Move, 200.0, 600.0 - dy);
        rt.frame();
    }
}

fn release(rt: &mut Rt, dy: f32) {
    rt.pointer(Phase::Up, 200.0, 600.0 - dy);
    for _ in 0..200 {
        rt.clock.skip(16);
        rt.frame();
    }
}

#[test]
fn the_header_follows_a_drag_and_snaps_at_half_the_range() {
    let mut rt = start(|d| d.page = PARALLAX);
    assert_eq!(rt.app.collapse.get().unwrap().height, 300.0);
    let first_row = rt.frame().cmds.iter().find_map(|c| match *c {
        DrawCmd::RoundRect {
            y,
            color: 0xFF11_1111,
            ..
        } => Some(y),
        _ => None,
    });
    assert_eq!(first_row, Some(59.0 + 300.0 + PARALLAX_GAP));

    drag_up(&mut rt, 60.0);
    let held = rt.app.collapse.get().unwrap();
    assert!(held.progress > 0.0 && held.progress < 0.5, "{held:?}");
    release(&mut rt, 60.0);
    assert_eq!(rt.app.collapse.get().unwrap().height, 300.0, "springs open");

    drag_up(&mut rt, 160.0);
    release(&mut rt, 160.0);
    assert_eq!(rt.app.collapse.get().unwrap().height, 100.0, "snaps closed");
}
