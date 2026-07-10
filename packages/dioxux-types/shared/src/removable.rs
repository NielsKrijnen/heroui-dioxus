use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct RemovableProps<T: Clone + PartialEq + 'static> {
    #[props(default = false)]
    pub is_removable: bool,
    pub value: T,
    pub on_remove: Option<EventHandler<T>>,
}
