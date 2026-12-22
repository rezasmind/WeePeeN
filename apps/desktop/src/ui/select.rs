use dioxus::prelude::*;
use tw_merge::tw_merge;

/// Styled native select using Rust/UI design tokens for crisp WKWebView macOS UX.
#[component]
pub fn Select(
    #[props(into, optional)] class: Option<String>,
    #[props(into, optional)] id: Option<String>,
    #[props(into)] value: String,
    #[props(optional)] disabled: bool,
    #[props(optional)] onchange: Option<EventHandler<FormEvent>>,
    children: Element,
) -> Element {
    let merged = tw_merge!(
        "flex h-9 w-full rounded-md border border-input bg-card px-3 py-1 text-sm text-foreground shadow-xs outline-none transition-[color,box-shadow] focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50",
        class.as_deref().unwrap_or("")
    );
    rsx! {
        select {
            id: id.as_deref(),
            class: "{merged}",
            value: "{value}",
            disabled,
            onchange: move |e| {
                if let Some(h) = &onchange {
                    h.call(e);
                }
            },
            {children}
        }
    }
}
