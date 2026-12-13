//! iOS-style screen chrome for [rustcanvas](https://github.com/trmquang93/rustcanvas) apps: the round back button and
//! the inline navigation bar, the large title and the frosted bar it collapses into, the floating glass tab bar, and a
//! list under a collapsing (parallax) header.
//!
//! It is plain drawing over [`Ui`], so it needs no native code. The app owns every string, colour and image name; the
//! sizes are those of iOS 26 on a 430 x 932 pt screen. Text and accent colours that are not in a style come from
//! `ui.theme`.

use rustcanvas::theme::with_alpha;
use rustcanvas::{DrawCmd, Rect, TextAlign, Ui};

// ---- navigation bars -------------------------------------------------------------------------------------------------

/// How the navigation bar looks: the round back button, the inline title and the collapsed bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarStyle {
    /// Where the 44 pt bar starts, under the top safe inset.
    pub top: f32,
    /// The ring around the back button.
    pub button_rim: u32,
    pub button_face: u32,
    pub button_icon: u32,
    /// The image of the back chevron and the side of the square it is drawn in.
    pub back_image: &'static str,
    pub back_side: f32,
    pub title: u32,
    pub subtitle: u32,
    /// The ground of the screen, which tints the collapsed bar.
    pub ground: u32,
    /// Gaussian sigma (pt) of the collapsed bar's frost.
    pub blur: f32,
}

impl BarStyle {
    pub const LIGHT: BarStyle = BarStyle {
        top: 0.4,
        button_rim: 0xFFE3E3E3,
        button_face: 0xFFFCFCFC,
        button_icon: 0xFF000000,
        back_image: "chevron_left",
        back_side: 27.2,
        title: 0xFF000000,
        subtitle: 0xFF8E8E93,
        ground: 0xFFF2F2F7,
        blur: 12.0,
    };

    pub const DARK: BarStyle = BarStyle {
        button_rim: 0xFF3A3A3C,
        button_face: 0xFF2C2C2E,
        button_icon: 0xFFFFFFFF,
        title: 0xFFFFFFFF,
        ground: 0xFF000000,
        ..BarStyle::LIGHT
    };
}

fn back_rect<A: Clone + PartialEq>(ui: &Ui<A>, style: &BarStyle) -> Rect {
    Rect::new(ui.safe.x + 20.0, ui.safe.y + style.top, 44.0, 44.0)
}

/// An image centred at `c` in a square of side `side`.
fn symbol<A: Clone + PartialEq>(ui: &mut Ui<A>, name: &str, c: (f32, f32), side: f32, color: u32) {
    ui.image(
        name,
        Rect::new(c.0 - side / 2.0, c.1 - side / 2.0, side, side),
        color,
    );
}

/// The round back button at the top left of a pushed screen; `label` is what a screen reader says. Returns its rect.
pub fn back_button<A: Clone + PartialEq>(
    ui: &mut Ui<A>,
    action: A,
    label: &str,
    style: &BarStyle,
) -> Rect {
    let back = back_rect(ui, style);
    ui.fill(back.inset(-0.5), 22.5, style.button_rim);
    ui.fill(back, 22.0, style.button_face);
    symbol(
        ui,
        style.back_image,
        back.center(),
        style.back_side,
        style.button_icon,
    );
    ui.hit_labeled(back, label, action);
    back
}

/// The height of one line of text of this size.
fn line_height(size: f32) -> f32 {
    (size * 1.19).ceil()
}

/// The text size that fits `title` in `width`, between `floor` and `max`.
fn fit(title: &str, width: f32, max: f32, floor: f32) -> f32 {
    max.min(width / (title.chars().count().max(1) as f32 * 0.6))
        .max(floor)
}

/// The inline bar: the back button and a centred title on one row. With a subtitle the two are stacked (18 pt bold over
/// 12 pt) and centred on the bar; without one the title is 17 pt. Returns the y where the content may start.
pub fn inline_bar<A: Clone + PartialEq>(
    ui: &mut Ui<A>,
    title: &str,
    subtitle: Option<&str>,
    action: A,
    back_label: &str,
    style: &BarStyle,
) -> f32 {
    let back = back_button(ui, action, back_label, style);
    let (x, w) = (ui.safe.x + 84.0, ui.safe.w - 2.0 * 84.0);
    match subtitle {
        Some(sub) => {
            let size = fit(title, w, 18.0, 12.0);
            let (th, sh, gap) = (line_height(18.0), line_height(12.0), 4.0);
            let top = back.center().1 - (th + gap + sh) / 2.0;
            ui.text(
                title,
                Rect::new(x, top, w, th),
                size,
                true,
                style.title,
                TextAlign::Center,
            );
            ui.text(
                sub,
                Rect::new(x, top + th + gap, w, sh),
                12.0,
                false,
                style.subtitle,
                TextAlign::Center,
            );
        }
        None => ui.text(
            title,
            Rect::new(x, back.y, w, back.h),
            fit(title, w, 17.0, 12.0),
            true,
            style.title,
            TextAlign::Center,
        ),
    }
    back.bottom() + 8.0
}

