// SPDX-License-Identifier: MIT
//! `ogm-plugin.toml`, from which releases are made, says what the plugin says.

use std::path::Path;

use ogm_plugin_release::Project;
use ogm_plugin_sdk::Plugin;

#[test]
fn the_release_file_matches_the_plugin() {
    let project = Project::load(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let manifest = ogm_plugin_example::ExamplePlugin.manifest();
    project.check(&manifest).unwrap();
}
