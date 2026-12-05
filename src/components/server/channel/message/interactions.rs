use std::{collections::HashMap, sync::Arc};

use dioxus::prelude::*;
use xmtp::content::Content;

use crate::{
    components::server::channel::emojis::EmojiModal,
    modules::xmtp::xmtp::Msg,
    state::data_types::server::{EmojiModalState, ReplyState, ServerState, TextChannelState},
};

const ARROW: Asset = asset!("/assets/icons/reply.svg");
const EMOJI: Asset = asset!("/assets/icons/emoji2.svg");

#[component]
pub fn Interactions(highlight_currently_selected_message: bool) -> Element {
    // pub fn Interactions() -> Element {
    let mut channel_state = use_context::<TextChannelState>();
    // let message = use_context::<Msg>();
    let message_id = use_context::<String>();
    // let mut menu_rect = use_signal(|| None::<(f64, f64, f64, f64)>); // x, y, width, height
    let mut emoji_modal_coords = use_signal(|| (0.0, 0.0));

    let messages = channel_state.messages.read();
    let Some(message) = messages.iter().find(|message| message.id == message_id) else {
        return rsx! {};
    };
    // let mut open_emoji_modal = use_signal(|| false);

    let id = message.id.clone();
    let text = match message.content.clone() {
        Content::Text(text) => text,
        Content::Reply(reply) => {
            let content_bytes = reply.content.content;
            let text = String::from_utf8(content_bytes).expect("failed to convert to string");
            text
        }
        Content::Attachment(attachment) => {
            let name = attachment
                .filename
                .unwrap_or_else(|| "File: {attachment.mime_type}".to_string());
            name
        }
        _ => "".to_string(),
    };
    // let message_text = message.content
    rsx! {
        div {
            class: "absolute right-5 -top-5 w-20 h-10 bg-deep-purple-300 rounded-lg z-10",
            class: if highlight_currently_selected_message{"visible"} else {"invisible group-hover:visible"},
            onmounted: move |data| {
                spawn(async move {
                    if let Ok(rect) = data.get_client_rect().await {
                        // menu_rect.set(Some((rect.origin.x, rect.origin.y, rect.size.width, rect.size.height)));
                        emoji_modal_coords.set((rect.origin.x, rect.origin.y));
                        // 365.0000305175781, HEIGHT: 387.4285888671875
                    }
                });
            },
            div {
                class: "flex h-10 p-1.5 relative gap-2 place-items-center justify-center",
                button {
                    class: "text-deep-purple-100 border-2 border-deep-purple-100 rounded-lg",
                    onclick: move |_| *channel_state.reply.write() = Some(ReplyState {reference: id.clone(), text: text.clone()}),
                    img {
                        class: "select-none",
                        src: ARROW,
                        width: 25,
                        height: 25,
                    }
                }
                button {
                    id: "reaction-anchor-{message_id}",
                    class: "text-deep-purple-300",
                    onclick: move |_| {
                        let message_id = message_id.clone();
                        spawn(async move {
                            let mut eval = document::eval(&format!(
                                r#"
                                const a = document.getElementById('reaction-anchor-{message_id}');
                                const w = document.getElementById('messages-content');
                                if (a && w) {{
                                    const ar = a.getBoundingClientRect();
                                    const wr = w.getBoundingClientRect();
                                    dioxus.send([ar.right - wr.left, ar.bottom - wr.top]);
                                }} else {{
                                    dioxus.send([0, 0]);
                                }}
                                "#
                            ));
                            if let Ok((x, y)) = eval.recv::<(f64, f64)>().await {
                                channel_state.emoji_modal.write().coordinates = (x, y);
                                channel_state.emoji_modal.write().message_id = message_id;
                            }
                        });
                    },
                    // onclick: move |_| {
                    //     let same = open.read().as_deref() == Some(&toggle_id);
                    //     open.set(if same { None } else { Some(toggle_id.clone()) });
                    // },
                    img {
                        class: "select-none",
                        src: EMOJI,
                        width: 30,
                        height: 30,
                    }
                }
                // EmojiModal{open: open_emoji_modal}
                // if is_open() {
                    // EmojiModal { on_close: move |_| open.set(None) }
                // }
                // EmojiModal { open: open_emoji_modal, display_currently_selected_message }
            }
        }
    }
}