/// A tab root's large title (34 pt bold) at the top of `area`; returns the y below it.
pub fn large_title<A: Clone + PartialEq>(ui: &mut Ui<A>, title: &str, area: Rect) -> f32 {
    let text = ui.theme.text;
    ui.text(
        title,
        Rect::new(area.x + 4.0, area.y + 8.0, area.w - 8.0, 44.0),
        34.0,
        true,
        text,
        TextAlign::Left,
    );
    area.y + 60.0
}

/// How far a large title has collapsed into the bar for a scroll offset: 0 at rest, 1 once it has left under the bar.
pub fn title_collapse(offset: f32) -> f32 {
    const START: f32 = 8.0;
    const RANGE: f32 = 28.0;
    ((offset - START) / RANGE).clamp(0.0, 1.0)
}

/// The bar of a screen whose large title scrolled away: a frosted band over the status bar and the bar row, and the
/// inline title fading in. `progress` is [`title_collapse`]. Draw it after the scrolling list and before the back button.
pub fn collapsed_bar<A: Clone + PartialEq>(
    ui: &mut Ui<A>,
    title: &str,
    progress: f32,
    style: &BarStyle,
) {
    let p = progress;
    if p <= 0.0 {
        return;
    }
    let bg = style.ground;
    let v = ui.viewport;
    let band = Rect::new(v.x, v.y, v.w, ui.safe.y + style.top + 44.0 + 8.0);
    let tint = with_alpha(bg, 0.55 * p);
    ui.backdrop(
        band,
        0.0,
        style.blur,
        tint,
        with_alpha(bg, 0.0),
        with_alpha(bg, 0.92 * p),
    );
    let (x, w) = (ui.safe.x + 84.0, ui.safe.w - 2.0 * 84.0);
    let size = fit(title, w, 17.0, 12.0);
    let mark = ui.mark();
    ui.text(
        title,
        Rect::new(x, ui.safe.y + style.top, w, 44.0),
        size,
        true,
        style.title,
        TextAlign::Center,
    );
    ui.transform_since(mark, 0.0, 0.0, p);
}

// ---- tab bar ---------------------------------------------------------------------------------------------------------

/// One item of the tab bar.
pub struct Tab<'a, A> {
    pub label: &'a str,
    /// Image name, drawn over the label.
    pub icon: &'a str,
    pub action: A,
    pub selected: bool,
}

/// How the floating tab bar looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabStyle {
    /// The faint ring of shadow around the capsule.
    pub halo: u32,
    /// The glass: tint over the blurred content, rim, and the body a host that cannot blur paints instead.
    pub tint: u32,
    pub edge: u32,
    pub fallback: u32,
    /// Gaussian sigma (pt) of the glass.
    pub blur: f32,
    /// Icon and label of the selected item and of the others.
    pub selected: u32,
    pub normal: u32,
    /// The pill behind the selected item.
    pub pill: u32,
    /// Side of the square an icon is drawn in.
    pub icon_side: f32,
}

impl TabStyle {
    pub const LIGHT: TabStyle = TabStyle {
        halo: 0x0A000000,
        tint: 0x73FFFFFF,
        edge: 0xCCFFFFFF,
        fallback: 0xF8FCFCFC,
        blur: 12.0,
        selected: 0xFF007AFF,
        normal: 0xFF000000,
        pill: 0x14000000,
        icon_side: 35.2,
    };

    pub const DARK: TabStyle = TabStyle {
        halo: 0x40000000,
        tint: 0x801C1C1E,
        edge: 0x29FFFFFF,
        fallback: 0xF22C2C2E,
        normal: 0xFFFFFFFF,
        pill: 0x14FFFFFF,
        ..TabStyle::LIGHT
    };
}

/// The capsule's gap to the bottom of the screen: 21 pt above the edge over a 34 pt home indicator, 12 pt without one.
pub fn tab_bar_gap(inset_bottom: f32) -> f32 {
    if inset_bottom > 0.0 {
        (inset_bottom - 13.0).max(12.0)
    } else {
        12.0
    }
}

/// Where the floating tab bar capsule sits: 21 pt from the sides, 62 pt tall, [`tab_bar_gap`] above the screen edge.
/// Screens that pad their content for the bar ask this. The keyboard does not lift it (it covers it, as on iOS).
pub fn tab_bar_rect<A: Clone + PartialEq>(ui: &Ui<A>) -> Rect {
    Rect::new(
        21.0,
        ui.viewport.bottom() - tab_bar_gap(ui.bar_inset()) - 62.0,
        ui.viewport.w - 42.0,
        62.0,
    )
}

