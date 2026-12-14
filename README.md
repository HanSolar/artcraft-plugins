# ArtCraft plugins

**Build, share, and improve plug-ins for the ArtCraft apps** — a family of creative tools in the Storytold craft suite. This repository is a home for **free, open-source** extensions: small WebAssembly modules that add filters, generators, and effects inside each app’s plug-in system.

Whether you use PhotoCraft for image editing, VectorCraft for vector work, or FigCraft for figure/diagram workflows, you can find reference plug-ins here, learn from their source, and ship your own. Everything is meant to be **forked, studied, and contributed back** — pull requests and new plug-in folders are welcome.

| | |
|---|---|
| **Host apps** | PhotoCraft · FigCraft · VectorCraft |
| **Technology** | Rust → `wasm32-unknown-unknown` (per host ABI) |
| **License** | MIT OR Apache-2.0 — [LICENSE-MIT](LICENSE-MIT) · [LICENSE-APACHE](LICENSE-APACHE) |
| **Contribute** | [CONTRIBUTING.md](CONTRIBUTING.md) · [github.com/HanSolar/artcraft-plugins](https://github.com/HanSolar/artcraft-plugins) |
| **Request a plug-in** | [PLUGIN_REQUESTS.md](PLUGIN_REQUESTS.md) · [open a request](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml) |
| **Install in an app** | [INSTALL_PLUGINS.md](INSTALL_PLUGINS.md) · official [PhotoCraft](https://github.com/storytold/photocraft/blob/main/docs/plugins.md) / [VectorCraft](https://github.com/storytold/vectorcraft/blob/main/docs/plugins.md) / [FigCraft](https://github.com/storytold/figcraft/blob/main/docs/plugins.md) docs |

> **Note:** [WorldForge](photoCraft_plugins/worldforge/) was previously published as a standalone repo ([HanSolar/worldforge](https://github.com/HanSolar/worldforge)). This monorepo is the canonical home for ongoing plugin work; the standalone repo may be archived or pointed here later.

## Layout

| Folder | Host app |
|--------|----------|
| [`photoCraft_plugins/`](photoCraft_plugins/) | [PhotoCraft](https://github.com/storytold/photocraft) |
| [`figCraft_plugins/`](figCraft_plugins/) | FigCraft |
| [`vectorCraft_plugins/`](vectorCraft_plugins/) | [VectorCraft](https://github.com/storytold/vectorcraft) |

Each plug-in lives in its own subdirectory with its own `Cargo.toml`, README, and build steps.

## PhotoCraft plug-ins

| Plug-in | Description |
|---------|-------------|
| [`photoCraft_plugins/worldforge`](photoCraft_plugins/worldforge) | Deterministic procedural world maps |
| [`photoCraft_plugins/noise_generator`](photoCraft_plugins/noise_generator) | Simple seeded noise filter |
| [`photoCraft_plugins/grid_generator`](photoCraft_plugins/grid_generator) | Grid pattern generator (PhotoCraft wasm) |

**Install:** build a plug-in’s `.wasm` (see its README), then follow [INSTALL_PLUGINS.md](INSTALL_PLUGINS.md) for PhotoCraft, VectorCraft, or FigCraft menus and `plugin.*` commands. **ABI reference:** [PhotoCraft plugins.md](https://github.com/storytold/photocraft/blob/main/docs/plugins.md) (pixel filters), [VectorCraft plugins.md](https://github.com/storytold/vectorcraft/blob/main/docs/plugins.md), [FigCraft plugins.md](https://github.com/storytold/figcraft/blob/main/docs/plugins.md).

## Request a new plug-in

Missing a filter or generator? **Suggest one** — we track ideas as GitHub issues so anyone can discuss, vote with reactions, or implement them.

1. Read [PLUGIN_REQUESTS.md](PLUGIN_REQUESTS.md) (what makes a good request, ABI limits, how priority works).
2. Search [existing plug-in requests](https://github.com/HanSolar/artcraft-plugins/issues?q=is%3Aissue+label%3Aplugin-request).
3. **[Open a plug-in request](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml)** with the short form (host app, name, behaviour, optional references).

You can also implement a request yourself and link the issue in your pull request — no need to wait for maintainer approval to start.

## Support / donations

These plug-ins are **free and open source** (MIT OR Apache-2.0). Contributions via code and issues are always welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).

If you would like to **optionally** support continued work with a one-time tip:

| | |
|---|---|
| **PayPal** | [paypal.me/soloindie](https://www.paypal.me/soloindie) |

Donations are voluntary, not required to use, fork, or redistribute this software.
