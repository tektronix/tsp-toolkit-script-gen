use dioxus::prelude::*;

/// Inline SVG replacements for the Material Icons used by the Angular UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    ChevronRight,
    ExpandMore,
    Add,
    Delete,
    Close,
}

impl IconKind {
    /// Material Design icon path (24x24 viewBox).
    fn path(self) -> &'static str {
        match self {
            Self::ChevronRight => "M10 6 8.59 7.41 13.17 12l-4.58 4.59L10 18l6-6z",
            Self::ExpandMore => "M16.59 8.59 12 13.17 7.41 8.59 6 10l6 6 6-6z",
            Self::Add => "M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6v2z",
            Self::Delete => "M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z",
            Self::Close => "M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z",
        }
    }
}

#[component]
pub fn Icon(
    kind: IconKind,
    #[props(default)] class: String,
    #[props(default)] aria_label: String,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    rsx! {
        svg {
            class: "mat-icon {class}",
            "aria-label": if aria_label.is_empty() { None } else { Some(aria_label.clone()) },
            view_box: "0 0 24 24",
            width: "24",
            height: "24",
            fill: "currentColor",
            onclick: move |evt| {
                if let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            path { d: "{kind.path()}" }
        }
    }
}
