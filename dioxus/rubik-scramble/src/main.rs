/*
 * Copyright 2025 Miklos Vajna
 *
 * SPDX-License-Identifier: MIT
 */

#![deny(warnings)]
#![warn(clippy::all)]
#![warn(missing_docs)]

//! Commandline interface to rubik-scramble.

use dioxus::prelude::*;
#[cfg(target_os = "android")]
use preferences::Preferences as _;
use rand::SeedableRng as _;

const MAIN_CSS: Asset = asset!("/assets/main.css");

#[cfg(feature = "desktop")]
fn main() {
    use dioxus::desktop::tao;
    let window = tao::window::WindowBuilder::new().with_title("rubik-scramble");
    dioxus::LaunchBuilder::new()
        .with_cfg(
            dioxus::desktop::Config::new()
                .with_window(window)
                .with_menu(None),
        )
        .launch(app);
}

#[cfg(not(feature = "desktop"))]
fn main() {
    dioxus::launch(app);
}

const TABLE: &[u8] = include_bytes!("../bin/table.bin");

#[derive(PartialEq, Clone)]
enum Scramble {
    Wide,
    Normal,
    F2lSolved,
    OllSolved,
    Megaminx,
    Pyraminx,
}

impl TryFrom<&str> for Scramble {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "wide" => Ok(Scramble::Wide),
            "normal" => Ok(Scramble::Normal),
            "f2l-solved" => Ok(Scramble::F2lSolved),
            "oll-solved" => Ok(Scramble::OllSolved),
            "megaminx" => Ok(Scramble::Megaminx),
            "pyraminx" => Ok(Scramble::Pyraminx),
            _ => Err(anyhow::anyhow!("invalid value: {value}")),
        }
    }
}

fn make_scramble(kind: Scramble) -> anyhow::Result<String> {
    match get_seed() {
        Some(seed) => {
            // /?seed=<number> gives a reproducible scramble, for debugging.
            let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
            make_scramble_with_rng(&mut rng, kind)
        }
        None => {
            let mut rng = rand::rng();
            make_scramble_with_rng(&mut rng, kind)
        }
    }
}

fn make_scramble_with_rng(rng: &mut impl rand::Rng, kind: Scramble) -> anyhow::Result<String> {
    if kind == Scramble::F2lSolved || kind == Scramble::OllSolved {
        // Generate a scramble that allows practicing solving the last layer.
        let table = kewb::fs::decode_table(TABLE)?;
        let mut solver = kewb::Solver::new(&table, 25, None);
        let mut states = Vec::new();

        let state = if kind == Scramble::F2lSolved {
            kewb::generators::generate_state_f2l_solved()
        } else {
            kewb::generators::generate_state_oll_solved()
        };
        let scramble = kewb::scramble::scramble_from_state(state, &mut solver)?;

        states.push(state);
        solver.clear();

        let stringified = scramble
            .iter()
            .map(|m| m.to_string())
            .collect::<Vec<String>>()
            .join(" ");
        return Ok(stringified);
    }

    let lang = "en";
    let wide = kind == Scramble::Wide;
    let megaminx = kind == Scramble::Megaminx;
    let pyraminx = kind == Scramble::Pyraminx;
    Ok(rubik::shuffle_with_rng(rng, lang, wide, megaminx, pyraminx))
}

#[cfg(feature = "web")]
fn local_storage_set_item(key: &str, value: &str) {
    let storage = web_sys::window().unwrap().local_storage().unwrap().unwrap();
    storage.set(key, value).unwrap();
}

#[cfg(feature = "web")]
fn local_storage_get_item(key: &str) -> Option<String> {
    let storage = web_sys::window().unwrap().local_storage().unwrap().unwrap();
    storage.get(key).unwrap()
}

/// Reads the `seed` URL parameter, if any, e.g. `/?seed=42`.
#[cfg(feature = "web")]
fn get_seed() -> Option<u64> {
    let window = web_sys::window()?;
    let search = window.location().search().ok()?;
    let pairs = web_sys::UrlSearchParams::new_with_str(&search).ok()?;
    pairs.get("seed")?.parse().ok()
}

/// No URL parameters on non-web targets.
#[cfg(not(feature = "web"))]
fn get_seed() -> Option<u64> {
    None
}

#[cfg(target_os = "android")]
const APP_INFO: preferences::AppInfo = preferences::AppInfo {
    name: "rubik-scramble",
    author: "vmiklos",
};

#[cfg(target_os = "android")]
fn local_storage_set_item(key: &str, value: &str) {
    value.to_string().save(&APP_INFO, key).unwrap()
}

#[cfg(target_os = "android")]
fn local_storage_get_item(key: &str) -> Option<String> {
    match String::load(&APP_INFO, key) {
        Ok(value) => Some(value),
        Err(_) => None,
    }
}

