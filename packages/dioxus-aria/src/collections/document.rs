pub struct BaseNode<T> {
    first_child: Option<Box<ElementNode<T>>>
}

pub struct ElementNode<T> {
    base: BaseNode<T>
}