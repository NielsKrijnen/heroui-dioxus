use dioxus::core::Element;

pub enum LabelPosition {
    Top,
    Side,
}

pub enum Alignment {
    Start,
    End,
}

pub enum NecessityIndicator {
    Icon,
    Label,
}

pub struct LabelableProps {
    /// The content to display as the label.
    pub label: Option<Element>,
}

pub struct SpectrumLabelableProps {
    pub base: LabelableProps,
    /// The label's overall position relative to the element it is labeling.
    pub label_position: Option<LabelPosition>,
    /// The label's horizontal alignment relative to the element it is labeling.
    pub label_align: Option<Alignment>,
    /// Whether the required state should be shown as an icon or text.
    pub necessity_indicator: Option<NecessityIndicator>,
    /// Whether the label is labeling a required field or group.
    pub is_required: Option<bool>,
    /// A ContextualHelp element to place next to the label.
    pub contextual_help: Option<Element>,
}
