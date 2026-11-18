# Demo songs: attribution and licences

The seven converted songs in this folder are **adapted versions** of works that ship with open-source synthesizers. They
are not the original recordings: each was converted to the unified synth by `synth-convert` (see `tools/demo-songs`)
and sounds close to, not identical with, its original. The same facts are in each file's `meta` block (author,
description, copyright, license, url, adapted_from). The songs follow the licence of the code they came from.

| File | Original | Author as stated upstream | Copyright | Licence |
|---|---|---|---|---|
| `global-groove.song.json` | `Global Groove.xrns` | not named (WaveSabre Team's test suite) | Copyright 2012-2021 WaveSabre Team | MIT |
| `elysian.song.json` | `Elysian.als` | logicoma (composer not named) | Copyright 2012-2021 WaveSabre Team | MIT |
| `engage.song.json` | `Engage.als` | logicoma (composer not named) | Copyright 2012-2021 WaveSabre Team | MIT |
| `eladamri.song.json` | `eladamri-Try_Stopping_abl11_triplet_issue.als` | eladamri (from the file name) | Copyright 2012-2021 WaveSabre Team | MIT |
| `no-remorse.song.json` | `no_remorse.tfm` | not named (Tunefish authors) | Brain Control | GPL-3.0-or-later |
| `tf4testsong.song.json` | `tf4testsong.tfm` | not named (Tunefish authors) | Brain Control | GPL-3.0-or-later |
| `turtles.song.json` | `zoom.tf4m` (Turtles all the way down, Revision 2013) | not named (Brain Control; the intro credits Hunta, Pap, Payne, Skyrunner, Strepto) | Brain Control | CC0-1.0 |

WaveSabre files come from <https://github.com/logicomacorp/WaveSabre> (commit 9245fb8, `Tests/WaveSabreConvertTests/Tests`),
Tunefish files from <https://github.com/paynebc/tunefish> (commit 7e48ce8, `media/tf4modules`), the Turtles song from
<https://github.com/enigmastudio/Enigma-Studio-4> (commit 5b82e1e, `demos/zoom`), released under CC0 1.0 (no rights
reserved; credit given anyway). It was made with the 2013 Tunefish 4 and is played by the final engine's equivalent, so
it sounds close to, not identical with, the intro. Composers the
repositories do not name are not guessed. `elysian` and `engage` are test projects named after logicoma's intros; the WaveSabre README lists those intros as made
with WaveSabre.

## Released songs (`released/`, pending the authors' permission)

`released/` holds 26 WaveSabre songs taken from released 64K intros and executable music (2018-2026; Robo Outer Space Epos uses QM's fork device Screwdriver, played as the distortion's curve mode), extracted with
`tools/ws-extract` and written by `tools/ws-extract/make-demos.py`. **No licence is stated for any of them: the music
belongs to its authors.** They are committed and published as adapted reference copies while each production's
authors are sent the link and asked for permission; a song is removed at any author's request.
Each file's `meta` names the production, its authors and music credit (Demozoo), its release and party placing, a pouet
or Demozoo link, and says that it is an adapted version (converted to the unified synth, within 0.5 dB loudness and
~1 dB per octave band of the original engine). Track names are derived from instrument and notes, not the authors'.
The full list and the productions that could not be extracted are in `research/wavesabre-intros.md`.
Exceptions: Teo gave permission (2026-11-09) for his music, so `hydra`, `lint-c`, `ouefvoke` and `invot-teih-martx` are published with
his permission; Filippp (`electromagination`) and MaV (`4o4-instance`, `hold-da-bass-up`) gave permission on 2026-11-10
(see below).

It also holds three songs of The Black Lotus's 1997 64K intros, music by Probe: "Smokeout" (Jizz, 1st at Wired 1997)
and "over2" and "bluish" (Stash, 1st at The Party 1997), titles from Demozoo, `tbl-*.song.json`. They are converted
from the intros' XMs with their synthesized samples played by the unified synth's cauldron oscillator
(`research/tbl-mini-cauldron/tools/make_demos.py`); same rules: no licence, published pending permission, adapted version.

