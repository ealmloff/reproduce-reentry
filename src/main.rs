use dioxus::prelude::*;
use std::{cell::Cell, rc::Rc};

fn main() {
    tracing_wasm::set_as_global_default_with_config(
        tracing_wasm::WASMLayerConfigBuilder::default()
            .set_max_level(tracing::Level::ERROR)
            .build(),
    );
    dioxus::launch(app);
}

fn app() -> Element {
    let show_extra_listener = use_hook(|| Rc::new(Cell::new(false)));
    let show_extra_listener_onclick = show_extra_listener.clone();

    rsx! {
        button {
            id: "sync-microtask-render-reentry-trigger",
            onclick: move |_| {
                install_sync_microtask_repro();
                show_extra_listener_onclick.set(true);
                dioxus::dioxus_core::needs_update();
            },
            "Trigger render reentry"
        }
        if show_extra_listener.get() {
            button {
                id: "sync-microtask-render-reentry-extra-listener",
                onclick: move |_| {},
                "Extra listener"
            }
        }
    }
}

fn install_sync_microtask_repro() {
    document::eval(
        r#"
        const pendingMicrotasks = [];
        let drainingMicrotasks = false;
        window.queueMicrotask = (callback) => {
            pendingMicrotasks.push(callback);
            if (drainingMicrotasks) return;

            drainingMicrotasks = true;
            try {
                while (pendingMicrotasks.length > 0) {
                    pendingMicrotasks.shift()(undefined);
                }
            } finally {
                drainingMicrotasks = false;
            }
        };
        "#,
    );
}
