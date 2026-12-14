# ArtCraft plugins

**Build, share, and improve plug-ins for the ArtCraft apps** — a family of creative tools in the Storytold craft suite. This repository is a home for **free, open-source** extensions: small WebAssembly modules that add filters, generators, and effects inside each app’s plug-in system.

Plug-ins are planned for the whole **[ArtCraft](https://github.com/storytold/artcraft)** craft suite (PhotoCraft, **VectorCraft** vector illustration, FigCraft, EffectCraft, FilmCraft, and the other Craft apps). Today **PhotoCraft** ships first-party examples here; other host folders are **Coming soon** — see the [full host list](ARTCRAFT_HOST_APPS.md) and **[request](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml)** what you want built next.

| | |
|---|---|
| **Host apps** | [ARTCRAFT_HOST_APPS.md](ARTCRAFT_HOST_APPS.md) — all Craft apps + roadmap |
| **Technology** | Rust → `wasm32-unknown-unknown` (per host ABI) |
| **License** | MIT OR Apache-2.0 — [LICENSE-MIT](LICENSE-MIT) · [LICENSE-APACHE](LICENSE-APACHE) |
| **Contribute** | [CONTRIBUTING.md](CONTRIBUTING.md) · [github.com/HanSolar/artcraft-plugins](https://github.com/HanSolar/artcraft-plugins) |
| **Request a plug-in** | [PLUGIN_REQUESTS.md](PLUGIN_REQUESTS.md) · [open a request](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml) |
| **Install in an app** | [INSTALL_PLUGINS.md](INSTALL_PLUGINS.md) · official [PhotoCraft](https://github.com/storytold/photocraft/blob/main/docs/plugins.md) / [VectorCraft](https://github.com/storytold/vectorcraft/blob/main/docs/plugins.md) / [FigCraft](https://github.com/storytold/figcraft/blob/main/docs/plugins.md) docs |

> **Note:** [WorldForge](photoCraft_plugins/worldforge/) was previously published as a standalone repo ([HanSolar/worldforge](https://github.com/HanSolar/worldforge)). This monorepo is the canonical home for ongoing plugin work; the standalone repo may be archived or pointed here later.

## All ArtCraft host apps

We intend to ship plug-ins for **every** Craft app over time. Status, upstream links, and repo folders:

| Status | Apps |
|--------|------|
| **Available** | [PhotoCraft](photoCraft_plugins/) — plug-ins listed below |
| **Coming soon** | [VectorCraft](vectorCraft_plugins/), [FigCraft](figCraft_plugins/), [EffectCraft](effectCraft_plugins/), [AniCraft](aniCraft_plugins/), [FilmCraft](filmCraft_plugins/), [LightCraft](lightCraft_plugins/), [DesignCraft](designCraft_plugins/), [WordCraft](wordCraft_plugins/), [PdfCraft](pdfCraft_plugins/), [SoundCraft](soundCraft_plugins/), [LoopCraft](loopCraft_plugins/), [TextureCraft](textureCraft_plugins/), [MaterialCraft](materialCraft_plugins/), [CADCraft](cadCraft_plugins/), [GridCraft](gridCraft_plugins/), [DeckCraft](deckCraft_plugins/), [NoteCraft](noteCraft_plugins/) (community) |

Full table: **[ARTCRAFT_HOST_APPS.md](ARTCRAFT_HOST_APPS.md)**. Missing something? **[Request a plug-in](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml)** for any host.

Each shipped plug-in lives in its host folder with its own `Cargo.toml`, README, and build steps.

## PhotoCraft plug-ins

| Plug-in | Description |
|---------|-------------|
| [`photoCraft_plugins/worldforge`](photoCraft_plugins/worldforge) | Deterministic procedural world maps |
| [`photoCraft_plugins/noise_generator`](photoCraft_plugins/noise_generator) | Simple seeded noise filter |
| [`photoCraft_plugins/grid_generator`](photoCraft_plugins/grid_generator) | Grid pattern generator (PhotoCraft wasm) |

**Install:** [INSTALL_PLUGINS.md](INSTALL_PLUGINS.md) · **ABI:** [PhotoCraft plugins.md](https://github.com/storytold/photocraft/blob/main/docs/plugins.md).

## VectorCraft plug-ins

**Coming soon.** Vector illustration and object filters — folder: [`vectorCraft_plugins/`](vectorCraft_plugins/). Upstream ABI: [VectorCraft plugins.md](https://github.com/storytold/vectorcraft/blob/main/docs/plugins.md). **[Request a VectorCraft plug-in](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml)**.

## FigCraft plug-ins

**Coming soon.** UI design and prototyping — [`figCraft_plugins/`](figCraft_plugins/). [FigCraft plugins.md](https://github.com/storytold/figcraft/blob/main/docs/plugins.md). **[Request a FigCraft plug-in](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml)**.

## Other Craft apps (Coming soon)

EffectCraft, AniCraft, FilmCraft, LightCraft, DesignCraft, WordCraft, PdfCraft, SoundCraft, LoopCraft, TextureCraft, MaterialCraft, CADCraft, GridCraft, DeckCraft, and **NoteCraft** each have a reserved `{app}Craft_plugins/` folder with a short README (NoteCraft is a [community app](https://github.com/AlienTechSoftware/notecraft) in the ArtCraft Launcher catalog). No modules here yet — **[open a plug-in request](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml)** to prioritise a host or idea. See [ARTCRAFT_HOST_APPS.md](ARTCRAFT_HOST_APPS.md).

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

**Maintainer:** [SoloIndie](https://github.com/HanSolar) ([paypal.me/soloindie](https://www.paypal.me/soloindie))