It also holds two songs of Brain Control's 64K intros, music by Skyrunner, made with Tunefish 4: "Aten Hotep"
(5th at Revision 2019) and "Naumachia Insianis" (2nd at Revision 2024), `aten-hotep.song.json` and
`naumachia-insianis.song.json`. They were read from the running intros' memory with `tools/tf-extract` and converted by
`synth-convert tfm` (within 0.1 dB loudness and 1.5 dB per octave band of the upstream Tunefish 4 player). **No licence
is stated: the music belongs to Brain Control.** Tunefish 4's GPL-3.0 covers the synth, not songs made with it. Same
rules: published pending Brain Control's permission, removed at their request, adapted version.

It also holds two songs of Brain Control's 64K intros made with Tunefish 3 (Enigma Studio 3): "Transplant", music by
mad (2nd at The Ultimate Meeting 2011), and "Train Control", music by payne (4th at Revision 2012),
`transplant.song.json` and `train-control.song.json`. They were read from the released executables with
`tools/tf3-extract` (kkrunchy stub emulated, synth block found in the unpacked image) and converted by
`synth-convert e3prj` in player mode (within 0.07 dB loudness and 1.02 dB per octave band of the original Tunefish 3
player built from Enigma Studio 3's source release, and within 1.40 dB per band of captures of the released intros).
Transplant's track names are the authors' instrument names from the project in that source release. **No licence is
stated: the music belongs to Brain Control** (the source release states no licence either). Same rules: published
pending Brain Control's permission, removed at their request, adapted version.

A third such song is "Pandora", music by skyrunner (1st at Revision 2011), `pandora.song.json`. It was made with an
earlier Tunefish 3, read from the released executable with `tools/tf3-extract` (that engine's older layout), and
converted by `synth-convert e3prj --engine 2011` with that engine's laws. No source of that engine exists, so its only
reference is a capture of the released intro (within 3.89 dB per octave band). Its per-layer oscillator clipping and
oscillator offset are not reproduced, so the layered instruments sound quieter than in the intro. **No licence is
stated: the music belongs to Brain Control.** Same rules: published pending Brain Control's permission, removed at
their request, adapted version.

It also holds the two songs of TBC's 4k intros, music by Puryx, played by Mentor's 4k synthesizer: "Atrium" (TBC &
Loonies, 1st in the PC 4k intro competition at Breakpoint 2008) and "Elevated" (Rgba & TBC, 1st at Breakpoint 2009),
`atrium.song.json` and `elevated.song.json`, written by `tools/elevated-parity/make-demos.py`. They were converted from
the intros' song files (`music.asm`) by `synth-convert elevated` (within 0.06 dB loudness and 0.8 dB per octave band of
the original synth code, at its pitch, which `tools/elevated-parity` assembles and runs; both pass the timing check against captures
of the released intros). Track names are derived from each track's instrument and notes. **Atrium: no licence is
stated, the music belongs to its authors.** Elevated's public source release (scene.org
`rgba_tbc_elevated_source.zip`) states the Creative Commons Attribution-NonCommercial-ShareAlike 3.0 Unported licence
in its `music.asm` and `synth.asm`, so `elevated.song.json` carries `CC-BY-NC-SA-3.0`; it is shared under that licence,
non-commercially. Both are published while Puryx and Mentor are asked for permission through Teo, and are removed at
their request; adapted versions.

It also holds the song of TBC's "Receptor" (2nd in the PC 4k intro competition at NVScene 2008; pouet 51449, Demozoo
31385), music by Puryx, code by Mentor, `receptor.song.json`, also written by `tools/elevated-parity/make-demos.py`. No
source was released: the song file was carved from the intro's unpacked executable (`tools/elevated-parity`:
`crinkler-unpack.py`, `carve.py`) and converted by `synth-convert elevated`, its glides as pitch-bend automation. It is
within 0.03 dB loudness and 0.23 dB per octave band of the intro's own synth code, which `dump-ref.c` runs, at its pitch,
and it passes the timing check against a capture of the released intro. **No licence is stated, the music belongs to its authors.**
Permission has not been asked yet: it is published as an adapted reference copy until Puryx and Mentor are asked, and
is removed at their request.

