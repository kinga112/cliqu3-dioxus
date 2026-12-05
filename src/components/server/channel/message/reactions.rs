use std::{collections::HashMap, sync::Arc};

use dioxus::prelude::*;
use xmtp::content::{Content, ReactionAction};

use crate::{
    modules::xmtp::xmtp::{Msg, TextChannel, XMTP_STATE},
    state::{app_state::AppState, data_types::server::TextChannelState},
};

#[component]
pub fn Reactions() -> Element {
    let channel_state = use_context::<TextChannelState>();
    let message_id = use_context::<String>();

    let confirmed = use_memo({
        let id = message_id.clone();
        move || {
            let mut list: Vec<(String, Vec<String>)> = channel_state
                .messages
                .read()
                .iter()
                .find(|m| m.id == id)
                .map(|m| {
                    m.reactions
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect()
                })
                .unwrap_or_default();
            list.sort_by(|a, b| a.0.cmp(&b.0)); // HashMap order is random
            list
        }
    });

    let pending = use_memo({
        let id = message_id.clone();
        move || {
            channel_state
                .outbox_reactions
                .read()
                .get(&id)
                .map(|l| {
                    l.iter()
                        .map(|r| (r.content.clone(), r.sender_inbox_id.clone()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        }
    });

    rsx! {
        div { class: "flex gap-1",
            for (emoji, users) in confirmed.read().iter() {
                ReactionElement {
                    key: "c-{emoji}",
                    emoji_content: emoji.clone(),
                    user_list: users.clone(),
                    outbox: false
                }
            }
            for (emoji, sender) in pending.read().iter() {
                ReactionElement {
                    key: "o-{emoji}",
                    emoji_content: emoji.clone(),
                    user_list: vec![sender.clone()],
                    outbox: true
                }
            }
        }
    }
}

// #[component]
// pub fn Reactions() -> Element {
//     let channel_state = use_context::<TextChannelState>();
//     let message_id = use_context::<String>();

//     let outbox_reactions = channel_state.outbox_reactions.read();
//     let messages = channel_state.messages.read();
//     let Some(message) = messages.iter().find(|message| message.id == message_id) else {
//         return rsx! {};
//     };
//     let reactions = message.reactions.iter().map(|(emoji, user_list)| {
//         rsx! {ReactionElement {key: "{emoji}", emoji_content: emoji, user_list: user_list.clone(), outbox: false}}
//     });

//     rsx! {
//         div {
//             class: "flex gap-1",
//             {reactions}
//             if let Some(reactions) = outbox_reactions.get(&message_id) {
//                 for reaction in reactions.iter() {
//                     ReactionElement {
//                         key: "{reaction.content}",
//                         emoji_content: reaction.content.clone(),
//                         user_list: vec![reaction.sender_inbox_id.clone()],
//                         outbox: true
//                     }
//                 }
//             }
//         }
//     }
// }

#[component]
pub fn ReactionElement(emoji_content: String, user_list: Vec<String>, outbox: bool) -> Element {
    let users = user_list.iter().enumerate().map(|(i, user)| {
        let (s1, s2);
        if user.len() > 5 {
            (s1, s2) = user.split_at(5);
        } else {
            (s1, s2) = (user, "");
        }
        rsx! {
            if i != user_list.len() - 1{
                p {
                    "{s1},"
                }
            }else {
                p {
                    "{s1}"
                }
            }
        }
    });

    if user_list.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "group/inner",
            button{
                class: "flex gap-0.5 rounded-sm w-fit py-0.5 px-1 text-sm select-none",
                class: if outbox {"bg-red-100"} else {"bg-deep-purple-300 hover:bg-off-black-100"},
                onclick: move |_| reaction_element_on_click(emoji_content.clone(), user_list.clone()),
                p {
                    "{emoji_content}"
                }
                p {
                    "{user_list.len()}"
                }
            }
            div {
                class: "invisible absolute -bottom-4.5 flex flex-row bg-deep-purple-300 rounded-sm p-0.5 gap-1 group-hover/inner:visible z-10 text-xs",
                {users}
            }
        }
    }
}

async fn reaction_element_on_click(emoji_content: String, user_list: Vec<String>) {
    let app_state = use_context::<AppState>();
    let channel_state = use_context::<TextChannelState>();
    // let message = use_context::<Msg>();
    let message_id = use_context::<String>();
    // let messages = channel_state.messages.read();
    // let Some(message) = messages.iter().find(|message| message.id == message_id) else {
    //     return rsx! {};
    // };
    let xmtp_opt = XMTP_STATE.lock().await;
    let xmtp = xmtp_opt.as_ref().expect("xmtp is none as option here 4?");
    if user_list.contains(&app_state.user.read().inbox_id) {
        println!(
            "USER ALREADY REACTED WITH {:?}, NOT SENDING EMOJI",
            emoji_content
        );
        let result = xmtp
            .send_reaction(
                &channel_state.metadata.peek().id,
                // &message.id,
                &message_id,
                &emoji_content,
                ReactionAction::Removed,
            )
            .await;
    } else {
        println!("SENDING EMOJI {:?}", emoji_content);
        let result = xmtp
            .send_reaction(
                &channel_state.metadata.peek().id,
                // &message.id,
                &message_id,
                &emoji_content,
                ReactionAction::Added,
            )
            .await;
    }
}
