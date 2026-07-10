mod document;
mod use_cached_children;

use dioxus::document::Document;

#[derive(Clone)]
pub struct ShallowRenderContext(bool);
pub struct CollectionDocumentContext(Option<Document>);