It also holds three more songs by Puryx on Mentor's synth, carved and converted the same way (change
add-tbc-4k-songs; `tools/elevated-parity/make-demos.py`): "Sincere" (TBC, 2nd in the combined intro competition at
Solskogen 2008; pouet 51003, Demozoo 1638), `sincere.song.json`; "Haumea" (Loonies & TBC & Excess, 1st in the combined
4k intro competition at Function 2008; pouet 51775, Demozoo 51325), `haumea.song.json`; and "Nucleophile" (Portal
Process & TBC, 1st in the PC 4k intro competition at Assembly 2008; pouet 51114, Demozoo 31623),
`nucleophile.song.json`. Each is within 0.08 dB loudness and 0.35 dB per octave band of its intro's own synth code, at
its pitch; Sincere and Nucleophile pass the timing check against captures of the released intros, and Haumea's capture
matches in every octave band (its timing check is inconclusive for an ambient song, as for the original code's own
render). **No licence is stated, the music belongs to its authors.** Permission has not been asked yet: they are
published as adapted reference copies until Puryx and Mentor are asked, and are removed at their request.

The songs of Mentor's synth published before change add-tbc-4k-songs (Atrium, Elevated, Receptor) played a semitone
sharp; they were corrected and republished.

It also holds "Alien Sex Clone", the soundtrack of Fudge's 64K intro that won the PC 64K intro competition at The Party
1998, music by Simon (Demozoo 21494; Demozoo music 202313 credits Echo and Simn for the final version of the song),
`fudge-alien-sex-clone.song.json`, written by `tools/xm-gen/make-demos.py`. The intro generated 22 of its 25 XM samples
with two generators of its own; they play here as the unified synth's Shaper tone and Sweep drum oscillators with the
original's arguments (read from the running intro by `tools/xm-gen`), every generated sample within one 16-bit step of
the original's. `synth-convert xm` converted the XM with that generator map (within 0.2 dB loudness and 0.7 dB per octave
band of the OpenMPT render of the original XM, `tools/unisynth-parity/plain-xm.ts`). Track names are derived from the XM
instrument and speed class. **No licence is stated: the music belongs to its authors.** Same rules: published pending
the authors' permission, removed at their request, adapted version.

It also holds the soundtracks of Quad's two 64K intros: "Theta", music by G-Day (pouet 4665),
`quad-theta.song.json`, and "Pure", music by Darkxceed (Demozoo 21496; its PURE.NFO names poespack as his softsynth),
`quad-pure.song.json`, both written by `tools/xm-gen/make-demos.py`. Theta generated 23 of its 27 XM samples and Pure 31
of its 34; they play here as the unified synth's record oscillators (Phrase voice, Additive pad, Sine chirp, Partial
stack, Sine mix, Noise burst), each from the generator's own record read from the running intro by `tools/xm-gen`,
at the note's speed as the original's sample (steps, sweeps and ping-pong loops follow the note), the output not
rounded to 8 bits. Theta's samples are the executable's before their 8-bit store, and Pure's generators before their
combs, which play as live delay lines without the original's tail fold (their ping-pong loops play forward);
instrument 1's stored waveform is approximated by eight harmonics. Against the OpenMPT renders of the XMs with the
executables' samples the songs are within 0.2 dB loudness and 0.9 dB per octave band
(`tools/unisynth-parity/plain-xm.ts`). **No licence is stated: the music belongs to its authors.** Same rules: published
pending the authors' permission, removed at their request, adapted versions.

The DAW's library (published with the DAW as `site/daw/data/library.json`) also lists the 53 distinct presets of
Enigma Studio 3's Tunefish 3 bank (`binary/tf3programs`), converted to unified-synth devices. No licence is stated
for them either: they belong to Brain Control and are published on the same terms, pending permission.

