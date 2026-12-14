# Installing plug-ins in ArtCraft apps

Plug-ins from this repo are **WebAssembly** (`.wasm`) modules. Each host app documents the full ABI, sandbox limits, and `plugin.*` commands in its own tree — those pages are the **authoritative reference**:

| Host | Official plug-in documentation |
|------|--------------------------------|
| **PhotoCraft** | [storytold/photocraft — `docs/plugins.md`](https://github.com/storytold/photocraft/blob/main/docs/plugins.md) |
| **VectorCraft** | [storytold/vectorcraft — `docs/plugins.md`](https://github.com/storytold/vectorcraft/blob/main/docs/plugins.md) |
| **FigCraft** | [storytold/figcraft — `docs/plugins.md`](https://github.com/storytold/figcraft/blob/main/docs/plugins.md) |
| **EffectCraft** | [storytold/effectcraft — `docs/plugins.md`](https://github.com/storytold/effectcraft/blob/main/docs/plugins.md) |
| **AniCraft** | [storytold/anicraft — `docs/plugins.md`](https://github.com/storytold/anicraft/blob/main/docs/plugins.md) |

More Craft apps (FilmCraft, SoundCraft, …) are listed in [ARTCRAFT_HOST_APPS.md](ARTCRAFT_HOST_APPS.md). This repo does not ship plug-ins for them **yet**; install docs will be added here when modules land. **[Request a plug-in](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml)** for any host.

Build steps for a specific plug-in are always in that plug-in’s **README** (for example [`photoCraft_plugins/noise_generator/README.md`](photoCraft_plugins/noise_generator/README.md)).

---

## PhotoCraft

**Authoritative install details:** [Using plug-ins](https://github.com/storytold/photocraft/blob/main/docs/plugins.md#using-plug-ins) in PhotoCraft’s `docs/plugins.md`.

1. Build the `.wasm` (release, `wasm32-unknown-unknown`).
2. Install one of these ways:
   - **UI:** **Filter › Plug-ins › Install Plug-in…**, then choose the `.wasm` file. Installed filters appear under **Filter › Plug-ins**.
   - **Command:** `plugin.install` with `{"path": "/absolute/or/relative/path/to/plugin.wasm"}` on native builds, or `{"data": "<base64>"}` on the web build.
3. **Optional folder load (native):** **Edit › Preferences › Plug-ins** — enable *Use Additional Plug-ins Folder* and set *Additional Plug-ins Folder*. Every `*.wasm` in that folder (not recursive) is installed at startup. You can also use `plugin.reload` with a folder path.
4. **Run:** `plugin.run` with the manifest `id` and parameters, or pick the filter from the **Filter › Plug-ins** menu.

Example (after build), from the host command line / script interface:

```text
plugin.install {"path":".../noise_generator.wasm"}
plugin.run {"id":"org.artcraft.noise_generator","params":{"seed":42,"scale":32}}
```

---

## VectorCraft

**Authoritative install details:** [Using plug-ins](https://github.com/storytold/vectorcraft/blob/main/docs/plugins.md#using-plug-ins) in VectorCraft’s `docs/plugins.md`.

VectorCraft supports filters, live effects, importers, exporters, and panels; manifests declare `kind` and permissions. Install flow is similar to PhotoCraft:

1. Build or obtain a `.wasm` (or a JavaScript `.vcplugin` bundle where applicable).
2. **Install:** `plugin.install` with `{"path": "/path/to/plugin.wasm"}` on desktop, or `{"dataBase64": "…"}` where bytes are required. The desktop app and `vectorcraft-cli` persist modules in the **Plug-ins** folder beside preferences so they reload after restart.
3. **Bulk folder:** `plugin.reload` loads `*.wasm` / `*.vcplugin` from a folder (see upstream doc for limits and permission prompts).
4. **Run:** Object filters via `plugin.run`; live effects appear under **Effect › Plug-ins**; panels under **Window › Plug-ins**.

Some plug-ins need `grant`, `allowHeavy`, or `replace: true` — the host doc explains when. Use `plugin.inspect` to validate a file before installing.

---

## FigCraft

**Authoritative install details:** FigCraft’s full model (manifest, permissions, directories) is in [`docs/plugins.md`](https://github.com/storytold/figcraft/blob/main/docs/plugins.md). Install paths include:

1. **Development / local WASM:** **Plugins ▸ Development ▸ Import plugin from manifest…** (picks `figcraft-plugin.json` and the built module). For automation, `plugin.import` with `{path}` to a manifest or folder — see the command table in the upstream doc.
2. **Manage installed:** **Plugins ▸ Manage plugins…** — **Installed** tab (remove, update); **Browse** for server directories when configured.
3. **Session import (browser / tests):** `plugin.import` with `{manifest, wasm}` (base64 module) — session-only unless installed through the UI flow above.

FigCraft plug-ins use the same command surface as the CLI and MCP; permissions shown at import must match what the manifest requests.

---

## Troubleshooting

| Symptom | Check |
|---------|--------|
| Module rejected at install | Host doc **sandbox** section — no WASI/imports, size/memory/instruction limits, valid manifest JSON |
| Plug-in missing after restart | VectorCraft/PhotoCraft preference **Plug-ins** folder; FigCraft import vs session-only `plugin.import` |
| Wrong app | PhotoCraft plug-ins use `pc_*` exports; VectorCraft/FigCraft have their own ABI sections in each `plugins.md` |

When in doubt, read the **Using plug-ins** (and sandbox) sections in the host’s `docs/plugins.md` linked at the top of this page.