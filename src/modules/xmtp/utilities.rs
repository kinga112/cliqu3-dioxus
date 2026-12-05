use crate::{
    components::server::channel, modules::xmtp::xmtp::Msg,
    state::data_types::server::TextChannelState,
};
use dioxus::{
    core::consume_context,
    hooks::use_context,
    signals::{ReadableExt, WritableExt},
};
use std::{
    collections::{HashMap, hash_map::Entry},
    thread,
    time::Duration,
};
use tokio::time::sleep;
use xmtp::{
    Message,
    content::{Content, Reaction, ReactionAction},
};

///
/// Utility functions for Xmtp that do not require client calls
///

// Convert Xmtp Message to Msg type used in Cliqu3 UI
// (Reactions are HashMap, not a vec in Xmtp Message and removed other bloat)
pub fn get_msg(message: Message) -> Result<Msg, String> {
    let timestamp = message.sent_at_ns;
    let content = message.decode().expect("failed to decode message");
    println!("GOT CONTENT: {:?}", content);
    let mut reactions: HashMap<String, Vec<String>> = HashMap::new();
    for reaction in message.reactions {
        println!("REACTION: {:?}", reaction.content);
        if reactions.get(&reaction.content).is_some() {
            if reaction.action == ReactionAction::Added {
                reactions
                    .entry(reaction.content)
                    .or_insert(Vec::new())
                    .push(reaction.sender_inbox_id);
            } else {
                if let Some(users) = reactions.get_mut(&reaction.content) {
                    users.retain(|user| user != &reaction.sender_inbox_id);
                }
            }
        } else {
            reactions.insert(reaction.content, vec![reaction.sender_inbox_id]);
        }
    }
    Ok(Msg {
        id: message.id,
        content: content,
        from: message.sender_inbox_id,
        reactions: reactions,
        timestamp: timestamp,
    })
}

pub async fn handle_incoming_message(message: Message) -> Result<String, String> {
    let content = message.decode().expect("failed to decode message");

    match content {
        Content::Reaction(reaction) => {
            apply_reaction(reaction, message.sender_inbox_id).await;
        }
        _ => {
            apply_message(content, message).await;
        }
    };
    Ok("".to_string())
}

pub async fn apply_message(content: Content, message: Message) {
    // let mut channel_state = use_context::<TextChannelState>();
    let mut channel_state = consume_context::<TextChannelState>();
    let mut reactions: HashMap<String, Vec<String>> = HashMap::new();
    for reaction in message.reactions {
        println!("REACTION: {:?}", reaction.content);
        if reactions.get(&reaction.content).is_some() {
            if reaction.action == ReactionAction::Added {
                reactions
                    .entry(reaction.content)
                    .or_insert(Vec::new())
                    .push(reaction.sender_inbox_id);
            } else {
                if let Some(users) = reactions.get_mut(&reaction.content) {
                    users.retain(|user| user != &reaction.sender_inbox_id);
                }
            }
        } else {
            reactions.insert(reaction.content, vec![reaction.sender_inbox_id]);
        }
    }

    let msg = Msg {
        id: message.id,
        content: content,
        from: message.sender_inbox_id,
        reactions: reactions,
        timestamp: message.sent_at_ns,
    };
    // A delay is needed because sometimes the message event from stream
    // arrives faster than the message_id is added to the Outbox
    // Outbox message is removed by message_id
    sleep(Duration::from_millis(50)).await;
    channel_state.messages.write().push(msg);
}