`released/v2/` holds 442 Farbrausch V2 songs, every `.v2m` of the local corpus that parses, once per checksum, written
by `tools/v2-extract/make-demos.py`:
- 13 carved by v2redux from farbrausch / .theprodukkt release executables
- 14 from farbrausch's fr_public repository, including the two version-6 acceptance songs
- 320 from the V2M collection of jgilje/v2m-player, which points to modland
- 10 by Teo from modland's own V2 directory (`pub/modules/V2/Teo/`, `teo-*.song.json`), published with his permission
- 1 carved by v2redux from Teo's release executable Ivory (Revision 2015, after `upx -d`), `teo-ivory.song.json`, published with his permission
- 2 by Agoston (Teo and Vincenzo's joint alias) among modland's V2 songs below, `agoston-*.song.json`, published with their permission
- 1 by Last Minute Tours (Teo's alias), 2 by Izard and 5 by 505 among modland's V2 songs below, published with their permission
- 84 more from modland's own V2 directory that the v2m-player collection lacks (by checksum; 6 other versions of
  songs already here and a second copy of one file are left out); a `coop-Other` folder credits both authors

Credits come only from where each file was found: the demo for carved songs, the repository path, or modland's
`Author--title` file name. Composers the source does not name are not guessed (7 songs say "not named"). 18 songs are
parity-checked against the v2redux reference; the others say they were not. Songs whose V2 file runs far past the
music end 4 s after the last note, as their description says. Same rules: no licence, published pending permission,
adapted version. `modland/KB--fr-013_flybye-loader.v2m` does not parse and is not included.

### Published with permission

Teo gave permission on 2026-11-09 to publish his music here as adapted versions and pointed to his V2 songs on modland
(<https://ftpmirror.infania.net/sites/modland/pub/modules/V2/Teo/>). This covers the WaveSabre songs `hydra`
(Hydra, 2020), `lint-c` (Lint:C by Digital Dynamite, 2019), `ouefvoke` (Ouefvoke by Rebels, 2023) and
`invot-teih-martx` (invot teih martx by Rebels, 2022), and the eleven V2
songs `v2/teo-*.song.json` (damptraktor, downdraft, f14a, himiko, k0rnmeister, spark, speedway, sunbeam,
tranceformator (bozon), unlzx from modland; Ivory, Revision 2015 executable music, carved from its release). The music belongs to Teo; each file's `meta` says so, and a song is removed at his
request.

Agoston is the joint alias of Teo and Vincenzo. They gave permission on 2026-11-09 for Agoston's music: the two V2
songs `v2/agoston-female.song.json` (female) and `v2/agoston-ag04-les-ters.song.json` (ag04 - les'ters, from modland's
`pub/modules/V2/Agoston/`). The music belongs to them; a song is removed at their request. Vincenzo's own Nightform
(`nightform`, Digital Dynamite and Lethargy, 2026) is not covered and stays pending.

Last Minute Tours is Teo's alias (he said so on 2026-11-10), so his 2026-11-09 permission covers
`v2/last-minute-tours-good-bye-breakpoint.song.json` (good bye breakpoint, from modland's
`pub/modules/V2/Last Minute Tours/`). On 2026-11-10 Teo also passed on these permissions: Izard (Inque) for the V2
songs `v2/izard-antiphore.song.json` and `v2/izard-dahlia.song.json`, Filippp for `electromagination` (Electromagination,
2024) and MaV for `4o4-instance` (4o4 Instance, 2026) and `hold-da-bass-up` (Hold Da Bass Up, 2026). Virgill gave
permission in advance; none of his songs is here yet. The music belongs to its authors; a song is removed at its
author's request.

505 (Nils Feske) gave permission on 2026-11-16 for his five V2 songs, `v2/505-banjo-man.song.json`,
`v2/505-geekcamp.song.json`, `v2/505-metro.song.json`, `v2/505-no-exit.song.json` and `v2/505-that-way.song.json`
(banjo man, geekcamp, metro, no exit, that way), **as long as this project stays non-commercial**. The music belongs to
him; a song is removed at his request.

## MIT (WaveSabre)

Copyright 2012-2021 WaveSabre Team

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit
persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## GPL-3.0-or-later (Tunefish)

`no-remorse.song.json` and `tf4testsong.song.json` are derived from Tunefish modules, which are distributed with the
Tunefish source under the GNU General Public License, version 3 or (at your option) any later version
(<https://www.gnu.org/licenses/gpl-3.0.html>; the full text is the `COPYING` file of the Tunefish repository). These
two files are separate data files: they are not linked into the 64k player or the MIT crates.
