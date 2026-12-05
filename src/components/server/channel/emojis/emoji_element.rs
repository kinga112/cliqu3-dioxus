use std::{collections::HashMap, sync::Arc};

use dioxus::prelude::*;
use xmtp::content::{Content, Reaction, ReactionAction};

use crate::{
    components::server::channel::emojis::emoji_enum::Emoji,
    modules::xmtp::xmtp::{Msg, XMTP_STATE},
    state::{app_state::AppState, data_types::server::TextChannelState},
};

#[component]
pub fn EmojiElement(emoji: Emoji) -> Element {
    rsx! {
        button {
            class: "hover:bg-deep-purple-400 rounded-md",
            onclick: move |_| on_click(emoji.clone()),
            "{emoji.as_str()}"
        }
    }
}

async fn on_click(emoji: Emoji) {
    let app_state = use_context::<AppState>();
    let mut channel_state = use_context::<TextChannelState>();

    let message_id = channel_state.emoji_modal.peek().message_id.clone();

    let messages = channel_state.messages.peek();
    let Some(message) = messages.iter().find(|message| message.id == message_id) else {
        return;
    };

    let reaction = Reaction {
        reference: message_id.clone(),
        reference_inbox_id: String::new(),
        sender_inbox_id: app_state.user.peek().inbox_id.clone(),
        action: ReactionAction::Added,
        content: emoji.as_str().to_string(),
        schema: xmtp::content::ReactionSchema::Unicode,
    };

    channel_state
        .outbox_reactions
        .write()
        .entry(message_id.clone())
        .or_default()
        .push(reaction);

    let xmtp_opt = XMTP_STATE.lock().await;
    let xmtp = xmtp_opt.as_ref().expect("xmtp is none as option here 4?");

    match message.reactions.get(emoji.as_str()) {
        Some(users) => {
            if !users.contains(&app_state.user.peek().inbox_id) {
                println!("DOES NOT CONTAIN, SENDING EMOJI");
                // outbox_reactions[message.id]
                let result = xmtp
                    .send_reaction(
                        &channel_state.metadata.peek().id,
                        // &message.id,
                        &message_id,
                        emoji.as_str(),
                        ReactionAction::Added,
                    )
                    .await;
            }
        }
        None => {
            println!("DOES NOT CONTAIN, SENDING EMOJI");
            let result = xmtp
                .send_reaction(
                    &&channel_state.metadata.peek().id,
                    // &message.id,
                    &message_id,
                    emoji.as_str(),
                    ReactionAction::Added,
                )
                .await;
        }
    }
}
