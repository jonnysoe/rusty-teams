use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Disableable as _, TitleBar, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::widgets::icon;
use crate::app_state::Mode;
use crate::appearance::AppIcon;
use crate::i18n::tr;
use crate::theme;
use crate::updater::UpdateStatus;

pub const TITLE_BAR_HEIGHT: f32 = 48.;
const SEARCH_WIDTH: f32 = 470.;
const SEARCH_MIN_WIDTH: f32 = 240.;
const SEARCH_MIN_VISIBLE_WIDTH: f32 = 36.;
const SEARCH_HEIGHT: f32 = 32.;
const SEARCH_GAP: f32 = 8.;
const NAVIGATION_BUTTON_SIZE: f32 = 32.;
const NAVIGATION_BUTTON_GAP: f32 = 4.;
const NAVIGATION_WIDTH: f32 = NAVIGATION_BUTTON_SIZE * 2. + NAVIGATION_BUTTON_GAP;
const SHORTCUT_MIN_WIDTH: f32 = 200.;
const SHORTCUT_HINT: &str = "Ctrl K";
const APP_ICON_SIZE: f32 = 18.;
/// Frame of one macOS traffic light button (14 x 14 since macOS 26).
const TRAFFIC_LIGHT_SIZE: f32 = 14.;
const TRAFFIC_LIGHT_LEFT: f32 = 9.;
/// Left inset that clears the macOS traffic lights in a window opened with [`window_options`].
/// The same 80 px the title bar keeps free on macOS (`TITLE_BAR_LEFT_PADDING` in gpui-component).
pub const TRAFFIC_LIGHTS_INSET: f32 = 80.;

/// Base options for a window that renders a [`TitleBar`] of [`TITLE_BAR_HEIGHT`], with the macOS traffic lights centered in it.
pub fn window_options() -> WindowOptions {
    let mut options = TitleBar::window_options();
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.traffic_light_position = Some(point(
            px(TRAFFIC_LIGHT_LEFT),
            px((TITLE_BAR_HEIGHT - TRAFFIC_LIGHT_SIZE) / 2.),
        ));
    }
    // GPUI asks for server decorations by default. GNOME has none and falls back to the
    // client side, but KWin grants them and stacks its own title bar above ours.
    #[cfg(target_os = "linux")]
    {
        options.window_decorations = Some(WindowDecorations::Client);
    }
    options
}

pub fn app_icon_image(app_icon: AppIcon) -> Arc<Image> {
    static IMAGES: [OnceLock<Arc<Image>>; AppIcon::ALL.len()] =
        [const { OnceLock::new() }; AppIcon::ALL.len()];
    let index = AppIcon::ALL
        .iter()
        .position(|candidate| *candidate == app_icon)
        .unwrap_or(0);
    IMAGES[index]
        .get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Png, app_icon.png().to_vec())))
        .clone()
}

fn mode_pill(label: String) -> Div {
    title_pill(label, theme::amber()).debug_selector(|| "shell/title-bar/mode-pill".into())
}

fn account_pill(account: SharedString) -> Div {
    title_pill(account, theme::accent_text())
        .debug_selector(|| "shell/title-bar/account-pill".into())
}

fn title_pill(label: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .flex_none()
        .px(px(8.))
        .h(px(18.))
        .flex()
        .items_center()
        .rounded_full()
        .bg(color.opacity(0.14))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color)
        .child(label.into())
}

pub fn mode_label(mode: Mode) -> Option<String> {
    if mode.demo {
        Some(tr("title_bar.demo"))
    } else if mode.read_only {
        Some(tr("title_bar.read_only"))
    } else {
        None
    }
}

