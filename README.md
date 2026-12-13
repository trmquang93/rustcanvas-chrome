# rustcanvas-chrome

iOS-style screen chrome for [rustcanvas](https://github.com/trmquang93/rustcanvas) apps: the round back button and the
inline navigation bar, the large title and the frosted bar it collapses into, the floating glass tab bar, and a list
under a collapsing (parallax) header. It is plain Rust drawing over `Ui<A>`, so it needs no native code on iOS or
Android; the frost is the engine's `Ui::backdrop`.

## Install

```toml
[dependencies]
rustcanvas = "0.2"
rustcanvas-chrome = "0.1"
```

## Use

The app owns every string, colour and image name.

```rust
use rustcanvas::Ui;
use rustcanvas_chrome::*;

#[derive(Clone, PartialEq)]
enum Action {
    Back,
    Home,
    Settings,
}

/// A root screen with a large title that collapses, over the tab bar.
fn root(ui: &mut Ui<Action>) {
    let safe = ui.safe;
    let pad_bottom = ui.viewport.bottom() - tab_bar_rect(ui).y;
    ui.scroll_area_padded_bare("list", safe, 0.0, pad_bottom, 1200.0, |ui, c| {
        large_title(ui, "Settings", c);
    });
    let offset = ui.scroll_offsets.get("list").copied().unwrap_or(0.0);
    collapsed_bar(ui, "Settings", title_collapse(offset), &BarStyle::LIGHT);

    let tabs = [
        Tab { label: "Home", icon: "house", action: Action::Home, selected: false },
        Tab { label: "Settings", icon: "gear", action: Action::Settings, selected: true },
    ];
    tab_bar(ui, &tabs, &TabStyle::LIGHT);
}

/// A pushed screen.
fn detail(ui: &mut Ui<Action>) {
    let _content_y = inline_bar(ui, "Detail", None, Action::Back, "Back", &BarStyle::LIGHT);
}
```

The back chevron (`BarStyle::back_image`) and the tab icons are image names your app registers; the crate ships none.

## Pieces

| Function | Draws |
|-|-|
| `back_button` | the round back button of a pushed screen |
| `inline_bar` | the back button and a centred title, with an optional subtitle |
| `large_title` | a tab root's 34 pt title |
| `collapsed_bar` | the frosted band and inline title once a large title has scrolled away (`title_collapse`) |
| `tab_bar` | the floating glass capsule; `tab_bar_rect` / `tab_bar_gap` say where it sits |
| `parallax_list` | a list under a header that shrinks as it scrolls and snaps at half way |

Scrolling rows under the bar is the app's job: draw the bar after the content, and pad the scroll area by
`viewport.bottom() - tab_bar_rect(ui).y` so the last row rests above it.

## Test

```sh
cargo test && cargo fmt --check && cargo clippy --all-targets -- -D warnings
```

## Licence

MIT or Apache-2.0, at your option.
