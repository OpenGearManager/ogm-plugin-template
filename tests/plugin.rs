// SPDX-License-Identifier: MIT
//! The plugin in the host the daemon uses, which checks everything against the descriptor.

use std::sync::Arc;

use ogm_plugin_example::{ExamplePlugin, descriptor};
use ogm_plugin_host::PluginHost;
use ogm_plugin_sdk::Values;
use serde_json::json;

#[test]
fn the_descriptor_is_valid() {
    let descriptor = descriptor();
    let mut problems = descriptor.check();
    problems.extend(ogm_capabilities::check(&descriptor));
    assert!(problems.is_empty(), "{problems:?}");
    descriptor.validate_values(&descriptor.defaults()).unwrap();
}

#[tokio::test]
async fn settings_and_state() {
    let mut host = PluginHost::new();
    host.register(Arc::new(ExamplePlugin)).unwrap();
    let devices = host.discover().await;
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].id.as_str(), "example:lamp:0001");
    let lamp = host.open(&devices[0].id).await.unwrap();

    let changes = Values::from([
        ("light.on".into(), json!(true)),
        ("light.brightness".into(), json!(50)),
    ]);
    let report = lamp.apply(&changes).await.unwrap();
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(lamp.get(&[]).await.unwrap(), changes);
    assert_eq!(lamp.read_state().await.unwrap()["power"], json!(5.0));

    // The host refuses what the descriptor does not allow.
    let too_much = Values::from([("light.brightness".into(), json!(101))]);
    assert!(lamp.apply(&too_much).await.is_err());
}
