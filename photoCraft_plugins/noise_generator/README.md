# Noise Generator

Simple seeded **value-noise / fBm** filter for [PhotoCraft](https://github.com/storytold/photocraft) (ABI v1).

| | |
|---|---|
| Plug-in id | `org.artcraft.noise_generator` |
| Kind | filter (`area: canvas`) |
| Licence | MIT OR Apache-2.0 |

## Parameters

| Param | Type | Default | Notes |
|-------|------|---------|-------|
| `seed` | int | 42 | Deterministic seed |
| `scale` | number (px) | 32 | Wavelength in document pixels |
| `octaves` | int 1–8 | 4 | fBm octaves |
| `amount` | number 0–100 | 100 | Blend over existing colour |
| `mono` | bool | true | Same noise on RGB; false = RGB channels use offset seeds |

## Build

```powershell
rustup target add wasm32-unknown-unknown
cargo test
cargo build --release --target wasm32-unknown-unknown
```

Artefact: `target/wasm32-unknown-unknown/release/noise_generator.wasm`

## Install in PhotoCraft

See [INSTALL_PLUGINS.md](../../INSTALL_PLUGINS.md#photocraft) and the official [Using plug-ins](https://github.com/storytold/photocraft/blob/main/docs/plugins.md#using-plug-ins) section.

```text
plugin.install {"path":".../noise_generator.wasm"}
plugin.run {"id":"org.artcraft.noise_generator","params":{"seed":42,"scale":32}}
```

Or **Filter › Plug-ins › Install Plug-in…**.

## Contract

[PhotoCraft plugins.md](https://github.com/storytold/photocraft/blob/main/docs/plugins.md)
