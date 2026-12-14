/* Hallmark · pre-emit critique: P4 H4 E4 S5 R5 V4
 * Fresnica's pinned design tokens own every color; no live wallet access.
 */
mod palette;
mod watch_view;
use nsh_base::button;
use nsh_core::{element::desktop::window as app_window, prelude::*};
use palette::palette;

fn text_role(
    value: &'static str,
    size: f32,
    dark: Signal<bool>,
    secondary: bool,
) -> impl IntoElement {
    text(value).text_size(px(size)).text_color(move || {
        let colors = palette(dark.get());
        rgb(if secondary {
            colors.content_secondary
        } else {
            colors.content_primary
        })
    })
}

fn asset_row(
    code: &'static str,
    caption: &'static str,
    amount: &'static str,
    dark: Signal<bool>,
    hidden: Signal<bool>,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .min_h(px(62.0))
        .p_3()
        .gap_2()
        .bg(move || rgb(palette(dark.get()).surface))
        .border_b_1()
        .border_b_color(move || rgb(palette(dark.get()).separator))
        .child(
            view()
                .gap_1()
                .child(text_role(code, 16.0, dark, false))
                .child(text_role(caption, 12.0, dark, true)),
        )
        .child(
            text(move || {
                if hidden.get() {
                    "••••".to_owned()
                } else {
                    amount.to_owned()
                }
            })
            .text_size(px(16.0))
            .text_color(move || rgb(palette(dark.get()).content_primary)),
        )
}

fn action(label: &'static str, dark: Signal<bool>) -> impl IntoElement {
    button()
        .disabled(true)
        .min_h(px(44.0))
        .flex_1()
        .bg(move || rgb(palette(dark.get()).surface_raised))
        .border_1()
        .border_color(move || rgb(palette(dark.get()).border))
        .rounded(px(10.0))
        .child(
            text(label)
                .text_size(px(14.0))
                .text_color(move || rgb(palette(dark.get()).content_secondary)),
        )
}

fn tab(
    label: &'static str,
    compact_label: &'static str,
    index: usize,
    selected: Signal<usize>,
    dark: Signal<bool>,
) -> impl IntoElement {
    button()
        .min_h(px(44.0))
        .flex_1()
        .on_press(move || selected.set(index))
        .accessibility_label(label)
        .bg(move || {
            rgb(if selected.get() == index {
                palette(dark.get()).surface
            } else {
                palette(dark.get()).canvas
            })
        })
        .child(
            text(move || {
                if window().width < Points(400.0) {
                    compact_label
                } else {
                    label
                }
            })
            .text_size(px(11.0))
            .text_color(move || {
                rgb(if selected.get() == index {
                    palette(dark.get()).primary
                } else {
                    palette(dark.get()).content_secondary
                })
            }),
        )
}

fn home(dark: Signal<bool>, hidden: Signal<bool>, watch: Signal<bool>) -> impl IntoElement {
    view()
        .gap_3()
        .child(
            view()
                .gap_1()
                .child(text_role("Demo account", 20.0, dark, false))
                .child(text_role(
                    "Watch-only · Synthetic balances",
                    12.0,
                    dark,
                    true,
                )),
        )
        .child(
            view()
                .rounded(px(16.0))
                .p_4()
                .gap_2()
                .bg(move || rgb(palette(dark.get()).surface))
                .border_1()
                .border_color(move || rgb(palette(dark.get()).border))
                .child(text_role("Native balance", 13.0, dark, true))
                .child(
                    text(move || {
                        if hidden.get() {
                            "•••• XLM".to_owned()
                        } else {
                            "1,250.00 XLM".to_owned()
                        }
                    })
                    .text_size(px(32.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || rgb(palette(dark.get()).content_primary)),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            text("TESTNET · DEMO")
                                .text_size(px(12.0))
                                .text_color(move || rgb(palette(dark.get()).network)),
                        )
                        .child(
                            button()
                                .min_h(px(44.0))
                                .on_press(move || hidden.update(|h| *h = !*h))
                                .px_3()
                                .rounded(px(10.0))
                                .bg(move || rgb(palette(dark.get()).primary))
                                .active(|s| s.opacity(0.75))
                                .child(
                                    text(move || {
                                        if hidden.get() {
                                            "Show balances"
                                        } else {
                                            "Hide balances"
                                        }
                                    })
                                    .text_size(px(13.0))
                                    .text_color(move || rgb(palette(dark.get()).on_primary)),
                                ),
                        ),
                ),
        )
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(action("Send", dark))
                .child(action("Receive", dark))
                .child(action("Swap", dark)),
        )
        .child(text_role("Assets", 18.0, dark, false))
        .child(
            view()
                .rounded(px(12.0))
                .border_1()
                .border_color(move || rgb(palette(dark.get()).border))
                .child(asset_row("XLM", "Stellar native", "1,250.00", dark, hidden))
                .child(asset_row(
                    "USDC",
                    "Demo issued asset",
                    "320.00",
                    dark,
                    hidden,
                )),
        )
        .child(text_role(
            "Values are fixtures, not on-chain balances.",
            12.0,
            dark,
            true,
        ))
        .child(
            button()
                .min_h(px(44.0))
                .on_press(move || watch.set(true))
                .child(
                    text("Watch testnet account")
                        .text_color(move || rgb(palette(dark.get()).primary)),
                ),
        )
}

