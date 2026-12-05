use crate::{
    components::server::channel::{emojis::EmojiModal, message::Message},
    state::data_types::server::TextChannelState,
};
use dioxus::prelude::*;

#[component]
pub fn Messages() -> Element {
    let channel_state = use_context::<TextChannelState>();
    let open_emoji_modal = use_signal(|| true);

    let padding_bottom = 36 * channel_state.outbox_messages.read().len() + 24;
    let messages = channel_state.messages.read();
    let rendered_messages = messages.iter().enumerate().map(|(i, msg)| {
        let previous_message_timestamp = if i > 0 && messages[i].from == messages[i - 1].from {
            Some(messages[i - 1].timestamp)
        } else {
            None
        };

        rsx! {
            Message {
                key: "{msg.id}",
                message: msg.clone(),
                previous_message_timestamp: previous_message_timestamp,
            }
        }
    });

    rsx! {
        div {
            class: "flex flex-col-reverse w-full h-full overflow-y-auto overflow-x-hidden px-5",
            div {
                id: "messages-content",
                class: "flex flex-col pt-4 w-full relative",
                style: "padding-bottom: {padding_bottom}px;",
                {rendered_messages}
                EmojiModal { open: open_emoji_modal }
            }
        }
    }
}
