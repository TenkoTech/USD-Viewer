//! Pick scene shortcuts and camera increments without reading a scene.
use serde_json::Value;
use tenko_layout_sdk::{bindings, Settings};

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "cameras" => &["previous-camera", "next-camera", "free-camera", "level"],
        "mesh" => &["shaded", "wire", "points", "turn-right"],
        _ => &["turn-left", "turn-right", "overhead", "level"],
    }
}

fn degrees(tool: &str, settings: &Settings<'_>) -> Option<u32> {
    match tool {
        "turn-left" | "turn-right" => Some(settings.number("turn", 90)),
        "overhead" => Some(settings.number("elevation", 90)),
        _ => None,
    }
}

struct Scene;
impl bindings::exports::nucleus::public_widget::widget::Guest for Scene {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        let input: Value = serde_json::from_str(&props).map_err(|_| "Invalid settings")?;
        if input["sceneAnglesVersion"].as_u64() == Some(1) {
            tenko_layout_sdk::render_with(&props, tools, degrees)
        } else {
            tenko_layout_sdk::render(&props, tools)
        }
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> {
        Ok(None)
    }
}

bindings::export!(Scene with_types_in bindings);