fn placeholder(selected: Signal<usize>, dark: Signal<bool>) -> impl IntoElement {
    view()
        .gap_2()
        .p_4()
        .child(
            text(move || match selected.get() {
                1 => "Activity",
                2 => "Actions",
                3 => "dApps",
                _ => "Settings",
            })
            .text_size(px(22.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(move || rgb(palette(dark.get()).content_primary)),
        )
        .child(text_role(
            "Not connected — this is a UI experiment.",
            14.0,
            dark,
            true,
        ))
}

#[native_module("fresnica-nsh/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    let dark = signal(false);
    let hidden = signal(false);
    let selected = signal(0_usize);
    let watch = signal(false);
    let content = move || {
        view()
            .flex_1()
            .p_safe_area()
            .bg(move || rgb(palette(dark.get()).canvas))
            .child(
                view()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .p_3()
                            .child(
                                text("Fresnica")
                                    .text_size(px(22.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(move || rgb(palette(dark.get()).content_primary)),
                            )
                            .child(
                                button()
                                    .min_h(px(44.0))
                                    .min_w(px(44.0))
                                    .on_press(move || dark.update(|d| *d = !*d))
                                    .bg(move || rgb(palette(dark.get()).surface))
                                    .border_1()
                                    .border_color(move || rgb(palette(dark.get()).border))
                                    .rounded(px(10.0))
                                    .child(
                                        text(move || {
                                            if dark.get() {
                                                "Light theme"
                                            } else {
                                                "Dark theme"
                                            }
                                        })
                                        .text_size(px(12.0))
                                        .text_color(
                                            move || rgb(palette(dark.get()).content_primary),
                                        ),
                                    ),
                            ),
                    )
                    .child(
                        scroll().flex_1().min_h(px(0.0)).child(
                            view()
                                .p_3()
                                .child(when(
                                    move || selected.get() == 0 && !watch.get(),
                                    move || home(dark, hidden, watch),
                                ))
                                .child(when(
                                    move || selected.get() == 0 && watch.get(),
                                    move || watch_view::page(dark, hidden, watch),
                                ))
                                .child(when(
                                    move || selected.get() != 0,
                                    move || placeholder(selected, dark),
                                )),
                        ),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap_1()
                            .p_1()
                            .bg(move || rgb(palette(dark.get()).canvas))
                            .border_t_1()
                            .border_t_color(move || rgb(palette(dark.get()).separator))
                            .child(tab("Home", "Home", 0, selected, dark))
                            .child(tab("Activity", "Log", 1, selected, dark))
                            .child(tab("Actions", "Act", 2, selected, dark))
                            .child(tab("dApps", "dApps", 3, selected, dark))
                            .child(tab("Settings", "Menu", 4, selected, dark)),
                    ),
            )
    };
    app_window().id("main").content(content)
}
