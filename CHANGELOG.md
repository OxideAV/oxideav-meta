# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.9](https://github.com/OxideAV/oxideav-meta/compare/v0.0.8...v0.0.9) - 2027-01-01

### Added

- register software backends without loading hardware drivers

## [0.0.8](https://github.com/OxideAV/oxideav-meta/compare/v0.0.7...v0.0.8) - 2026-12-28

### Other

- Off-umbrella proof: the consumer asks for oxideav-core 0.3
- Require oxideav-core 0.3

## [0.0.7](https://github.com/OxideAV/oxideav-meta/compare/v0.0.6...v0.0.7) - 2026-12-27

### Other

- Register the hls container

### Added

- `hls` feature: `oxideav-hls` registers the `hls` container (HTTP Live
  Streaming playlists, `.m3u8`). Part of the `audio` and `video`
  presets.

## [0.0.6](https://github.com/OxideAV/oxideav-meta/compare/v0.0.5...v0.0.6) - 2026-12-24

### Other

- Register the Linux hardware backends on fullrust too

## [0.0.5](https://github.com/OxideAV/oxideav-meta/compare/v0.0.4...v0.0.5) - 2026-12-13

### Other

- Register published audio and video backends through the default and per-crate presets

### Added

- The audio preset includes Cook, DTS, MIDI and WavPack. The video
  preset includes EVC, Indeo 3 and 5, Lagarith and VC-2. Each sibling
  can also be enabled individually.

## [0.0.4](https://github.com/OxideAV/oxideav-meta/compare/v0.0.3...v0.0.4) - 2026-11-08

### Other

- NSF / NSFe playback in the audio preset (oxideav-nsf register! hook)
- edition 2024, MSRV 1.95

### Added

- `nsf` feature (in the `audio` preset): NSF / NSFe playback through
  `oxideav-nsf`, so the `oxideav` CLI and `oxideplay` open `.nsf` files.

### Changed

- edition 2024, MSRV 1.95

## [0.0.3](https://github.com/OxideAV/oxideav-meta/compare/v0.0.2...v0.0.3) - 2026-10-14

### Other

- the published crate must register too — normalized-manifest rule, parser harness, off-umbrella proof
- off-umbrella proof — package, unpack outside the checkout, build + test a crates.io consumer
- read the normalized manifest cargo ships — register_all was empty for every crates.io consumer

### Fixed

