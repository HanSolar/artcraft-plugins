# Contributing

Thanks for helping improve ArtCraft plugins. This monorepo holds open-source WebAssembly plug-ins for the [ArtCraft craft suite](https://github.com/storytold/artcraft) — all host apps over time ([ARTCRAFT_HOST_APPS.md](ARTCRAFT_HOST_APPS.md)).

## Request a plug-in (no code required)

Ideas belong in GitHub issues, not pull requests. See [PLUGIN_REQUESTS.md](PLUGIN_REQUESTS.md) and use the [**Plugin request**](https://github.com/HanSolar/artcraft-plugins/issues/new?template=plugin_request.yml) template.

## Before you code

1. Read the host ABI for the app you are targeting:
   - [PhotoCraft plugins.md](https://github.com/storytold/photocraft/blob/main/docs/plugins.md)
   - [VectorCraft plugins.md](https://github.com/storytold/vectorcraft/blob/main/docs/plugins.md)
   - [FigCraft plugins.md](https://github.com/storytold/figcraft/blob/main/docs/plugins.md)
   - [EffectCraft plugins.md](https://github.com/storytold/effectcraft/blob/main/docs/plugins.md) · [AniCraft plugins.md](https://github.com/storytold/anicraft/blob/main/docs/plugins.md)
   - End-user install summary: [INSTALL_PLUGINS.md](INSTALL_PLUGINS.md) · host roadmap: [ARTCRAFT_HOST_APPS.md](ARTCRAFT_HOST_APPS.md)
2. PhotoCraft plug-ins must be `wasm32-unknown-unknown` with **no host imports**, deterministic output, and in-place `f32` sample processing unless the upstream ABI changes.
3. Prefer a new subdirectory under the matching `{app}Craft_plugins/` folder with its own `Cargo.toml`, `README.md`, and build instructions.

## Development workflow

1. Fork [HanSolar/artcraft-plugins](https://github.com/HanSolar/artcraft-plugins) on GitHub.
2. Create a branch from `main` (`feature/my-plugin-name` or `fix/issue-description`).
3. Build and test locally (see each plug-in README). Typical PhotoCraft flow:

   ```bash
   cd photoCraft_plugins/noise_generator
   rustup target add wasm32-unknown-unknown
   cargo test
   cargo build --release --target wasm32-unknown-unknown
   ```

4. Open a pull request against `main` with:
   - What changed and which host app it targets
   - How you tested (commands + result)
   - License note: you agree your contribution is licensed under MIT OR Apache-2.0, same as this repo

## Commit authorship

**Maintainer and copyright holder:** Solo Indie.

- Do **not** add `Co-authored-by:` lines for AI tools (Cursor, Grok, `cursoragent@cursor.com`, or similar) — assistants are tools, not co-authors of this project.
- Commit messages should describe the change only; legal attribution stays **Solo Indie** in licenses and plug-in manifests unless the maintainer states otherwise.

## Commit authorship

**Maintainer and copyright holder:** Solo Indie.

- Do **not** add `Co-authored-by:` lines for AI tools (Cursor, Grok, `cursoragent@cursor.com`, or similar) — assistants are tools, not co-authors of this project.
- Commit messages should describe the change only; legal attribution stays **Solo Indie** in licenses and plug-in manifests unless the maintainer states otherwise.

## Code style

- Descriptive names; keep plug-in logic testable and deterministic.
- Do not commit build artefacts (`target/`, `*.wasm` except checked-in fixtures), secrets, or local-only agent files (`.cursor/`, `AGENTS.md`).

## Questions

Open a [GitHub Discussion](https://github.com/HanSolar/artcraft-plugins/discussions) or an issue if you are unsure about ABI fit or scope before a large change.

## Optional donations

Code contributions are the main way to help. If you also want to tip the maintainer, see the **Support / donations** section in [README.md](README.md) (PayPal). Donations are never required for use or redistribution under the project license.