use dioxus::prelude::*;
use std::collections::HashMap;
use xmtp::content::Reaction;

use crate::{
    modules::{
        docs::db::{ServerMetadata, TextChannelMetaData, VoiceChannel},
        xmtp::xmtp::Msg,
    },
    state::data_types::user::MemberProfile,
};

#[derive(Debug, PartialEq, Eq)]
pub enum AddChannelModalState {
    Text,
    Voice,
    Closed,
}

pub struct ReplyState {
    pub reference: String,
    pub text: String,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct OutboxMessageType {
    pub tmp_id: String,
    pub message_id: String,
    pub message_text: String,
}

pub struct EmojiModalState {
    pub message_id: String,
    pub coordinates: (f64, f64),
}

#[derive(PartialEq, Clone, Copy)]
pub struct ServerState {
    pub metadata: Signal<ServerMetadata>,
    pub text_channels: Signal<Vec<TextChannelMetaData>>,
    pub voice_channels: Signal<HashMap<String, VoiceChannel>>,
}

impl Default for ServerState {
    fn default() -> Self {
        Self {
            metadata: Signal::new(ServerMetadata {
                id: String::new(),
                ticket: String::new(),
                name: String::new(),
                pic: String::new(),
                creator_address: String::new(),
            }),
            text_channels: Signal::new(Vec::new()),
            voice_channels: Signal::new(HashMap::new()),
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
pub struct TextChannelState {
    pub metadata: Signal<TextChannelMetaData>,
    pub description: Signal<Option<String>>,
    pub messages: Signal<Vec<Msg>>,
    pub members: Signal<HashMap<String, MemberProfile>>,
    pub outbox_messages: Signal<Vec<OutboxMessageType>>,
    pub outbox_reactions: Signal<HashMap<String, Vec<Reaction>>>,
    // pub emoji_modal_coordinates: Signal<(f64, f64)>,
    pub emoji_modal: Signal<EmojiModalState>,
    pub reply: Signal<Option<ReplyState>>,
}

impl Default for TextChannelState {
    fn default() -> Self {
        Self {
            metadata: Signal::new(TextChannelMetaData {
                id: String::new(),
                name: String::new(),
            }),
            description: Signal::new(None),
            messages: Signal::new(Vec::new()),
            members: Signal::new(HashMap::new()),
            outbox_messages: Signal::new(Vec::new()),
            outbox_reactions: Signal::new(HashMap::new()),
            emoji_modal: Signal::new(EmojiModalState {
                message_id: String::new(),
                coordinates: (0.0, 0.0),
            }),
            reply: Signal::new(None),
        }
    }
}