/// A floating glass capsule with icon over label; items are as wide as their labels. Draw it after the content that
/// scrolls under it. Returns the content area above the capsule (or above the keyboard), inset by 16 pt.
pub fn tab_bar<A: Clone + PartialEq>(
    ui: &mut Ui<A>,
    tabs: &[Tab<'_, A>],
    style: &TabStyle,
) -> Rect {
    let bar = tab_bar_rect(ui);
    ui.fill(bar.inset(-3.0), 34.0, style.halo);
    // The rim is the glass edge, not a separate fill (a fill would be blurred in).
    ui.backdrop(
        bar,
        31.0,
        style.blur,
        style.tint,
        style.edge,
        style.fallback,
    );
    let weights: Vec<f32> = tabs
        .iter()
        .map(|t| (t.label.chars().count() as f32 * 6.3).max(44.0) + 20.0)
        .collect();
    let total: f32 = weights.iter().sum();
    let inner = Rect::new(bar.x + 4.0, bar.y + 4.0, bar.w - 8.0, bar.h - 8.0);
    let mut x = inner.x;
    for (tab, weight) in tabs.iter().zip(weights) {
        let col = Rect::new(x, inner.y, inner.w * weight / total, inner.h);
        x += col.w;
        let color = if tab.selected {
            style.selected
        } else {
            style.normal
        };
        // an invisible fill so the tappable region is also a drawn rectangle
        ui.fill(
            col,
            col.h / 2.0,
            if tab.selected {
                style.pill
            } else {
                with_alpha(color, 0.0)
            },
        );
        symbol(
            ui,
            tab.icon,
            (col.x + col.w / 2.0, col.y + 19.0),
            style.icon_side,
            color,
        );
        ui.text(
            tab.label,
            Rect::new(col.x, col.y + 33.0, col.w, 16.0),
            12.0,
            tab.selected,
            color,
            TextAlign::Center,
        );
        ui.hit_labeled(col, tab.label, tab.action.clone());
    }
    // with the keyboard up the bar is behind it: the content ends at the keyboard, not at the hidden bar
    Rect::new(
        ui.safe.x,
        ui.safe.y,
        ui.safe.w,
        (bar.y.min(ui.safe.bottom()) - ui.safe.y).max(0.0),
    )
    .inset(16.0)
}

// ---- parallax list ---------------------------------------------------------------------------------------------------

/// Space between the expanded header and the first row of a [`parallax_list`].
pub const PARALLAX_GAP: f32 = 20.0;

/// The state of a collapsing header: the list's scroll offset, the header's height and the progress 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collapse {
    pub offset: f32,
    pub height: f32,
    pub progress: f32,
}

/// A header of `max` points that shrinks to `min` as the list scrolls `max - min` points, then stays.
pub fn collapse(offset: f32, min: f32, max: f32) -> Collapse {
    let range = (max - min).max(1.0);
    let height = if offset <= 0.0 {
        max
    } else {
        (max - offset).max(min)
    };
    Collapse {
        offset,
        height,
        progress: (offset / range).clamp(0.0, 1.0),
    }
}

/// A list under a collapsing header. `list` draws the rows into the rect it is given (`max` + [`PARALLAX_GAP`] below the
/// top of `area`, `list_h` tall); `header` draws into its current rect, on `ui.theme.bg`, clipped and over the list. The
/// scroll area `id` snaps at half the collapse range.
#[allow(clippy::too_many_arguments)]
pub fn parallax_list<A: Clone + PartialEq>(
    ui: &mut Ui<A>,
    id: &str,
    area: Rect,
    min: f32,
    max: f32,
    list_h: f32,
    list: impl FnOnce(&mut Ui<A>, Rect),
    header: impl FnOnce(&mut Ui<A>, Rect, Collapse),
) {
    let spacer = max + PARALLAX_GAP;
    ui.snap_scroll(id, max - min);
    let mut seen = 0.0;
    ui.scroll_area(id, area, spacer + list_h, |ui, content| {
        seen = area.y - content.y;
        list(
            ui,
            Rect::new(content.x, content.y + spacer, content.w, list_h),
        );
    });
    let c = collapse(seen, min, max);
    let r = Rect::new(area.x, area.y, area.w, c.height);
    let bg = ui.theme.bg;
    ui.fill(r, 0.0, bg);
    ui.cmds.push(DrawCmd::PushClip {
        x: r.x,
        y: r.y,
        w: r.w,
        h: r.h,
    });
    header(ui, r, c);
    ui.cmds.push(DrawCmd::PopClip);
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
