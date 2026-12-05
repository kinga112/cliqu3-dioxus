use dioxus::prelude::*;

use crate::state::app_state::AppState;

#[component]
pub fn Modal(open: Signal<bool>, children: Element) -> Element {
    let mut app_state = use_context::<AppState>();
    if !open() {
        app_state.modal_is_open.set(false);
        return rsx! {};
    } else {
        app_state.modal_is_open.set(true);
    }

    rsx! {
        div {
            class: "relative z-50 select-none",
            // backdrop
            div {
                class: "fixed inset-0 bg-black/50",
                onclick: move |_| {
                    open.set(false);
                    app_state.modal_is_open.set(false);
                }
            }
            // center wrapper
            div {
                class: "fixed inset-0 flex w-screen items-center justify-center",
                onclick: move |_| {
                    open.set(false);
                    app_state.modal_is_open.set(false);
                },
                // modal
                div {
                    class: "flex flex-col max-w-lg items-center gap-5 bg-deep-purple-300 p-10 rounded-2xl overflow-hidden",
                    onclick: move |evt| evt.stop_propagation(),
                    {children}
                }
            }
        }
    }
}
