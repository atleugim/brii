/// Makes a container component accept children and any GPUI style, as an escape hatch. The struct
/// needs a `style: StyleRefinement` and a `children: Vec<AnyElement>` field; its `render` lays the
/// brii look down first and the caller's `style` over it, with [`apply_style`].
macro_rules! container {
  ($name:ident) => {
    impl gpui::Styled for $name {
      fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
      }
    }

    impl gpui::ParentElement for $name {
      fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
      }
    }
  };
}

/// Layers `style`, what the caller set through `Styled`, over what the component drew.
pub(crate) fn apply_style<E: gpui::Styled>(mut element: E, style: &gpui::StyleRefinement) -> E {
  use gpui::Refineable as _;
  element.style().refine(style);
  element
}
