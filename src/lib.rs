// SPDX-License-Identifier: MIT
//! A plugin with one virtual lamp that can be switched on and dimmed. Replace it with your
//! device; README.md says how. The traits and the rules for what may run where:
//! docs/PLUGINS.md of ogm-sdk. `plugins/dummy` there has every kind of setting and control.

use std::sync::Mutex;

use ogm_plugin_sdk::prelude::*;
use ogm_plugin_sdk::schema::{DeviceClass, Field, Group, Kind, Setting, Unit, Widget};
use serde_json::json;

/// The first part of the ids of its devices, and its name in OGM's config files.
pub const PLUGIN_ID: &str = "example";
const MODEL: &str = "lamp";

#[derive(Default)]
pub struct ExamplePlugin;

#[async_trait]
impl Plugin for ExamplePlugin {
    /// Read before anything starts. `ogm-plugin.toml` says the same.
    fn manifest(&self) -> PluginManifest {
        PluginManifest {
            id: PLUGIN_ID.into(),
            name: "Example".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            license: env!("CARGO_PKG_LICENSE").into(),
            description: "A virtual lamp, to start a plugin from".into(),
            platforms: vec![Platform::Linux, Platform::Windows],
            // The USB devices it handles, such as `UsbId::new(0x046d, 0xc332)`. OGM makes the
            // udev rules from them that give users access.
            usb_ids: vec![],
            api_version: API_VERSION,
            kinds: vec![PluginKind::Driver],
        }
    }

    /// What is connected. Opens nothing. Real devices are looked for in
    /// `tokio::task::spawn_blocking` (`ogm-hid` lists HID devices).
    async fn discover(&self, _: &PluginContext) -> Result<Vec<DeviceInfo>> {
        // A serial number that stays the same: settings are stored by it.
        let serial = "0001";
        Ok(vec![DeviceInfo {
            id: DeviceId::new(PLUGIN_ID, MODEL, serial),
            plugin: PLUGIN_ID.into(),
            model: MODEL.into(),
            name: "Example lamp".into(),
            vendor: "Example".into(),
            class: DeviceClass::Other,
            serial: Some(serial.into()),
            connection: Connection::Virtual,
        }])
    }

    async fn open(&self, info: &DeviceInfo, ctx: DeviceContext) -> Result<Box<dyn Device>> {
        Ok(Box::new(Lamp::new(info.clone(), ctx)))
    }
}

// Makes the crate a plugin library.
ogm_plugin_sdk::export_plugin!(ExamplePlugin);

struct Lamp {
    info: DeviceInfo,
    ctx: DeviceContext,
    /// A real driver writes to the device instead and keeps what it cannot read back.
    values: Mutex<Values>,
}

/// What the lamp has. The app and the command line are made from this.
pub fn descriptor() -> DeviceDescriptor {
    DeviceDescriptor {
        groups: vec![
            Group::new("light", "Light")
                .icon("lightbulb")
                .setting(
                    Setting::new("on", "On", Kind::Bool)
                        .default_value(false)
                        .widget(Widget::Switch),
                )
                .setting(
                    Setting::new(
                        "brightness",
                        "Brightness",
                        Kind::int_with(1, 100, 1, Some(Unit::Percent)),
                    )
                    .default_value(80)
                    .widget(Widget::Slider),
                ),
        ],
        state: vec![Field::new(
            "power",
            "Power",
            Kind::float(0.0, 10.0, Some(Unit::Watt)),
        )],
        class: DeviceClass::Other,
        ..DeviceDescriptor::default()
    }
}

impl Lamp {
    fn new(info: DeviceInfo, ctx: DeviceContext) -> Self {
        Self {
            info,
            ctx,
            values: Mutex::new(descriptor().defaults()),
        }
    }

    fn values(&self) -> std::sync::MutexGuard<'_, Values> {
        self.values.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl Device for Lamp {
    fn info(&self) -> &DeviceInfo {
        &self.info
    }

    fn descriptor(&self) -> DeviceDescriptor {
        descriptor()
    }

    /// The settings at `paths`, or all of them.
    async fn get(&self, paths: &[String]) -> Result<Values> {
        let values = self.values();
        let wanted = |path: &String| paths.is_empty() || paths.contains(path);
        Ok(values
            .iter()
            .filter(|(path, _)| wanted(path))
            .map(|(path, value)| (path.clone(), value.clone()))
            .collect())
    }

    /// The host has checked `changes` against the descriptor.
    async fn apply(&self, changes: &Values) -> Result<ApplyReport> {
        self.values().extend(changes.clone());
        self.ctx.emit_settings(changes.clone());
        Ok(ApplyReport {
            applied: changes.keys().cloned().collect(),
            ..ApplyReport::default()
        })
    }

    /// Actions of the descriptor, such as "restore defaults". The lamp has none.
    async fn invoke(&self, action: &str, _: Value) -> Result<Value> {
        Err(PluginError::UnknownAction(action.into()))
    }

    async fn read_state(&self) -> Result<Values> {
        let values = self.values();
        let on = values["light.on"] == true;
        let percent = values["light.brightness"].as_f64().unwrap_or_default();
        let watts = if on { percent / 10.0 } else { 0.0 };
        Ok(Values::from([("power".into(), json!(watts))]))
    }
}