pub async fn apply_reaction(reaction: Reaction, sender_inbox_id: String) {
    println!("APPLYING REACTION: {:?}", reaction);
    // sleep(Duration::from_millis(2000)).await;
    // let channel_state = use_context::<TextChannelState>();
    // let mut messages = channel_state.messages; // Signal is Copy

    // {
    //     let mut msgs = messages.write();
    //     if let Some(msg) = msgs.iter_mut().find(|m| m.id == reaction.reference) {
    //         match reaction.action {
    //             ReactionAction::Added => {
    //                 msg.reactions
    //                     .entry(reaction.content.clone())
    //                     .or_default()
    //                     .push(sender_inbox_id.clone());
    //             }
    //             ReactionAction::Removed => {
    //                 if let Some(users) = msg.reactions.get_mut(&reaction.content) {
    //                     users.retain(|u| u != &sender_inbox_id);
    //                     if users.is_empty() {
    //                         msg.reactions.remove(&reaction.content);
    //                     }
    //                 }
    //             }
    //             ReactionAction::Unspecified => {}
    //         }
    //     }
    // } // guard dropped here, subscribers are notified once

    // let mut outbox_reactions = channel_state.outbox_reactions;
    // outbox_reactions.with_mut(|map| {
    //     if let Some(list) = map.get_mut(&reaction.reference) {
    //         list.retain(|r| r.content != reaction.content);
    //     }
    // });
    // WORKING BUT SLOW:
    // let mut channel_state = use_context::<TextChannelState>();
    let mut channel_state = consume_context::<TextChannelState>();
    let mut messages: Vec<Msg> = vec![];
    let messages_clone = channel_state.messages.peek().clone();
    for message in messages_clone {
        let mut message_clone = message.clone();
        if message_clone.id == reaction.reference {
            match reaction.action {
                ReactionAction::Added => {
                    println!(
                        "
                        *
                        *
                        *
                        ADDNING REACTION
                        *
                        *
                        *
                        *
                        *"
                    );
                    let users = message_clone
                        .reactions
                        .entry(reaction.content.clone())
                        .or_default();

                    // if !users.contains(&reaction.sender_inbox_id) {
                    users.push(sender_inbox_id.clone());
                    // }
                }
                ReactionAction::Removed => {
                    println!(
                        "
                        *
                        *
                        *
                        REMOVING REACTION
                        *
                        *
                        *
                        *
                        "
                    );
                    let users = message_clone
                        .reactions
                        .entry(reaction.content.clone())
                        .or_default();
                    users.retain(|user| user != &sender_inbox_id);

                    if users.is_empty() {
                        message_clone.reactions.remove(&reaction.content);
                    }
                }
                ReactionAction::Unspecified => {}
            }
            messages.push(message_clone);
        } else {
            messages.push(message_clone);
        }
    }
    sleep(Duration::from_millis(2000)).await;
    *channel_state.messages.write() = messages;
    let mut outbox_reactions = channel_state.outbox_reactions;
    outbox_reactions.with_mut(|map| {
        if let Some(list) = map.get_mut(&reaction.reference) {
            list.retain(|r| r.content != reaction.content);
        }
    });
    // END OF WORKING

    // if let Some(reactions) = channel_state
    //     .outbox_reactions
    //     .write()
    //     .get(&reaction.reference)
    // {
    //     let index = reactions
    //         .iter()
    //         .position(|r| *r.content == reaction.content);
    //     if let Some(i) = index {
    //         if let Some(reactions_list) = outbox_reactions.get_mut(&reaction.reference) {
    //             reactions_list.remove(i);
    //         }
    //     }
    // }
}

// Get the String of the Msg Content, used for UI when Content needs to be broken down to just the text
pub fn get_msg_text(content: Content) -> String {
    match content {
        Content::Text(text) => text,
        Content::Reply(reply) => {
            let content_string = String::from_utf8(reply.content.content)
                .expect("failed to convert reply content to string");
            content_string
        }
        Content::Reaction(reaction) => reaction.content,
        Content::Attachment(attachment) => attachment.filename.expect("no file name?"),
        Content::RemoteAttachment(attachment) => attachment.filename.expect("no remote file name?"),
        Content::Markdown(markdown) => markdown,
        Content::Unknown { content_type, raw } => content_type,
        Content::ReadReceipt => "".to_string(),
    }
}