pub fn update_button(
    update: &UpdateStatus,
    on_restart: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Option<AnyElement> {
    let installing = match update {
        UpdateStatus::Ready => false,
        UpdateStatus::Installing => true,
        UpdateStatus::UpToDate | UpdateStatus::Failed(_) => return None,
    };
    Some(
        div()
            .id("title-update-restart")
            .debug_selector(|| "shell/title-bar/update".into())
            .flex_none()
            .h(px(24.))
            .px(px(10.))
            .flex()
            .items_center()
            .rounded(px(6.))
            .bg(theme::accent())
            .text_color(theme::on_accent())
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .when(!installing, |button| {
                button
                    .cursor_pointer()
                    .hover(|button| button.bg(theme::accent_text()))
                    .on_click(on_restart)
            })
            .when(installing, |button| button.opacity(0.7))
            .child(if installing {
                tr("shell.restarting")
            } else {
                tr("shell.restart_to_update")
            })
            .into_any_element(),
    )
}

type TitleBarClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub struct TitleBarNavigation {
    can_go_back: bool,
    can_go_forward: bool,
    on_back: TitleBarClick,
    on_forward: TitleBarClick,
}

impl TitleBarNavigation {
    pub fn new(
        can_go_back: bool,
        on_back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        can_go_forward: bool,
        on_forward: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            can_go_back,
            can_go_forward,
            on_back: Box::new(on_back),
            on_forward: Box::new(on_forward),
        }
    }

    fn render(self, left: f32) -> impl IntoElement {
        h_flex()
            .id("title-history-navigation")
            .debug_selector(|| "shell/title-bar/navigation".into())
            .occlude()
            .absolute()
            .top(px((TITLE_BAR_HEIGHT - NAVIGATION_BUTTON_SIZE) / 2.))
            .left(px(left))
            .h(px(NAVIGATION_BUTTON_SIZE))
            .gap(px(NAVIGATION_BUTTON_GAP))
            .child(
                div()
                    .debug_selector(|| "shell/title-bar/navigation/back".into())
                    .flex_none()
                    .child(
                        Button::new("title-history-back")
                            .ghost()
                            .compact()
                            .size(px(NAVIGATION_BUTTON_SIZE))
                            .icon(IconName::ArrowLeft)
                            .disabled(!self.can_go_back)
                            .tooltip(tr("shortcuts.label.go_back_in_chat_history"))
                            .on_click(self.on_back),
                    ),
            )
            .child(
                div()
                    .debug_selector(|| "shell/title-bar/navigation/forward".into())
                    .flex_none()
                    .child(
                        Button::new("title-history-forward")
                            .ghost()
                            .compact()
                            .size(px(NAVIGATION_BUTTON_SIZE))
                            .icon(IconName::ArrowRight)
                            .disabled(!self.can_go_forward)
                            .tooltip(tr("shortcuts.label.go_forward_in_chat_history"))
                            .on_click(self.on_forward),
                    ),
            )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SearchSpan {
    left: f32,
    width: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SearchLayout {
    navigation_left: f32,
    search: SearchSpan,
}

fn search_span(window_width: f32, leading_end: f32, trailing_start: f32) -> Option<SearchSpan> {
    let start = leading_end + SEARCH_GAP;
    let end = trailing_start - SEARCH_GAP;
    let room = end - start;
    if room < SEARCH_MIN_VISIBLE_WIDTH {
        return None;
    }
    let center = window_width / 2.;
    let centered_width = (2. * (center - start).min(end - center)).min(SEARCH_WIDTH);
    let width = centered_width.max(SEARCH_MIN_WIDTH).min(room);
    let left = (center - width / 2.).clamp(start, end - width);
    Some(SearchSpan { left, width })
}

fn search_layout(window_width: f32, leading_end: f32, trailing_start: f32) -> Option<SearchLayout> {
    let search = search_span(
        window_width,
        leading_end + NAVIGATION_WIDTH + SEARCH_GAP,
        trailing_start,
    )?;
    Some(SearchLayout {
        navigation_left: search.left - NAVIGATION_WIDTH - SEARCH_GAP,
        search,
    })
}

#[derive(Clone, Copy, PartialEq)]
struct Reserved {
    leading_end: f32,
    trailing_from_right: f32,
}

#[derive(IntoElement)]
struct TitleBarRow {
    menu: Option<AnyElement>,
    app_icon: AppIcon,
    account: Option<SharedString>,
    mode_label: Option<String>,
    controls: Vec<AnyElement>,
    navigation: TitleBarNavigation,
    on_search: Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
    on_close: Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
}

/// `on_close` runs for the close button the app draws itself on Linux with client-side
/// decorations. Every other close (the window manager's button, and on Windows the drawn button,
/// which is a native caption control) goes through `on_window_should_close`.
/// `menu` leads the row, left of the app icon: the button that opens the folded rail.
pub fn render_title_bar(
    menu: Option<AnyElement>,
    app_icon: AppIcon,
    account: Option<SharedString>,
    mode_label: Option<String>,
    controls: impl IntoIterator<Item = AnyElement>,
    navigation: TitleBarNavigation,
    on_search: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    TitleBarRow {
        menu,
        app_icon,
        account,
        mode_label,
        controls: controls.into_iter().collect(),
        navigation,
        on_search: Box::new(on_search),
        on_close: Rc::new(on_close),
    }
}

// The Windows caption hit-test takes every point the Drag area reaches, so a control without occlusion never gets its click.
fn outside_caption(control: AnyElement) -> Div {
    div().flex_none().occlude().child(control)
}

fn search_box(
    span: SearchSpan,
    on_search: Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
) -> impl IntoElement {
    h_flex()
        .id("title-search")
        .debug_selector(|| "shell/title-bar/search".into())
        .occlude()
        .absolute()
        .top(px((TITLE_BAR_HEIGHT - SEARCH_HEIGHT) / 2.))
        .left(px(span.left))
        .w(px(span.width))
        .h(px(SEARCH_HEIGHT))
        .px(px(10.))
        .gap(px(8.))
        .items_center()
        .overflow_hidden()
        .rounded(px(6.))
        .bg(theme::surface())
        .cursor_pointer()
        .text_size(px(12.))
        .text_color(theme::text_muted())
        .child(
            div()
                .flex_none()
                .child(icon(IconName::Search, 14., theme::text_muted())),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(tr("shell.search_hint")),
        )
        .when(span.width >= SHORTCUT_MIN_WIDTH, |search| {
            search.child(
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(1.))
                    .rounded(px(4.))
                    .bg(theme::surface_raised())
                    .text_size(px(11.))
                    .child(SHORTCUT_HINT),
            )
        })
        .on_click(move |event, window, cx| on_search(event, window, cx))
}

impl RenderOnce for TitleBarRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reserved = window.use_keyed_state("title-bar-reserved", cx, |_, _| None::<Reserved>);
        let window_width = f32::from(window.viewport_size().width);
        let layout = (*reserved.read(cx)).and_then(|reserved| {
            search_layout(
                window_width,
                reserved.leading_end,
                window_width - reserved.trailing_from_right,
            )
        });
        // The menu button only shows in a narrow window, where the search needs the name's room.
        let show_name = self.menu.is_none();
        let leading = h_flex()
            .debug_selector(|| "shell/title-bar/leading".into())
            .flex_none()
            .h_full()
            .gap(px(12.))
            .items_center()
            .children(self.menu.map(outside_caption))
            .child(
                img(app_icon_image(self.app_icon))
                    .size(px(APP_ICON_SIZE))
                    .flex_none(),
            )
            .when(show_name, |leading| {
                leading.child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .child(app_base::APP_NAME),
                )
            })
            .children(self.account.map(account_pill))
            .children(self.mode_label.map(mode_pill));
        let trailing = h_flex()
            .debug_selector(|| "shell/title-bar/trailing".into())
            .flex_none()
            .h_full()
            .gap(px(12.))
            .items_center()
            .children(self.controls.into_iter().map(outside_caption))
            .child(div().w(px(4.)));
        let row = h_flex()
            .flex_1()
            .h_full()
            .gap(px(12.))
            .items_center()
            .child(leading)
            .child(div().flex_1())
            .child(trailing)
            .on_children_prepainted(move |children, window, cx| {
                let [leading, _, trailing] = children[..] else {
                    return;
                };
                let measured = Reserved {
                    leading_end: f32::from(leading.right()),
                    trailing_from_right: f32::from(window.viewport_size().width - trailing.left()),
                };
                reserved.update(cx, |current, cx| {
                    let unchanged = current.is_some_and(|current| {
                        (current.leading_end - measured.leading_end).abs() < 0.5
                            && (current.trailing_from_right - measured.trailing_from_right).abs()
                                < 0.5
                    });
                    if !unchanged {
                        *current = Some(measured);
                        cx.notify();
                    }
                });
            });
        let on_close = self.on_close;
        let bar = TitleBar::new()
            .on_close_window(move |event, window, cx| on_close(event, window, cx))
            .h(px(TITLE_BAR_HEIGHT))
            .border_b_0()
            .bg(theme::background())
            .child(row);
        let overlays = layout
            .map(|layout| {
                vec![
                    self.navigation
                        .render(layout.navigation_left)
                        .into_any_element(),
                    search_box(layout.search, self.on_search).into_any_element(),
                ]
            })
            .unwrap_or_default();
        div()
            .debug_selector(|| "shell/title-bar".into())
            .relative()
            .flex_none()
            .w_full()
            .child(bar)
            .children(overlays)
    }
}

