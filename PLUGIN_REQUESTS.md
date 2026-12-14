# Request a new plug-in

You can ask for new **ArtCraft** plug-ins here — for **any** Craft host app (PhotoCraft, VectorCraft, FigCraft, EffectCraft, FilmCraft, SoundCraft, **NoteCraft**, …). See [ARTCRAFT_HOST_APPS.md](ARTCRAFT_HOST_APPS.md) for the full list and what ships today vs **Coming soon**.

## How to submit

1. Check [existing issues](https://github.com/HanSolar/artcraft-plugins/issues?q=is%3Aissue+label%3Aplugin-request) for similar ideas. Comment on an open request instead of duplicating.
2. Open a **[Plugin request](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml)** issue (GitHub form). Include:
   - **Host app** (which product should run it)
   - **Working name** and a clear **what it should do**
   - Optional: parameters, references, whether you can help build or test

## What happens next

| Step | What it means |
|------|----------------|
| **Triage** | Maintainer or community may ask questions or refine scope |
| **ABI check** | PhotoCraft / VectorCraft plug-ins must fit the host [wasm ABI](https://github.com/storytold/photocraft/blob/main/docs/plugins.md) (no custom host APIs in v1) |
| **Implementation** | Anyone can implement — you, a contributor, or a maintainer — via pull request in this repo |
| **Priority** | Requests inform roadmap; they are **not** a commitment unless someone picks them up |

## Good requests

- **Specific:** “Seeded cross-hatch shading from luminance” beats “better art tools.”
- **Feasible for wasm:** per-pixel or band-based work; deterministic where the ABI requires it.
- **One plug-in per issue:** split unrelated ideas into separate requests.

## Build it yourself

You do not need approval to start coding. Fork the repo, add a folder under `photoCraft_plugins/`, `figCraft_plugins/`, or `vectorCraft_plugins/`, and open a pull request — see [CONTRIBUTING.md](CONTRIBUTING.md). Mention the request issue in the PR (`Fixes #123` or “implements request #123”) so we can link them.

## Bugs vs requests

- **Broken behaviour** in an existing plug-in → open a normal **bug** issue with repro steps.
- **New capability** → use the **Plugin request** template above.