# ArtCraft plugins

**Build, share, and improve plug-ins for the ArtCraft apps** — a family of creative tools in the Storytold craft suite. This repository is a home for **free, open-source** extensions: small WebAssembly modules that add filters, generators, and effects inside each app’s plug-in system.

Whether you use PhotoCraft for image editing, VectorCraft for vector work, or FigCraft for figure/diagram workflows, you can find reference plug-ins here, learn from their source, and ship your own. Everything is meant to be **forked, studied, and contributed back** — pull requests and new plug-in folders are welcome.

| | |
|---|---|
| **Host apps** | PhotoCraft · FigCraft · VectorCraft |
| **Technology** | Rust → `wasm32-unknown-unknown` (per host ABI) |
| **License** | MIT OR Apache-2.0 — [LICENSE-MIT](LICENSE-MIT) · [LICENSE-APACHE](LICENSE-APACHE) |
| **Contribute** | [CONTRIBUTING.md](CONTRIBUTING.md) · [github.com/HanSolar/artcraft-plugins](https://github.com/HanSolar/artcraft-plugins) |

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

PhotoCraft ABI: [plugins.md](https://github.com/storytold/photocraft/blob/main/docs/plugins.md).

## Support / donations

These plug-ins are **free and open source** (MIT OR Apache-2.0). Contributions via code and issues are always welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).

If you would like to **optionally** support continued work with a one-time tip:

| | |
|---|---|
| **PayPal** | [paypal.me/soloindie](https://www.paypal.me/soloindie) |

Donations are voluntary, not required to use, fork, or redistribute this software.