- `register_all` is no longer empty when `oxideav-meta` is consumed from crates.io. `build.rs` only understood the in-tree manifest shape (inline `oxideav-x = { … }` lines under `[dependencies]`); the normalized manifest cargo writes into the published `.crate` has one `[dependencies.oxideav-x]` / `[target.'cfg(…)'.dependencies.oxideav-x]` table per dependency, so 0.0.2 found no sibling at all outside the umbrella and every consumer got an empty context. The manifest walker (`build/manifest.rs`) now reads both shapes (including cargo's double-quoted `cfg(…)` keys, quoted and dotted dependency keys), produces the same sorted list for either, and the build fails loud if it cannot find `oxideav-core` or meets an `oxideav-*` dependency under an unknown target gate — an empty `register_all` can no longer ship silently. Generated output for the in-tree manifest is byte-identical to before.

### Added

- `tests/build_script_parser.rs` — the build script's manifest walker, included verbatim, locked against the in-tree fixture, a trimmed real `cargo package` output (`tests/fixtures/normalized.toml`), a synthesized normalization of the live `Cargo.toml`, and the header / key edge cases; both shapes must yield the identical dependency list.
- `off-umbrella` CI job + `tests/off_umbrella/run.sh`: packages the crate, unpacks the `.crate` outside the checkout, and builds + tests a small consumer against it with `png` / `farbfeld` / `qoi` from crates.io — asserts `ENABLED_SIBLINGS` and that `register_all` resolves the `png` decoder, container and demuxer. The README records the standing rule that `build.rs` must keep parsing the normalized manifest on its own.

### Changed

- Codec / container / filter / source siblings are required as `"0"` (any 0.x): meta reaches them only through the `oxideav_core::register!` entry, so no API contract is needed and a sibling's minor bump must never leave two copies in a consumer's graph. Dependencies meta calls real functions on keep a versioned line: `oxideav-core` (`0.1`), `oxideav-mesh3d` + the 3D format crates (`0.0`, `register(&mut Mesh3DRegistry)`), `oxideav-render` (`0.0`, `register_into`).
- `oxideav-webp` requirement moves to the 0.3 line (0.2 predates the image-crate contract and the registry container; the umbrella was linking both).

### Added

- `bmp`, `ico` and `tiff` features wire oxideav-bmp, oxideav-ico and oxideav-tiff into `register_all` (image-codec category, part of the `image` group); they were the three image crates the umbrella had but meta did not.

## [0.0.2](https://github.com/OxideAV/oxideav-meta/compare/v0.0.1...v0.0.2) - 2026-10-04

### Added

- populate_render_registry — Phase C-3a wire render backends into meta
- optional oxideav-render dep + render feature (Phase A scaffold)
- add mpegts container + transitively pull it from bluray

### Other

- wire oxideav-step into populate_mesh3d_registry and the 3d preset
- wire oxideav-x3d into populate_mesh3d_registry and the 3d preset
- wire oxideav-ifc + oxideav-vrml into populate_mesh3d_registry and the 3d preset
- wire oxideav-heif 0.0.2 into the image / pure-rust / all bundles
- wire oxideav-mov / oxideav-tta / oxideav-svq / oxideav-riff + registry-collision audit
- wire oxideav-wma + oxideav-musepack into the audio / pure-rust / all bundles (0.0.3 rebaseline carries the entry points)
- wire oxideav-ape into the audio / pure-rust / all bundles (v0.0.3 carries the entry point)
- wire oxideav-embroidery under the new asset-codec category (v0.0.2 carries the entry point)
- wire pcx into the image bundle (v0.1.1 carries the entry point)
- wire farbfeld / hdr / tga / wbmp into the image bundle
- oxideav-prores 0.0 -> 0.1 (v0.1.0 released — 100% promotion)
- follow oxideav-pdf 0.2 (major-bump pin propagation)
- add CI / crates.io / docs.rs / MIT-license badges
- ENABLED_SIBLINGS_BY_CATEGORY + const fn category_of()
- drop release-plz.toml — use release-plz defaults across the workspace
- wire 7 new siblings — cinepak + huffyuv + magicyuv + utvideo + shorten + dvd + vfw
- expose ENABLED_SIBLINGS + ENABLED_SIBLINGS_ALL introspection slices
- README + smoke test: catch up with current oxideav-meta API
- bump oxideav-webp pin 0.1 → 0.2
- bump oxideav-vp8 dependency pin 0.1 → 0.2
- add oxideav-bluray to source-drivers preset
- also SKIP oxideav-fbx in codec register_all walk
- wire oxideav-fbx into Mesh3DRegistry under `fbx` / `3d` feature

### Added

- `heif` feature: wire `oxideav-heif` 0.0.2 (HEIF / HEIC / MIAF container:
  `heif` demuxer probing the HEIF-family `ftyp` brands, `heif` still codec
  decoder + encoder, image-sequence tracks) — `image` / `pure-rust` /
  `all`. `.avif` files keep resolving to `oxideav-avif` first through
  the registry's probe priorities; `oxideav-heif` claims them only when
  `avif` is not enabled.

- `mov`, `tta`, `svq` and `riff` features: wire the four published
  siblings that were missing from the aggregator.
  - `mov` (`oxideav-mov` 0.0.5, QTFF demuxer + muxer, `.mov` / `.qt`,
    `ftyp qt  ` probe) — `audio` / `video` / `pure-rust` / `all`.
  - `tta` (`oxideav-tta` 0.0.4, True Audio codec + raw `.tta` demuxer,
    `TTA1` probe) — `audio` / `pure-rust` / `all`.
  - `svq` (`oxideav-svq` 0.0.3, Sorenson SVQ1 codec + SVQ3 decoder,
    `SVQ1` / `svqi` / `SVQ3` FourCC claims) — `video` / `pure-rust` /
    `all`.
  - `riff` (`oxideav-riff` 0.0.2, RIFF chunk-walker + WAV/BWF metadata
    decoders) — `audio` / `video` / `pure-rust` / `all`. Library-only:
    the crate exposes no `register` entry point, so `register_all`
    emits no call for it (build.rs `LIBRARY_ONLY`).
- `ENABLED_LIBRARY_ONLY_SIBLINGS: &[(&str, &str)]` — introspection
  slice for the library-only siblings the active feature set pulled in
  (absent from `ENABLED_SIBLINGS`; `category_of` returns `None`).
- build.rs `ENTRY_PATH_OVERRIDES`: siblings whose macro-generated
  `__oxideav_entry` lives in a submodule without a crate-root re-export
  (`oxideav-mov` keeps it in `registry`) are dispatched through the
  full path instead of `oxideav_<short>::__oxideav_entry`.
- `tests/sibling_wiring.rs`: per-feature smoke tests (each new
  sibling's container name / extension / content probe / codec id /
  FourCC tag resolves through the aggregate `RuntimeContext` exactly
  as when registered alone) plus a registry-collision audit — codec-tag
  claimants, duplicate payload magics, and container-probe winner
  determinism across fresh registries. README gains a "Resolution
  order" section documenting the alphabetical `register_all` order and
  the per-surface tie rules. The audit found one real tie: `oxideav-mp4`
  scores a `qt  `-branded `ftyp` as high as `oxideav-mov`, and the core
  registry breaks probe ties in `HashMap` order, so a QuickTime file
  may probe as either container until mp4 yields `qt  ` brands (mov
  already yields non-QT brands to mp4). Pinned in `KNOWN_PROBE_TIES`.
- README lists the siblings still pending a first crates.io release
  (`oxideav-dts` — only version yanked; `oxideav-indeo`,
  `oxideav-lagarith` — unpublished).

### Changed

- `register_all_populates_at_least_one_sub_registry` now keys off
  `ENABLED_SIBLINGS`: a feature set that dispatches nothing
  (`--features 3d`, `--features riff`) expects an empty context instead
  of failing.

### Added

- `musepack` and `wma` features: wire `oxideav-musepack` (SV7/SV8 decode +
  encode, `MP+` / `MPCK` payload-magic claims) and `oxideav-wma` through
  `register_all`; both included in the `audio` / `pure-rust` / `all`
  bundles. Their crates.io lineage was rebaselined to 0.0.3 on 2026-08-30
  (the earlier versions are the yanked pre-rebuild lineage).
- `ape` feature: registers `oxideav-ape` (Monkey's Audio decoder +
  `'MAC '` payload-magic claim) through `register_all`; included in
  the `audio` / `pure-rust` / `all` bundles. Closes the round-449
  cross-crate finding that APE streams could not resolve through the
  aggregator.

### Added

- `oxideav-embroidery` wired in behind the new `assets` preset (and
  `all`/`pure-rust`): machine-embroidery stitch formats register
  through `register_all` under the new `asset-codec` category.

- Categorisation surface for `ENABLED_SIBLINGS`:
  - `ENABLED_SIBLINGS_BY_CATEGORY: &[(&str, &[&str])]` — every entry
    in `ENABLED_SIBLINGS` grouped under a stable category label
    (`audio-codec` / `video-codec` / `image-codec` / `audio-filter` /
    `image-filter` / `container` / `subtitle` / `source` / `hwaccel` /
    `delegation` / `render`). Category order is fixed across builds;
    empty categories are omitted, so a slim feature set yields a
    compact slice. Within a section, short names inherit the
    alphabetical sort already imposed on `ENABLED_SIBLINGS`.
  - `const fn category_of(short: &str) -> Option<&'static str>` —
    feature-state-independent lookup from short name to category
    label. Returns `None` for the 3D-format crates in `build.rs`'s
    `SKIP` list (`mesh3d`, `stl`, `obj`, `gltf`, `usdz`, `fbx` — they
    route through `populate_mesh3d_registry` instead) and any unknown
    string. `const fn` so callers can fold it into `const` lookups
    and `static` initialisers.
  - Source-of-truth `CATEGORY_TABLE` in `build.rs` plus a
    `category_of_known_short` helper that panics at build time if any
    enabled sibling lacks a category row — adding a new dep to
    `Cargo.toml` without updating the table fails loud instead of
    silently disappearing from the slice.
- Six new assertions in `tests/register_all_smoke.rs` covering the
  categorisation surface: section order matches the documented stable
  order, each section is sorted internally, the flat union across
  sections equals `ENABLED_SIBLINGS`, sections are pairwise disjoint,
  `category_of(short)` round-trips with the slice, `category_of`
  returns `None` for the SKIP-list crates and arbitrary unknowns, and
  `category_of` is usable in `const` context.
- `populate_render_registry(&mut oxideav_render::RenderRegistry)` —
  parallel to `populate_mesh3d_registry`. Gated on the `render`
  feature (already enabled via the `3d` preset bundle). Today
  populates `"scanline"`; future render backends (raycaster,
  path-tracer) will be registered here.
- Seven new sibling crates wired into `register_all`:
  - **Video**: `oxideav-cinepak` (Cinepak / CVID), `oxideav-huffyuv`
    (HuffYUV + FFVHuff), `oxideav-magicyuv` (MagicYUV),
    `oxideav-utvideo` (Ut Video) — all folded into the `video` preset
    bundle alongside the existing lossless / legacy video codecs.
  - **Audio**: `oxideav-shorten` (Shorten / .shn) — folded into the
    `audio` preset bundle.
  - **Source driver**: `oxideav-dvd` (`dvd://` URI handler — ISO 9660 +
    UDF 1.02 mount + VIDEO_TS walk) — folded into the `source-drivers`
    preset bundle alongside `bluray`.
  - **Delegation bridge**: `oxideav-vfw` (Windows-codec sandbox via
    `ud-emulator` 32-bit x86 + PE32 loader + Video for Windows host).
    Exposed as a standalone `vfw` feature; intentionally NOT part of
    any preset bundle so the discovery-path filesystem scan +
    `*.dll` / `*.ax` probing stays an explicit opt-in.
- Per-crate features for each: `cinepak`, `huffyuv`, `magicyuv`,
  `utvideo`, `shorten`, `dvd`, `vfw`. Each follows the existing
  `name = ["dep:oxideav-name"]` shape that `build.rs` consumes when
  emitting the call list.
- Build-script introspection constants: `ENABLED_SIBLINGS: &[(&str,
  &str)]` (alphabetised `(crate_name, short_name)` pairs for every
  sibling whose `__oxideav_entry` is dispatched by `register_all` on
  the current target) and `ENABLED_SIBLINGS_ALL` (cross-target
  superset that retains target-gated entries whose `#[cfg(...)]`
  doesn't match the current build). Plus a feature-gated
  `ENABLED_MESH3D_FORMATS: &[&str]` (under `cfg(feature = "mesh3d")`)
  with the 3D-format short names dispatched by
  `populate_mesh3d_registry`. Useful for diagnostics, CLI listings,
  and integration tests that need to know which sibling crates a
  given meta build wired in without inspecting `RuntimeContext`.
- `gate_matches_target` helper in `build.rs` that evaluates the
  three recognised `SECTIONS` gate shapes (`target_os = "macos"`,
  `target_os = "linux"`, `any(target_os = "linux", target_os =
  "windows")`) against `CARGO_CFG_TARGET_OS` so `ENABLED_SIBLINGS`
  reflects exactly the calls `register_all` makes on the current
  target — no manual cfg duplication on the consumer side.
- Six new assertions in `tests/register_all_smoke.rs` covering: no
  duplicate entries in `ENABLED_SIBLINGS`, alphabetical sort order,
  `short == crate_name.strip_prefix("oxideav-")`, `ENABLED_SIBLINGS`
  ⊆ `ENABLED_SIBLINGS_ALL`, `register_all` populating
  sub-registries implies `ENABLED_SIBLINGS` is non-empty (cross-check
  the generated module is internally consistent), and
  `ENABLED_MESH3D_FORMATS` ⊆ the hard-coded 3D-format table.

### Changed

- README rewritten to match the current crate identity (`oxideav-meta`,
  not `oxideav-format-all`) and the current API (`register_all(ctx)` +
  `populate_mesh3d_registry(reg)`, not the linkme-era
  `RuntimeContext::with_all_features()` / `with_all_features_filtered()`
  that no longer exist on `oxideav-core`). Documents the build-script
  flow end-to-end and the preset-bundle table.
- README adds an "Introspection" section that documents the new
  `ENABLED_SIBLINGS` / `ENABLED_SIBLINGS_ALL` / `ENABLED_MESH3D_FORMATS`
  constants with usage examples, and the build-script flow numbered
  list grows a step covering the static-slice emission.

### Added (earlier in [Unreleased])

- `tests/register_all_smoke.rs` — integration smoke test that
  (a) `register_all(&mut ctx)` is callable and doesn't panic on a fresh
  `RuntimeContext`, (b) under the default `all` feature set at least
  one of codecs / containers / sources is populated (guards against
  the build-script silently emitting an empty `register_all` body),
  and (c) under `mesh3d` the parallel `populate_mesh3d_registry` is
  also callable.

## [0.0.1](https://github.com/OxideAV/oxideav-meta/releases/tag/v0.0.1) - 2026-05-10

### Added

- add vfw bridge to hwaccel preset
- add `pure-rust` preset (= all minus hwaccel)

### Other

- Wire 5 new 3D-asset siblings + populate_mesh3d_registry helper
- Revert "features: add vfw bridge to hwaccel preset"
- emit __oxideav_entry calls (oxideav-core register! macro shape)
- wire four new Linux/Windows HW codec sibling crates into register_all
- rename to oxideav-meta: drop linkme, switch to explicit register_all(ctx) + Cargo features
- explain why ensure_linked() cannot be automated
- build.rs auto-generates FORCE_LINK from Cargo.toml — single source of truth
- FORCE_LINK + ensure_linked() — defeat linker DCE on production binaries ([#520](https://github.com/OxideAV/oxideav-meta/pull/520))
- Initial commit: virtual aggregator with deps on every sibling

### Added

- 3D scenes & assets sibling crates wired into the aggregator:
  `oxideav-mesh3d` (typed Scene3D / Mesh / Material PBR / Skin /
  Animation / Camera / Light / AudioEmitter model + `Mesh3DRegistry`)
  and the four format codecs `oxideav-stl`, `oxideav-obj`,
  `oxideav-gltf`, `oxideav-usdz`. Per-crate cargo features added:
  `mesh3d`, `stl`, `obj`, `gltf`, `usdz`. New preset bundle `3d`
  pulls all five; `3d` is now part of `all` and `pure-rust`. The
  format crates use a separate dispatch contract from the
  codec/container/filter/source `register_all` path — `build.rs`
  emits a parallel `populate_mesh3d_registry(&mut Mesh3DRegistry)`
  helper (gated `#[cfg(feature = "mesh3d")]`) that calls each enabled
  3D-format crate's `register(&mut Mesh3DRegistry)`.
- Linux + cross-platform HW codec sibling crates wired into the
  aggregator: `oxideav-vaapi`, `oxideav-vdpau`, `oxideav-nvidia` (all
  `target_os = "linux"`-only) and `oxideav-vulkan-video` (`target_os
  = "linux"` or `"windows"`). Per-crate cargo features added:
  `vaapi`, `vdpau`, `nvidia`, `vulkan-video`. The `hwaccel` preset
  bundle now includes all six HW backends (the two macOS-only ones
  plus these four).
- `build.rs` generalized to recognize three target-cfg dependency
  sections — `target_os = "macos"`, `target_os = "linux"`, and
  `any(target_os = "linux", target_os = "windows")` — via a
  `SECTIONS` lookup table. Each generated `register(ctx)` call gets
  a verbatim `#[cfg(...)]` attribute when its sibling lives under a
  target gate, so the cross-target build still produces working
  code.
- Initial scaffolding: virtual aggregator crate with deps on every oxideav
  sibling codec / container / filter / source crate. No source code; just
  Cargo dependencies. Linking this crate populates
  `oxideav_core::REGISTRARS` (linkme distributed slice) with every
  sibling's registrar entry.
- README documents the priority-0 hardware accel placement and the
  runtime opt-out via `RuntimeContext::with_all_features_filtered`.
