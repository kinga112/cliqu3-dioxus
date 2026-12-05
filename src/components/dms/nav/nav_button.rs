use dioxus::prelude::*;

use crate::{modules::xmtp::xmtp::XMTP_STATE, state::data_types::server::TextChannelState};

#[component]
pub fn DirectMessageNavButton(id: String, from: String, message: String) -> Element {
    rsx! {
        button {
            class: "bg-off-black-500 px-2 py-1 w-full shrink hover:bg-off-black-400 rounded-lg",
            onclick: move |_| {
                set_current_dm(id.clone())
                // let id_clone = id.clone();
                // spawn(async move {
                //     set_current_dm(id_clone).await
                // });
            },
            div {
                class: "flex gap-2 place-items-center",
                div {
                    class: "w-12 h-12 bg-blue-300 rounded-md shrink-0 object-cover select-none",
                }
                // img {
                //     class: "w-12 h-12 rounded-md shrink-0 object-cover select-none",
                //     src: ""
                // }
                div {
                    class: "flex flex-col w-32",
                    p { class: "truncate w-full text-xl text-left",
                        "{from}"
                    }
                    p { class: "truncate font-light w-full text-white text-opacity-50 text-left",
                        "{message}"
                    }
                }
            }
        }
    }
}

async fn set_current_dm(id: String) {
    let mut channel_state = use_context::<TextChannelState>();
    let xmtp_opt = XMTP_STATE.lock().await;
    let xmtp = xmtp_opt.as_ref().expect("xmtp is none as option here 3?");
    let dm = xmtp
        .get_conversation(&id)
        .await
        .expect("failed to get dm text channel");

    *channel_state.outbox_messages.write() = Vec::new();
    *channel_state.reply.write() = None;
    *channel_state.messages.write() = dm.messages.clone();
    *channel_state.members.write() = dm.members.clone();
    *channel_state.metadata.write() = dm.metadata.clone();
}
