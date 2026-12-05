use dioxus::prelude::*;
use xmtp::Recipient;

use crate::{
    components::Modal,
    modules::{docs::db::DB, xmtp::xmtp::XMTP_STATE},
    state::app_state::AppState,
};
// const LOADER: Asset = asset!("/assets/loader.svg"); // adjust path to your actual loader asset

#[component]
pub fn CreateServerModal(open_modal: Signal<bool>) -> Element {
    let mut name_text = use_signal(|| String::new());
    let mut description_text = use_signal(|| String::new());
    let mut image_text = use_signal(|| String::new());
    let loading = use_signal(|| false);

    rsx! {
        Modal {
            open: open_modal,
            div {
                class: "font-light text-4xl",
                "Create New Server"
            }
            div {
                class: "flex gap-2",
                div {
                    class: "bg-deep-purple-100 rounded-xl w-32 h-32",
                    if !image_text.read().is_empty() {
                        img {
                            class: "w-32 h-32 rounded-xl object-cover",
                            src: "{image_text}"
                        }
                    }
                }
                div {
                    class: "flex flex-col gap-1",
                    input {
                        class: "bg-deep-purple-400 p-2 rounded-md",
                        placeholder: "server name",
                        type: "text",
                        value: "{name_text}",
                        oninput: move |evt| name_text.set(evt.value()),
                    }
                    input {
                        class: "bg-deep-purple-400 p-2 rounded-md",
                        placeholder: "description",
                        type: "text",
                        value: "{description_text}",
                        oninput: move |evt| description_text.set(evt.value()),
                    }
                    input {
                        class: "bg-deep-purple-400 p-2 rounded-md",
                        placeholder: "server image link address",
                        type: "text",
                        value: "{image_text}",
                        oninput: move |evt| image_text.set(evt.value()),
                    }
                }
            }
            div {
                class: "flex gap-2 pt-2",
                button {
                    class: "bg-deep-purple-400 text-deep-purple-100 p-2 w-32 rounded-md duration-100 border-2 border-deep-purple-400 hover:border-deep-purple-100",
                    onclick: move |_| create_server(name_text, description_text, image_text, loading, open_modal),
                    "Create Server"
                }
                button {
                    class: "bg-slate-900 p-2 w-20 rounded-md p-2 w-20 border-2 border-slate-900 hover:border-red-800",
                    "Cancel"
                }
            }
        }
    }
}

async fn create_server(
    name_text: Signal<String>,
    description_text: Signal<String>,
    image_text: Signal<String>,
    mut loading: Signal<bool>,
    mut open_modal: Signal<bool>,
) {
    let mut app_state = use_context::<AppState>();
    loading.set(true);
    let name = name_text.read().clone();
    let description = description_text.read().clone();
    let image = image_text.read().clone();
    if name != "".to_string() {
        let address = app_state.user.read().profile.address.clone();
        let xmtp_opt = XMTP_STATE.lock().await;
        let xmtp = xmtp_opt.as_ref().expect("xmtp is none as option here?");
        let db = DB
            .read()
            .expect("failed to read DB")
            .clone()
            .expect("failed to get db");
        let metadata = db
            .create_server(&name, &image, &address)
            .await
            .map_err(|e| format!("could not create server: {e}"))
            .expect("");
        let members: Vec<Recipient> = vec![Recipient::Address(address)];
        let new_group_id = xmtp
            .create_group(&members, Some("general".to_string()), None, None)
            .expect("failed to create new group");
        match db
            .add_text_channel(&metadata.id, "general", &new_group_id)
            .await
        {
            Ok(result) => {
                println!("Created server!!!");
                app_state.servers.write().insert(0, metadata);
            }
            Err(e) => {
                println!("failed to create server");
            }
        }
        loading.set(false);
        *open_modal.write() = false;
    }
}
