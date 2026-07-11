pub struct PressProps {
    pub is_pressed: Option<bool>,
    pub is_disabled: Option<bool>,
    pub prevent_focus_on_press: Option<bool>,
    pub should_cancel_on_pointer_exit: Option<bool>,
    pub allow_text_selection_on_press: Option<bool>,
}