#[cfg(test)]
mod tests {
    use crate::i18n::tr;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use gpui_kit::component::button::{Button, ButtonVariants as _};
    use gpui_kit::{
        Context, Hitbox, HitboxBehavior, InteractiveElement as _, IntoElement, Modifiers,
        ParentElement, Render, Styled, TestAppContext, Window, canvas, div, px, size,
    };

    use super::{
        AppIcon, NAVIGATION_WIDTH, SEARCH_GAP, SEARCH_MIN_WIDTH, SEARCH_WIDTH, TitleBarNavigation,
        UpdateStatus, render_title_bar, search_layout, search_span, update_button,
    };

    struct CaptionHarness {
        caption: Rc<RefCell<Option<Hitbox>>>,
        restarts: Rc<Cell<usize>>,
        navigation_clicks: Rc<Cell<(usize, usize)>>,
    }

    impl Render for CaptionHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let caption = self.caption.clone();
            let restarts = self.restarts.clone();
            let back_clicks = self.navigation_clicks.clone();
            let forward_clicks = self.navigation_clicks.clone();
            let own = div()
                .debug_selector(|| "shell/title-bar/own-status".into())
                .child(Button::new("own").ghost().size(px(32.)).child("O"))
                .into_any_element();
            div()
                .relative()
                .size_full()
                .child(
                    canvas(
                        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                        move |_, hitbox, _, _| *caption.borrow_mut() = Some(hitbox),
                    )
                    .absolute()
                    .size_full(),
                )
                .child(render_title_bar(
                    None,
                    AppIcon::ALL[0],
                    Some("work".into()),
                    Some(tr("title_bar.demo")),
                    [
                        update_button(&UpdateStatus::Ready, move |_, _, _| {
                            restarts.set(restarts.get() + 1)
                        }),
                        Some(own),
                    ]
                    .into_iter()
                    .flatten(),
                    TitleBarNavigation::new(
                        false,
                        move |_, _, _| {
                            let (back, forward) = back_clicks.get();
                            back_clicks.set((back + 1, forward));
                        },
                        true,
                        move |_, _, _| {
                            let (back, forward) = forward_clicks.get();
                            forward_clicks.set((back, forward + 1));
                        },
                    ),
                    |_, _, _| {},
                    |_, _, _| {},
                ))
        }
    }

    #[gpui_kit::test]
    fn title_bar_controls_stay_out_of_the_caption(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(crate::theme::apply);
        let caption = Rc::new(RefCell::new(None));
        let restarts = Rc::new(Cell::new(0));
        let navigation_clicks = Rc::new(Cell::new((0, 0)));
        let (_, window_cx) = cx.add_window_view({
            let caption = caption.clone();
            let restarts = restarts.clone();
            let navigation_clicks = navigation_clicks.clone();
            move |_, _| CaptionHarness {
                caption,
                restarts,
                navigation_clicks,
            }
        });
        window_cx.simulate_resize(size(px(1280.), px(800.)));
        for _ in 0..2 {
            window_cx.update(|window, cx| window.draw(cx).clear(cx));
        }
        let mut found = Vec::new();
        for (selector, caption_expected) in [
            ("shell/title-bar/update", false),
            ("shell/title-bar/own-status", false),
            ("shell/title-bar/navigation", false),
            ("shell/title-bar/search", false),
            ("shell/title-bar/leading", true),
            ("shell/title-bar/account-pill", true),
        ] {
            let Some(bounds) = window_cx.debug_bounds(selector) else {
                found.push(format!("{selector} was not rendered"));
                continue;
            };
            let center = bounds.center();
            let in_caption = window_cx.update(|window, _| {
                caption
                    .borrow()
                    .as_ref()
                    .is_some_and(|hitbox| hitbox.is_hovered_at(center, window))
            });
            if in_caption != caption_expected {
                found.push(format!("{selector} in caption: {in_caption}"));
            }
        }
        assert!(found.is_empty(), "{}", found.join("\n"));
        let update = window_cx
            .debug_bounds("shell/title-bar/update")
            .expect("update button rendered");
        window_cx.simulate_click(update.center(), Modifiers::default());
        assert_eq!(restarts.get(), 1);

        let back = window_cx
            .debug_bounds("shell/title-bar/navigation/back")
            .expect("back button rendered");
        let forward = window_cx
            .debug_bounds("shell/title-bar/navigation/forward")
            .expect("forward button rendered");
        window_cx.simulate_click(back.center(), Modifiers::default());
        assert_eq!(navigation_clicks.get(), (0, 0));
        window_cx.simulate_click(forward.center(), Modifiers::default());
        assert_eq!(navigation_clicks.get(), (0, 1));
    }

    #[test]
    fn search_stays_centered_while_it_fits() {
        let span = search_span(1280., 200., 1080.).expect("visible");
        assert_eq!(span.width, SEARCH_WIDTH);
        assert_eq!(span.left + span.width / 2., 640.);
    }

    #[test]
    fn search_shrinks_centered_before_it_shifts() {
        let span = search_span(800., 200., 580.).expect("visible");
        assert_eq!(span.left + span.width / 2., 400.);
        assert_eq!(span.width, 344.);
        let shifted = search_span(800., 200., 500.).expect("visible");
        assert_eq!(shifted.width, SEARCH_MIN_WIDTH);
        assert_eq!(shifted.left + shifted.width, 492.);
    }

    #[test]
    fn search_takes_the_room_left_and_hides_without_any() {
        let span = search_span(640., 200., 400.).expect("visible");
        assert_eq!((span.left, span.width), (208., 184.));
        assert_eq!(search_span(640., 300., 340.), None);
    }

    #[test]
    fn history_buttons_stay_immediately_left_of_centered_search() {
        let layout = search_layout(1280., 200., 1080.).expect("visible");
        assert_eq!(
            layout.search.left - (layout.navigation_left + NAVIGATION_WIDTH),
            SEARCH_GAP
        );
        assert_eq!(layout.search.left + layout.search.width / 2., 640.);
        assert_eq!(layout.search.width, SEARCH_WIDTH);
    }

    #[test]
    fn history_buttons_reduce_search_before_the_group_shifts() {
        let layout = search_layout(800., 200., 580.).expect("visible");
        assert_eq!(layout.search.width, SEARCH_MIN_WIDTH);
        assert_eq!(layout.search.left, 284.);
        assert!(layout.navigation_left >= 208.);
        assert_eq!(search_layout(640., 300., 340.), None);
    }
}
