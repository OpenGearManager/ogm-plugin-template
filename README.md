# ogm-plugin-template

A plugin for [OpenGearManager](https://github.com/OpenGearManager/OpenGearManager) (OGM) to start
your own from: a virtual lamp that can be switched on and dimmed. It builds, has tests, and makes
releases. Our own plugins (`ogm-plugin-*`) are made like this one.

OGM configures peripherals and hardware on Linux and Windows. A plugin is a library that describes
its devices and their settings; the app, the command line and the config files come from that
description, so a plugin has no user interface of its own. How it works:
[docs/PLUGINS.md of ogm-sdk](https://github.com/OpenGearManager/ogm-sdk/blob/main/docs/PLUGINS.md).

## Start a plugin

1. Press "Use this template" on GitHub, or copy the folder without `.git`. Call the repository
   `ogm-plugin-<name>`.
2. Rename it:
   - `Cargo.toml`: `name` (`ogm-plugin-<name>`), `description`, `authors`, `repository`,
   - `src/lib.rs`: `PLUGIN_ID` (the first part of device ids and the name in config files: do not
     change it later), `ExamplePlugin`, and the manifest,
   - `ogm-plugin.toml`: the same id, name and description again. A test compares them,
   - `tests/*.rs`: the crate is `ogm_plugin_<name>` now.
3. Delete `.github/workflows/plugin-ci.yml` and `plugin-release.yml`: those are for everybody and
   stay here. Your `ci.yml` and `release.yml` call them.
4. Write a README, and put notes on the device's protocol, with their sources, into
   `docs/protocols/`.
5. Replace the lamp with your device:
   - `discover` lists what is connected and opens nothing; `open` returns a `Device`,
   - `descriptor` says what it has. Declare [standard
     capabilities](https://github.com/OpenGearManager/ogm-sdk/tree/main/crates/ogm-capabilities)
     where they fit (battery, lighting, keys and dials, ...), so that OGM knows what they are,
   - for USB and Bluetooth devices use `ogm-hid`, and put their ids into `usb_ids`: OGM makes the
     udev rules from them. Keep the transport behind a trait, so that tests can simulate it,
   - calls must not block; use `tokio::task::spawn_blocking` for slow I/O.

   The `dummy` plugin of ogm-sdk has every kind of setting and control, action providers use
   `export_actions!`, and a plugin that needs its own process (another license, root) comes with a
   small library that forwards to it (docs/PLUGINS.md §6 and §7).

## Try it

```sh
cargo test --workspace
cargo build --release
mkdir -p ~/.local/share/ogm/plugins
cp target/release/libogm_plugin_example.so ~/.local/share/ogm/plugins/
systemctl --user restart ogm
ogm plugins                         # is it loaded?
ogm devices                         # its devices; `ogm manage <number>` to use one
```

`OGM_PLUGIN_PATH=target/release ogm --direct devices` tries it without installing it. That is a second
OGM with your settings: stop the daemon first.

## The files

| File | What |
|---|---|
| `src/`, `Cargo.toml`, `Cargo.lock` | The plugin. The library type is `cdylib`; `rlib` is for the tests |
| `ogm-plugin.toml` | What it is, for which platforms to test and release, extra files and packages ([format](https://github.com/OpenGearManager/ogm-sdk/blob/main/docs/RELEASES.md)) |
| `tests/plugin.rs` | The plugin under `ogm-plugin-host`, which finds, opens and checks devices as the daemon does |
| `tests/release.rs` | Compares `ogm-plugin.toml` with the plugin |
| `.github/workflows/ci.yml`, `release.yml` | Call the workflows below |
| `deny.toml` | Which licenses and sources dependencies may have (`cargo deny check`) |
| `LICENSE` | MIT. If you use code under another license, that decides |

## CI and releases

The workflows are written once, here, and called by every plugin at the tag `v1`:

- `plugin-ci.yml`, on pull requests and pushes to `main`: formatting, clippy without warnings, tests
  on each platform of `ogm-plugin.toml`, licenses, and the tests with the daemon if there are any
  (`e2e`).
- `plugin-release.yml`, on a tag `v<version>`: builds the library and the extra files for each
  platform and makes a GitHub release with them, `SHA256SUMS` and `ogm-plugin.json`, which says what
  the release has. It is a draft until everything is there.

To release: change `version` in `Cargo.toml`, run `cargo check` so that `Cargo.lock` follows, commit, then

```sh
git tag v0.2.0 && git push origin main v0.2.0
```

A version like `0.2.0-beta.1` becomes a pre-release, which `releases/latest` does not show.

### Changing the workflows

`v1` moves with every change that the callers do not notice; one that needs something new from them is
`v2`. They name the tag of ogm-sdk whose `ogm-plugin-release` they use (`OGM_SDK_TAG`). Other
people's actions are pinned by commit.

## License

MIT, see [LICENSE](LICENSE). It is that of the template; your plugin may have another.
