# research

Surveys, specs and standalone probes (each probe crate is its own `[workspace]`, never in the root workspace). Git-ignored `out/`/`target*/` dirs hold local artifacts. Long rows have pull-only sidecars `<name>.AGENTS.md` next to the file or directory.

| File | Purpose |
|---|---|
| `daw-research.md` | DAW/tracker survey for a `unisynth` DAW: DAW parts, Ableton vs trackers, demoscene authoring, AudioWorklet + wasm, gaps (blob = player format, `Player::seek` re-renders from 0), options A plugin / B web DAW (recommended) / C native; §8 (2026) WebCLAP + DAWproject alternatives. → see `daw-research.md.AGENTS.md`. |
| `elevated-synth.md` | Mentor's 4k synth (Elevated, Atrium), behavioural reading in our own words (add-elevated-import): provenance, song file (`NUM_ROWS` from `music.h`), machine tree + per-build opcode tables, notes (overwrite = mono cut), voice (pairs, drop, linear env, noise), effect laws, the songs' setting ranges, output, reference renders + capture check, parity table (§10), size (§11). |
| `glorp-devices.md` | Glorp win64 dump: 14 device dispatches, ABI caveat, isolated Wine reference render. All 14 ids implemented in `crates/glorp` (ID 30 last; cascade topologies 1/2 refused), tap-checked; per-id parity + perf/size (external probes) are measured results. → see `glorp-devices.md.AGENTS.md`. |
| `music-permissions.md` | Permission requests for `project/music/released/` songs: request template (EN mail), credited composers grouped by nick (88 entries, 329 songs; permitted authors excluded: Teo, Agoston, Last Minute Tours, Izard, Filippp, MaV), songs without a known composer (121: keygen/cracktro groups, modland V2mPlayer folder, group-only credits), status table. Generated from each song's `meta.author` (2026-11-09). |
| `permission-mails.md` | Ready-to-send permission mails (9) for composers with a publicly published address: To/Cc/Subject, source of the address, body = `music-permissions.md` template with per-song links `https://unisynth.exceed.hu/songs/#<slug>`. Older addresses flagged. Not sent. |
| `size-compare/.gitignore` | Ignores `out/`. |
| `size-compare/compare.sh` | Legacy vs unified packed size, seven reference songs × six configs (`z s 3 bz bs b3`); drives `ws-size-probe`, `tf-size-probe`, `us-size-probe`; writes `tools/unisynth-parity/size-compare.md`. → see `size-compare.AGENTS.md`. |
| `size-compare/README.md` | Usage + env (`WS_SONG_DIR`, `TF_SONGS`, `ES4_SONGS`); resumable `out/results.csv`. |
| `size-threads/.gitignore` | Ignores `out/`. |
| `size-threads/baseline.txt` | SHA-256 baseline of i686 size probes built without `threads` (commit `dc6bb80`); refresh with any synth change. |
| `size-threads/bench-wasm.ts` | DAW bounce time in Chrome, 1/2/4/8 workers (`Engine.bounce`), SHA-256 equality check; needs `packages/daw` build. |
| `size-threads/bench.sh` | `song render` wall time per song × `--threads` none/1/2/4/8/16 + WAV byte compare; prints markdown table. |
| `size-threads/hashes.sh` | SHA-256 (`/Brepro`) of size probes built without `threads`: ws all/slaughter, us all-modules, one per `project/music` song; diff vs `baseline.txt`. |
| `size-threads/README.md` | add-synth-threads / add-wasm-threads gates + results: size gate, parallel render table, live load, DAW bounce table. |
| `softsynth-research.md` | OSS demoscene synth survey, WaveSabre vs 64klang, GM.DLS sources/licence, integration checks, TF4 + WaveSabre shared-core analysis; measured parity/speed/size of `wavesabre`, `tfsynth`, `unisynth`. → see `softsynth-research.md.AGENTS.md`. |
| `synth-preset-inventory.md` | Local instrument/preset inventory for the DAW library: GM.DLS 235 ins (128 GM, 98 variations, 9 kits)/495 waves, Tunefish 92 programs + 2 `.tfm` (GPL-3, reference only), WaveSabre 52 ref songs / 915 instances (MIT), repo test patches 7+15, 64klang none. Generator `openspec/changes/archive/2026-10-30-add-synth-daw/mockup/gen-catalog.py`. |
| `tbl-mini-cauldron/` | TBL Jizz/Stash (1997) music system reverse-engineered: XM template + precalc synth "mini-cauldron"; spec, bit-exact Python refs (Jizz 32/32, Stash 66/66), emulation tools. Own files: `AGENTS.md`, `ref/AGENTS.md`, `tools/AGENTS.md`. → see `tbl-mini-cauldron/AGENTS.md`. |
| `tf-size-probe/.cargo/config.toml` | Cross-link i686/x86_64 Windows with `rust-lld`; `build-std = core, compiler_builtins` (`compiler-builtins-mem`, `optimize_for_size`). |
| `tf-size-probe/{.gitignore,Cargo.lock,Cargo.toml,rust-toolchain.toml}` | Standalone `[workspace]` crate `tf-size-probe` (nightly, `i686-pc-windows-msvc`); feature `all` = every `tfsynth` effect kind. |
| `tf-size-probe/build.rs` | Writes 13-instrument `.tfm` (6 instrument patches + one per effect kind) from `crates/tfsynth/tests/patches.rs`; `TF_SONG=<file>` embeds a real `.tfm`. |
| `tf-size-probe/measure.sh` | Raw / xz -9e / squishy 0.1.3 for `--features all` vs none: 41,472 / 18,944 B (raw / squishy) vs 30,208 / 14,848 B. Not run on i686 yet. |
| `tf-size-probe/README.md` | Probe description + usage. |
| `tf-size-probe/src/main.rs` | `#![no_std]` probe: `TfmPlayer` renders the embedded song, exits with checksum; 16 MB `.bss` pool. |
| `tunefish3-functional-spec.md` | Behavioural spec of Tunefish 3 (Enigma Studio 3, no licence: behaviour only) for add-tf3-import: point oscillator (spline, unison, sub), PAD table (2^16, octave low, no velocity), always-on 12.83 kHz decimation ladders, block 384, x87 rounding, symmetric squared matrix amount, player-build exclusions, `.e3prj` + binary song format, half-row-early timing, quirks; "differs from TF4" per section; §9 survey (generated by `tools/tf3-parity/survey.ts --write`). |
| `tunefish4-functional-spec.md` | Clean-room behavioural spec of Tunefish 4 (GPL-3) for an MIT reimplementation: spectral IFFT wavetable gen, noise, filters, block-rate ADSR/LFO, mod matrix, voice stealing, 7 FX, 112-param table, `.tfm` layout + scheduling, 22 quirks. No source code. Verified against source 2026-10-25. |
| `unify-v3-layout/` | unify-v2-algorithms 6.4 freeze artifact: v3 index map (294), old layout (260), `layout.py` (map/pairs/blob/rust + reference `migrate`), `crosscheck.py`, `probe.sh`, `pairs.tsv`. → see `unify-v3-layout.AGENTS.md`. |
| `us-bake-check/build.rs` | Embeds `US_SONG` blob; with `baked` writes `synth_convert::rust::generate` output. |
| `us-bake-check/{Cargo.lock,Cargo.toml}` | Standalone `[workspace]` host crate `us-bake-check`; feature `baked` = `unisynth/us-trusted`. |
| `us-bake-check/check.sh` | `check.sh [songs]`: builds from blob (`us-all`) and from `synth-convert rust` (features + `baked`), requires identical hash lines; default the seven reference songs; exit 1 on mismatch. |
| `us-bake-check/src/main.rs` | Renders song (≤ 20 s), prints FNV-1a hashes for sub-blocks 100/77: f32 from 0, i16 after seeks 132 337 and 1 000. |
| `us-size-probe/` | i686 `no_std` size probe for `synth-core` + `unisynth`: `build.rs`, `src/main.rs`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.gitignore`, `README.md`; features `unisynth/us-*`, `baked`. Scripts: `measure.sh` (→ `tools/unisynth-parity/size.md`), `songs-size.sh`, `attr.sh`+`attr.py`, `marginal.sh`, `ablate.sh`. → see `us-size-probe.AGENTS.md`. |
| `v2-intros.md` | The 15 V2 acceptance songs (13 v2redux-carved demo songs + pzero/zeitmaschine): demo, format version, ref length, sha256 prefix, features; reproduce with `tools/v2-extract`; carve path verified on fr-08. Songs local only; conversions committed in `project/music/released/v2/`. |
| `v2-synth.md` | Farbrausch V2 survey: one synth, "v1/v2/v3" = `.v2m` format versions 0–6; sources; corpus survey (359 songs); gap matrix vs `unisynth`; `add-v2-import` plan + outcome (15/15 parity); quirk survey. → see `v2-synth.md.AGENTS.md`. |
| `wasm-threads-spike/{.gitignore,Cargo.lock,Cargo.toml}` | Standalone `[workspace]` cdylib `wasm-threads-spike`; ignores `target/`. |
| `wasm-threads-spike/README.md` | add-wasm-threads D2 spike: build flags (atomics, shared memory, exported `__stack_pointer`/`__wasm_init_tls`), thread-start recipe, result (Chrome headless 2026-10-28: 4 threads × 1 M increments = 4 M). |
| `wasm-threads-spike/run.ts` | `bun run.ts`: serves `web/` + wasm with COOP/COEP, runs it in headless Chrome (playwright from `packages/daw`). |
| `wasm-threads-spike/src/lib.rs` | Exports `alloc_block`, `work`, `wait_all`, `my_id`: atomic counter, `thread_local!` id, `Condvar` wait. |
| `wasm-threads-spike/web/index.html` | Page: shared `WebAssembly.Memory`, leader + 3 helper Workers, reports totals. |
| `wasm-threads-spike/web/worker.js` | Leader allocates 1 MiB stack + TLS per helper; helper sets `__stack_pointer`, `__wasm_init_tls` before any call. |
| `wavesabre-intros.md` | Survey of WaveSabre music in released intros / exe music (Demozoo tag): 26 extracted with `tools/ws-extract`, converted, parity-checked (loudness ≤ 0.47 dB, bands ≤ 1.1 dB; Biohazards 3.1 dB at 250 Hz, not imported); 25 imported as DAW demos (`make-demos.py`); not-extracted list with reasons. Music stays local. |
| `xm-softsynth-intros.md` | The 1998 softsynth intros (Fudge Alien Sex Clone, Quad Pure, Quad Theta), add-plain-xm-import: stored vs generated samples per intro (writer-per-byte method), provenance and UPX/LE packing, emulation method + pitfalls (no time slicing, truncating stores, raw flag arguments, carried state), behavioural reading of Fudge's tone/drum generators and Quad's poespack, match results (Pure 34/34, Fudge 23/25, Theta 23/27: later-build XM), credits research (Simon/Simn, Darkxceed, G-Day; ruled-out candidates). No code or tables of the programs. |
| `ws-size-probe/.cargo/config.toml` | Cross-link with `rust-lld`; `build-std = core, compiler_builtins`. |
| `ws-size-probe/{.gitignore,Cargo.lock,Cargo.toml,rust-toolchain.toml}` | Standalone `[workspace]` crate `ws-size-probe`; features `all`, `slaughter`. |
| `ws-size-probe/build.rs` | Writes song blob from `crates/wavesabre/tests/songs.rs` (`showcase` for `all`, `slaughter_automation`); `WS_SONG=<file>` embeds a real song. |
| `ws-size-probe/measure.sh` | Raw / xz -9e / squishy 0.1.3 (`all` 71,168 / 27,648 B raw / squishy; `slaughter` 28,672 / 14,336 B). Not run on i686 yet. |
| `ws-size-probe/README.md` | Probe description + usage. |
| `ws-size-probe/src/main.rs` | `#![no_std]` probe: `Player<WsDevice, WsRng>` renders in 4096-frame chunks, exits with checksum; `_fltused`, 64-bit div forwarders, MSVC `__chkstk`. |
