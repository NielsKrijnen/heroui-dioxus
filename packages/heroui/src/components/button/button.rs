use dioxus::prelude::*;
use dioxus_aria_components::button::Button as ButtonPrimitive;

#[derive(Props, Clone, PartialEq)]
struct ButtonRootProps {
    button_group_child: Option<bool>
}

#[component]
pub fn ButtonRoot(props: ButtonRootProps) -> Element {
    let should_use_context = props.button_group_child.unwrap_or(false);

    rsx! {
        ButtonPrimitive {}
    }
}