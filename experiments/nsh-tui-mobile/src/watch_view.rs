//! Explicit, read-only Testnet account lookup. No signing or wallet import.
use crate::palette::palette;
use fresnica_nsh_watch::{ReadError, Snapshot, read_testnet};
use nsh_base::{button, input};
use nsh_core::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Load {
    Idle,
    Loading,
    Ready(Snapshot),
    Error(ReadError),
}

pub fn page(dark: Signal<bool>, hidden: Signal<bool>, visible: Signal<bool>) -> impl IntoElement {
    let address = signal(String::new());
    let state = signal(Load::Idle);
    let submit = move || {
        if state.get() == Load::Loading {
            return;
        }
        let address = address.get();
        let Some(path) = data_dir() else {
            state.set(Load::Error(ReadError::Unavailable));
            return;
        };
        state.set(Load::Loading);
        let (sender, receiver) = futures_channel::oneshot::channel();
        if std::thread::Builder::new()
            .name("fresnica-watch".into())
            .spawn(move || {
                let _ = sender.send(read_testnet(&path, &address));
            })
            .is_err()
        {
            state.set(Load::Error(ReadError::Unavailable));
            return;
        }
        // Run the blocking client on a worker, then update the engine thread.
        // Leaving this page cancels the owned NSH task; the worker never
        // touches UI state and its temporary watch directory cleans itself up.
        spawn(async move {
            state.set(match receiver.await {
                Ok(Ok(snapshot)) => Load::Ready(snapshot),
                Ok(Err(err)) => Load::Error(err),
                Err(_) => Load::Error(ReadError::Unavailable),
            });
        });
    };
    view().gap_3()
        .child(button().min_h(px(44.0)).on_press(move || visible.set(false))
            .child(text("Back to demo").text_color(move || rgb(palette(dark.get()).primary))))
        .child(text("Watch Testnet account").text_size(px(20.0))
            .font_weight(FontWeight::SEMIBOLD).text_color(move || rgb(palette(dark.get()).content_primary)))
        .child(text("Only a public Stellar G address. No private key required.")
            .text_size(px(14.0)).text_color(move || rgb(palette(dark.get()).content_secondary)))
        .child(input().placeholder("Public Stellar address")
            .value(move || address.get())
            .on_change(move |value: &str| { address.set(value.to_owned()); state.set(Load::Idle); })
            .disabled(move || state.get() == Load::Loading)
            .label("Public Stellar address")
            .min_h(px(44.0)).px_3().py_2().border_1()
            .border_color(move || rgb(palette(dark.get()).border))
            .bg(move || rgb(palette(dark.get()).surface))
            .rounded(px(10.0)).text_color(move || rgb(palette(dark.get()).content_primary)))
        .child(button().min_h(px(44.0)).rounded(px(10.0))
            .disabled(move || state.get() == Load::Loading || address.with(|a| a.trim().is_empty()))
            .on_press(submit).bg(move || rgb(palette(dark.get()).primary))
            .disabled_style(|s| s.opacity(0.4))
            .child(text(move || if state.get() == Load::Loading { "Loading…" } else { "Load testnet balances" })
                .text_color(move || rgb(palette(dark.get()).on_primary))))
        .child(dynamic(move || match state.get() {
            Load::Idle => None,
            Load::Loading => Some(text("Reading public Testnet balances…")
                .text_color(move || rgb(palette(dark.get()).content_secondary)).into_element()),
            Load::Error(err) => Some(text(match err {
                ReadError::InvalidAddress => "Enter a valid public Stellar G address.",
                ReadError::Unavailable => "Unable to load Testnet balances. Check the address and network, then try again.",
            }).text_color(move || rgb(palette(dark.get()).content_secondary)).into_element()),
            Load::Ready(snapshot) => Some(view().gap_2()
                .child(text("TESTNET · WATCH-ONLY").text_size(px(13.0))
                    .text_color(move || rgb(palette(dark.get()).network)))
                .child(text(snapshot.address).text_size(px(13.0))
                    .text_color(move || rgb(palette(dark.get()).content_secondary)))
                .child(text("Native balance").text_size(px(13.0))
                    .text_color(move || rgb(palette(dark.get()).content_secondary)))
                .child(text(move || if hidden.get() { "•••• XLM".to_owned() } else {
                    snapshot.native.as_ref().map(|a| format!("{a} XLM")).unwrap_or_else(|| "Unavailable".into())
                }).text_size(px(28.0)).text_color(move || rgb(palette(dark.get()).content_primary)))
                .child(button().min_h(px(44.0)).on_press(move || hidden.update(|v| *v = !*v))
                    .child(text(move || if hidden.get() { "Show balances" } else { "Hide balances" })
                        .text_color(move || rgb(palette(dark.get()).primary))))
                .child(text("Assets").text_size(px(18.0)).text_color(move || rgb(palette(dark.get()).content_primary)))
                .children(snapshot.assets.into_iter().map(|asset| view().p_3().gap_1()
                    .bg(move || rgb(palette(dark.get()).surface))
                    .border_b_1().border_b_color(move || rgb(palette(dark.get()).separator))
                    .child(text(asset.label).text_color(move || rgb(palette(dark.get()).content_primary)))
                    .child(text(asset.id).text_size(px(12.0)).text_color(move || rgb(palette(dark.get()).content_secondary)))
                    .child(text(move || if hidden.get() { "••••".to_owned() } else { asset.amount.clone() })
                        .text_color(move || rgb(palette(dark.get()).content_primary)))))
                .into_element()),
        }))
}
