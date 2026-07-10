use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub struct AutocompleteState {
    input_value: Signal<String>,
    focused_node_id: Signal<Option<String>>,
}

impl AutocompleteState {
    pub fn new() -> Self {
        Self {
            input_value: Signal::new(String::new()),
            focused_node_id: Signal::new(None),
        }
    }

    pub fn input_value(&self) -> String {
        self.input_value.read().cloned()
    }

    pub fn set_input_value(&mut self, value: String) {
        self.input_value.set(value)
    }

    pub fn focused_node_id(&self) -> Option<String> {
        self.focused_node_id.read().cloned()
    }

    pub fn set_focused_node_id(&mut self, value: Option<String>) {
        self.focused_node_id.set(value)
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct AutocompleteProps {
    /// The value of the autocomplete input (controlled).
    pub input_value: Option<String>,
    #[props(default)]
    /// Handler that is called when the autocomplete input value changes.
    pub default_input_value: Option<String>,
    /// Handler that is called when the autocomplete input value changes.
    pub on_input_change: Option<EventHandler<String>>,
    /// The children wrapped by the autocomplete. Consists of at least an input element
    /// and a collection element to filter.
    pub children: Element
}

#[derive(Props, Clone, PartialEq)]
pub struct AutocompleteStateOptions {
    /// The value of the autocomplete input (controlled).
    pub input_value: Option<String>,
    /// The default value of the autocomplete input (uncontrolled).
    #[props(default)]
    pub default_input_value: Option<String>,
    /// Handler that is called when the autocomplete input value changes.
    pub on_input_change: Option<EventHandler<String>>,
}

pub fn use_autocomplete_state(props: AutocompleteStateOptions) -> AutocompleteState {
    let on_input_change = || {

    };

    AutocompleteState::new()
}