fn is_font_size_selected(scramble_font_size: Signal<String>, font_size: &str) -> bool {
    scramble_font_size() == font_size
}

fn is_scramble_type_selected(scramble_type: Signal<Scramble>, candidate: Scramble) -> bool {
    scramble_type() == candidate
}

/// The root component.
pub fn app() -> Element {
    let mut scramble_type = use_signal(|| {
        Scramble::try_from(
            local_storage_get_item("scrambleType")
                .unwrap_or("wide".to_string())
                .as_str(),
        )
        .unwrap_or(Scramble::Wide)
    });
    let mut scramble = use_signal(|| "".to_string());
    let mut scramble_font_size =
        use_signal(|| local_storage_get_item("scrambleFontSize").unwrap_or("medium".to_string()));
    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        label { r#for: "scramble-select", "Type: " }
        select {
            id: "scramble-select",
            onchange: move |event| {
                let value = event.value();
                scramble_type.set(Scramble::try_from(value.as_str())?);
                local_storage_set_item("scrambleType", &value);
                Ok(())
            },
            option {
                selected: is_scramble_type_selected(scramble_type, Scramble::Wide),
                value: "wide",
                "4x4 (blue goes to the top)"
            }
            option {
                selected: is_scramble_type_selected(scramble_type, Scramble::Normal),
                value: "normal",
                "3x3"
            }
            option {
                selected: is_scramble_type_selected(scramble_type, Scramble::F2lSolved),
                value: "f2l-solved",
                "3x3 f2l-solved (yellow goes to the top, kewb)"
            }
            option {
                selected: is_scramble_type_selected(scramble_type, Scramble::OllSolved),
                value: "oll-solved",
                "3x3 oll-solved (yellow goes to the top, kewb)"
            }
            option {
                selected: is_scramble_type_selected(scramble_type, Scramble::Megaminx),
                value: "megaminx",
                "megaminx"
            }
            option {
                selected: is_scramble_type_selected(scramble_type, Scramble::Pyraminx),
                value: "pyraminx",
                "pyraminx"
            }
        }
        input {
            r#type: "button",
            value: "OK",
            onclick: move |_| {
                scramble.set(make_scramble(scramble_type.read().clone())?);
                Ok(())
            },
        }
        div { "Scramble:" }
        div {
            font_size: scramble_font_size,
            for (i, token) in scramble().split_whitespace().enumerate() {
                span {
                    key: "{i}",
                    span { class: "scramble-token", "{token}" }
                    " "
                }
            }
        }
        div {
            span { "Powered by " }
            a { href: "https://github.com/vmiklos/vmexam/tree/master/dioxus/rubik-scramble",
                "dioxus"
            }
            span { " and " }
            a { href: "https://crates.io/crates/kewb", "kewb" }
        }

        // Settings
        input { r#type: "checkbox", id: "settings-toggle", hidden: true }
        label {
            r#for: "settings-toggle",
            class: "gear-button",
            title: "Settings",
            "⚙ "
        }
        div { class: "settings-overlay",
            div { class: "settings-panel",
                label { r#for: "settings-toggle", class: "close-button", "✕" }

                h2 { "Settings" }

                label { r#for: "font-size-select", "Font size:" }
                select {
                    id: "font-size-select",
                    onchange: move |event| {
                        let value = event.value();
                        scramble_font_size.set(value.to_string());
                        local_storage_set_item("scrambleFontSize", &value);
                        Ok(())
                    },
                    option {
                        value: "xx-small",
                        selected: is_font_size_selected(scramble_font_size, "xx-small"),
                        "extra extra small"
                    }
                    option {
                        value: "x-small",
                        selected: is_font_size_selected(scramble_font_size, "x-small"),
                        "extra small"
                    }
                    option {
                        value: "small",
                        selected: is_font_size_selected(scramble_font_size, "small"),
                        "small"
                    }
                    option {
                        value: "medium",
                        selected: is_font_size_selected(scramble_font_size, "medium"),
                        "medium"
                    }
                    option {
                        value: "large",
                        selected: is_font_size_selected(scramble_font_size, "large"),
                        "large"
                    }
                    option {
                        value: "x-large",
                        selected: is_font_size_selected(scramble_font_size, "x-large"),
                        "extra large"
                    }
                    option {
                        value: "xx-large",
                        selected: is_font_size_selected(scramble_font_size, "xx-large"),
                        "extra extra large"
                    }
                    option {
                        value: "xxx-large",
                        selected: is_font_size_selected(scramble_font_size, "xxx-large"),
                        "extra extra extra large"
                    }
                }
            }
        }
    }
}
