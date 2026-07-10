use dioxus::prelude::*;

enum CachedChildrenOptionsChildren<T> {
    Static(Element),
    Render(Box<dyn Fn(&T) -> Element>)
}

pub struct CachedChildrenOptions<T> {
    items: Option<Vec<T>>,
    children: Option<CachedChildrenOptionsChildren<T>>,
    dependencies: Option<Vec<()>>
}