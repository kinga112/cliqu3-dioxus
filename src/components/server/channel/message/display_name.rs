use dioxus::prelude::*;

use crate::{components::user::UserInfo, state::data_types::user::MemberProfile};

#[component]
pub fn DisplayName(profile: MemberProfile) -> Element {
    let mut open_user_info = use_signal(|| false);
    rsx! {
        div {
            class: "relative",
            button {
                class: "text-lg font-semibold hover:underline hover:text-deep-purple-200",
                onclick: move |_| open_user_info.set(true),
                if profile.name.clone().is_empty() {
                    "{profile.address}"
                }else{
                    "{profile.name}"
                }
            }
            div{
                class: "absolute left-full top-0 ml-2",
                UserInfo{profile: profile, open: open_user_info, can_close: true}
            }
        }
    }
}
