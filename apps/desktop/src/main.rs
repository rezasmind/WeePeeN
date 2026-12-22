#![cfg_attr(windows, windows_subsystem = "windows")]

mod format;
mod state;
mod ui;
mod views;

use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;

use state::{NavTab, UiState};
use views::home::HomeView;
use views::locations::LocationsView;
use views::routing::RoutingView;
use views::simple_settings::SimpleSettingsView;
use views::speed_scan::SpeedScanView;

const TAILWIND_CSS: &str = include_str!("../assets/tailwind.css");

fn main() {
    #[cfg(windows)]
    if std::env::args().nth(1).as_deref() == Some("--windows-tun") {
        if aether_core::windows_tun::run_helper().is_err() {
            std::process::exit(1);
        }
        return;
    }
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let window = WindowBuilder::new()
        .with_title("WeePeeN")
        .with_decorations(cfg!(target_os = "macos"))
        .with_inner_size(LogicalSize::new(430.0, 810.0))
        .with_min_inner_size(LogicalSize::new(380.0, 700.0));

    #[cfg(target_os = "macos")]
    let window = {
        use dioxus::desktop::tao::platform::macos::WindowBuilderExtMacOS;
        window.with_titlebar_transparent(true).with_title_hidden(true)
            .with_titlebar_buttons_hidden(true).with_fullsize_content_view(true)
    };

    let cfg = Config::new()
        .with_window(window)
        .with_custom_head(format!(r#"<style>{TAILWIND_CSS}</style>"#));

    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

#[component]
fn WindowBar() -> Element {
    let win = dioxus::desktop::window();
    let drag = win.clone();
    let zoom = win.clone();
    let mini = win.clone();
    rsx! {
        header { class: "window-bar",
            div { class: "window-drag", onmousedown: move |_| drag.drag(),
                views::flags::WeePeeNLogo { size: 27 }
                "WeePeeN"
            }
            button { title: "Minimize", onclick: move |_| mini.set_minimized(true), "−" }
            button { title: "Zoom", onclick: move |_| zoom.set_maximized(!zoom.is_maximized()), "□" }
            button { title: "Close", onclick: move |_| win.close(), "×" }
        }
    }
}

#[component]
fn App() -> Element {
    let mut state = UiState::init();

    use_future(move || async move {
        let mut last_seq = 0u64;
        loop {
            let services = state.services.read().clone();
            let eng_status = services.engine.status();
            let tun_status = services.tun.poll_status().await;
            let new_logs = services.engine.logs(last_seq);

            if let Some(last) = new_logs.last() {
                last_seq = last.seq;
                let mut logs = state.logs.write();
                logs.extend(new_logs);
                if logs.len() > 600 {
                    let drop_n = logs.len() - 600;
                    logs.drain(0..drop_n);
                }
            }

            {
                let mut hist = state.speed_history.write();
                hist.push((tun_status.rx_bps, tun_status.tx_bps));
                if hist.len() > 28 {
                    let drop_n = hist.len() - 28;
                    hist.drain(0..drop_n);
                }
            }

            state.engine_status.set(eng_status);
            state.tun_status.set(tun_status);

            tokio::time::sleep(std::time::Duration::from_millis(650)).await;
        }
    });

    let active_tab = (state.active_tab)();
    let banner_err = (state.banner_error)();
    let banner_info = (state.banner_info)();

    rsx! {
        div { class: "dark relative flex flex-col h-screen w-screen max-w-[540px] mx-auto overflow-hidden text-foreground",
            WindowBar {}
            if let Some(ref err) = banner_err {
                div { class: "absolute top-16 left-4 right-4 z-50 wp-glass rounded-2xl border-red-400/40 px-3.5 py-2.5 flex items-start justify-between gap-2 text-xs text-red-200 shadow-2xl",
                    span { class: "leading-snug break-words", "{err}" }
                    button {
                        class: "text-white/60 hover:text-white shrink-0 px-1 cursor-pointer",
                        onclick: move |_| state.banner_error.set(None),
                        "×"
                    }
                }
            } else if let Some(ref info) = banner_info {
                div { class: "absolute top-16 left-4 right-4 z-50 wp-glass rounded-2xl border-emerald-400/40 px-3.5 py-2.5 flex items-start justify-between gap-2 text-xs text-emerald-200 shadow-2xl",
                    span { class: "leading-snug break-words", "{info}" }
                    button {
                        class: "text-white/60 hover:text-white shrink-0 px-1 cursor-pointer",
                        onclick: move |_| state.banner_info.set(None),
                        "×"
                    }
                }
            }

            match active_tab {
                NavTab::Home => rsx! { HomeView { state } },
                NavTab::Locations => rsx! { LocationsView { state } },
                NavTab::Routing => rsx! { RoutingView { state } },
                NavTab::Settings => rsx! { SimpleSettingsView { state } },
                NavTab::Speed => rsx! {
                    div { class: "flex flex-col h-full w-full overflow-hidden",
                        div { class: "flex items-center justify-between px-5 pt-5 pb-3 shrink-0",
                            button {
                                class: "size-9 rounded-full flex items-center justify-center text-white/80 hover:text-white hover:bg-white/10 transition-colors cursor-pointer",
                                onclick: move |_| {
                                    let mut s = state;
                                    s.active_tab.set(NavTab::Home);
                                },
                                svg { class: "size-5", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                    path { d: "M15 18l-6-6 6-6" }
                                }
                            }
                            h1 { class: "text-[16px] font-semibold tracking-tight text-white", "Speed & Scan" }
                            div { class: "size-9" }
                        }
                        div { class: "flex-1 overflow-y-auto px-5 pb-6",
                            SpeedScanView { state }
                        }
                    }
                },
            }
        }
    }
}
