use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use wv_i18n::{Key, t};

use super::state::MainWindow;
use super::update_check::State as UpdateState;
use crate::theme::{Theme, radius, space};
use crate::ui_kit::{ButtonKind, block, button};

const REPO: &str = "https://github.com/VoltCoreLabs/WordVolt";
const RELEASE_NOTES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/release-notes.md"
));

/// The "About" modal: a dimmed backdrop (click closes) with a card about the project.
pub fn about_dialog(this: &MainWindow, cx: &mut Context<MainWindow>) -> Option<AnyElement> {
    if !this.about_open {
        return None;
    }
    let lang = this.lang;
    let th = cx.global::<Theme>();
    let (muted, accent) = (th.text_muted, th.accent);
    let line = |label: Key, value: String| {
        div()
            .flex()
            .gap(space::md())
            .child(
                div()
                    .w(px(110.))
                    .flex_none()
                    .text_color(muted)
                    .child(t(lang, label)),
            )
            .child(div().flex_1().child(value))
    };
    let repo = div()
        .flex()
        .gap(space::md())
        .child(
            div()
                .w(px(110.))
                .flex_none()
                .text_color(muted)
                .child(t(lang, Key::AboutRepo)),
        )
        .child(
            div()
                .id("about-repo")
                .text_color(accent)
                .underline()
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                    cx.open_url(REPO);
                })
                .child(REPO),
        );
    let update = match &this.update_state {
        UpdateState::Idle | UpdateState::Failed => button(
            "about-check-updates",
            t(lang, Key::AboutCheckUpdates),
            ButtonKind::Default,
            cx,
        )
        .on_click(cx.listener(|this, _, window, cx| this.check_updates(window, cx)))
        .into_any_element(),
        UpdateState::Checking => div()
            .text_color(muted)
            .child(t(lang, Key::AboutUpdateChecking))
            .into_any_element(),
        UpdateState::Current => div()
            .text_color(muted)
            .child(t(lang, Key::AboutUpToDate))
            .into_any_element(),
        UpdateState::Available { tag, url } => div()
            .flex()
            .gap(space::md())
            .child(t(lang, Key::AboutUpdateAvailable))
            .child(
                div()
                    .text_color(accent)
                    .underline()
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, {
                        let url = url.clone();
                        move |_, _, cx| cx.open_url(&url)
                    })
                    .child(tag.clone()),
            )
            .into_any_element(),
    };
    let chosen_lang = this.pending_lang.unwrap_or(lang);
    let language = div()
        .flex()
        .items_center()
        .gap(space::sm())
        .child(
            div()
                .w(px(110.))
                .flex_none()
                .text_color(muted)
                .child(t(lang, Key::AboutLanguage)),
        )
        .child(
            button(
                "about-language-ru",
                "Русский",
                if chosen_lang == wv_i18n::Lang::Ru {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.choose_language(wv_i18n::Lang::Ru, cx);
            })),
        )
        .child(
            button(
                "about-language-en",
                "English",
                if chosen_lang == wv_i18n::Lang::En {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.choose_language(wv_i18n::Lang::En, cx);
            })),
        );
    let card = block(cx)
        .id("about-card")
        .occlude()
        .w(px(440.))
        .p(space::lg())
        .flex()
        .flex_col()
        .gap(space::md())
        .rounded(radius::md())
        .shadow_lg()
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child("WordVolt"),
        )
        .child(
            div()
                .text_sm()
                .text_color(muted)
                .child(t(lang, Key::AboutDesc)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(space::sm())
                .text_sm()
                .child(line(
                    Key::AboutVersion,
                    env!("CARGO_PKG_VERSION").to_string(),
                ))
                .child(line(
                    Key::AboutStack,
                    t(lang, Key::AboutStackValue).to_string(),
                ))
                .child(line(
                    Key::AboutFormats,
                    t(lang, Key::AboutFormatsValue).to_string(),
                ))
                .child(line(Key::AboutChanges, RELEASE_NOTES.trim().to_string()))
                .child(language)
                .when(this.language_restart_required, |el| {
                    el.child(
                        div()
                            .text_color(muted)
                            .child(t(lang, Key::AboutLanguageRestart)),
                    )
                })
                .child(update)
                .child(repo),
        )
        .child(
            div().flex().justify_end().child(
                button(
                    "about-close",
                    t(lang, Key::AboutClose),
                    ButtonKind::Primary,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.about_open = false;
                    cx.notify();
                })),
            ),
        );
    Some(
        div()
            .id("about-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::hsla(0., 0., 0., 0.35))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.about_open = false;
                    cx.notify();
                }),
            )
            .child(card)
            .into_any_element(),
    )
}
