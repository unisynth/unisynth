//! `synth-convert`: legacy songs and Tunefish patches to unified songs; warnings go to stderr.
//!
//! ```text
//! synth-convert ws    <in.song> <out.song>             synth-mix song, legacy device kinds → unified kinds
//! synth-convert tfm   <in.tfm> <out.song> [tail-s]     .tfm song → unified song (tail: seconds after the last event, default 4)
//! synth-convert v2m   <in.v2m> <out.song> [tail-s]     Farbrausch V2 song (format versions 0–6) → unified song
//! synth-convert patch <patch.txt> <phrase.txt> <out.song>
//!                                                       one Tunefish patch (112 numbers) played by a phrase (`block note velocity` lines)
//! synth-convert xm-phrase <patches.json> <call> <record> <variant> <out.song>
//! synth-convert xm <in.xm> <patches.json | map.json> <out.song> [--names <tracks.json>] [--controls tick|row|note] [--thin <bytes>] [--keep-layers] [--split-pitches] [--dry] [--exact-chain]
//! synth-convert xm-triggers <in.xm>
//!                                                       one mini-cauldron phrase trigger (call jizz | bluish | song0; parity entry)
//! synth-convert elevated <music.asm> <out.song> [--table 7|8] [--build name] [--solo k] [tail-s]
//!                                                       a song of Mentor's 4k synth (Elevated, Atrium): music.asm + the music.h beside it
//! synth-convert migrate <in.song> <out.song>             a unified song of the old layout (chunk v1/v2, untagged effects)
//!                                                       → the v3 layout (change unify-v2-algorithms); a v3 song is unchanged
//! synth-convert features <song>                          the unisynth cargo features the unified song needs (comma separated)
//! synth-convert features <song> --explain|--json [--cost marginal.csv]
//!                                                       the same with what calls for each feature, and its marginal size
//! ```

use std::process::ExitCode;
use synth_convert::Converted;

const USAGE: &str = "usage: synth-convert ws <in.song> <out.song>\n       synth-convert tfm <in.tfm> <out.song> [tail-seconds]\n       synth-convert v2m <in.v2m> <out.song> [tail-seconds] [--channels hex] [--era auto|kkrieger2004]   (Farbrausch V2, format versions 0-6)\n       synth-convert tf4m <in.tf4m> <out.song> [tail-seconds]   (2013 Tunefish 4 of Enigma Studio 4)\n       synth-convert tf4m-tfm <in.tf4m> <out.tfm>   (the same song in the final .tfm layout)\n       synth-convert patch <patch.txt> <phrase.txt> <out.song>\n       synth-convert e3prj <in.e3prj> <out.song> [--song <id>] [--editor | --engine 2011] [tail-seconds]   (Tunefish 3: an Enigma Studio 3 project; player mode unless --editor; --engine 2011: the 2011 engine's player (Pandora), its own laws)\n       synth-convert tf3 <program.txt> <out.chunk> [--editor]   (one Tunefish 3 preset as a unified instrument chunk)\n       synth-convert xm <in.xm> <patches.json | map.json> <out.song> [--names <tracks.json>] [--controls tick|row|note] [--thin <bytes>] [--keep-layers] [--split-pitches] [--dry] [--exact-chain]   (a mini-cauldron XM with its patch data: TBL Jizz, Stash; or a plain XM with its generator map, format xm-gen/1: stored samples on a sampler, generated ones as notes of their engines; XM volume/pan/pitch per tick (default), row or note; --thin: lanes within that many bytes of 255, slides as ramps; stereo/echo layers dropped and pitch tracks packed unless --keep-layers / --split-pitches; the dropped layers' echo and room come back as a stereo delay and reverb unless --dry; one low-pass stage (none from 16 kHz) and only the clips the notes reach unless --exact-chain)\n       synth-convert xm-phrase <patches.json> <jizz|bluish|song0> <record> <variant> <out.song>   (one mini-cauldron phrase)\n       synth-convert xm-triggers <in.xm>   (the XM replay's triggers: start s, volume, offset)\n       synth-convert elevated <music.asm> <out.song> [--table 7|8] [--build name] [--solo k] [tail-seconds]   (Mentor's 4k synth: Elevated, Atrium, carved TBC 4ks; reads the music.h beside it; --table: the machine table, detected when absent; --build: a known build's table and note rules (atrium, elevated, receptor, sincere); --solo: only synth k, as the reference harness)
       synth-convert migrate <in.song> <out.song>   (a unified song of the old layout → v3)\n       synth-convert features <unified.song> [--explain | --json] [--cost <marginal.csv>]\n       synth-convert rust <unified.song> <out.rs> [bank.dls]   (compo build: validated song as Rust + module assert)";

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn text(path: &str) -> Result<String, String> {
    String::from_utf8(read(path)?).map_err(|_| format!("{path}: not text"))
}

/// Numbers separated by whitespace or commas; `#` starts a comment.
fn numbers(path: &str) -> Result<Vec<f32>, String> {
    let mut out = vec![];
    for line in text(path)?.lines() {
        for w in line.split('#').next().unwrap_or("").split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()) {
            out.push(w.parse::<f32>().map_err(|_| format!("{path}: `{w}` is not a number"))?);
        }
    }
    Ok(out)
}

fn phrase(path: &str) -> Result<Vec<(u32, u8, u8)>, String> {
    let n = numbers(path)?;
    if n.len() % 3 != 0 {
        return Err(format!("{path}: expected `block note velocity` triples, got {} numbers", n.len()));
    }
    n.chunks(3)
        .map(|t| {
            let ok = t[0] >= 0.0 && t[0].fract() == 0.0 && (0.0..=255.0).contains(&t[1]) && (0.0..=255.0).contains(&t[2]);
            ok.then(|| (t[0] as u32, t[1] as u8, t[2] as u8)).ok_or_else(|| format!("{path}: bad event {t:?}"))
        })
        .collect()
}

fn finish(out: Converted, output: &str) -> Result<(), String> {
    for w in &out.warnings {
        eprintln!("synth-convert: warning: {w}");
    }
    std::fs::write(output, out.blob).map_err(|e| format!("{output}: {e}"))
}

fn run(args: &[String]) -> Result<(), String> {
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["ws", input, output] => finish(synth_convert::convert(&read(input)?).map_err(|e| format!("{input}: {e}"))?, output),
        ["tfm", input, output] | ["tfm", input, output, _] => {
            let tail = match args.get(3) {
                Some(t) => t.parse::<f64>().ok().filter(|t| *t >= 0.0).ok_or_else(|| format!("tail `{t}` is not a number of seconds"))?,
                None => 4.0,
            };
            finish(synth_convert::tfm::convert_tfm(&read(input)?, tail).map_err(|e| format!("{input}: {e}"))?, output)
        }
        ["v2m", input, output, ..] => {
            let mut o = synth_convert::v2conv::Opts::default();
            let mut rest = args[3..].iter();
            while let Some(a) = rest.next() {
                match a.as_str() {
                    // channels to keep, hex mask (bit 0 = MIDI channel 1): a parity aid
                    "--channels" => {
                        let m = rest.next().ok_or("--channels needs a hex mask")?;
                        o.mask = u16::from_str_radix(m.trim_start_matches("0x"), 16).map_err(|_| format!("channel mask `{m}` is not hex"))?;
                    }
                    "--era" => {
                        let e = rest.next().ok_or("--era needs a profile")?;
                        o.profile = synth_convert::v2conv::Profile::parse(e).ok_or_else(|| format!("unknown engine profile `{e}` (auto, kkrieger2004)"))?;
                    }
                    t => o.tail = t.parse::<f64>().ok().filter(|t| *t >= 0.0).ok_or_else(|| format!("tail `{t}` is not a number of seconds"))?,
                }
            }
            finish(synth_convert::v2conv::convert(&read(input)?, o).map_err(|e| format!("{input}: {e}"))?, output)
        }
        ["e3prj", input, output, ..] => {
            let (mut song, mut mode, mut tail) = (None, synth_convert::tf3::Mode::Player, 4.0);
            let mut rest = args[3..].iter();
            while let Some(a) = rest.next() {
                match a.as_str() {
                    "--song" => {
                        let s = rest.next().ok_or("--song needs an id")?;
                        song = Some(s.parse::<u32>().map_err(|_| format!("song id `{s}` is not a number"))?);
                    }
                    "--editor" => mode = synth_convert::tf3::Mode::Editor,
                    "--engine" => match rest.next().map(String::as_str) {
                        Some("2011") => mode = synth_convert::tf3::Mode::Early,
                        Some("2012") => {}
                        e => return Err(format!("--engine takes 2011 or 2012, not {e:?}")),
                    },
                    t => tail = t.parse::<f64>().ok().filter(|t| *t >= 0.0).ok_or_else(|| format!("tail `{t}` is not a number of seconds"))?,
                }
            }
            let text = String::from_utf8_lossy(&read(input)?).into_owned();
            let project = synth_convert::e3prj::read(&text).map_err(|e| format!("{input}: {e}"))?;
            finish(synth_convert::tf3song::convert(&project, song, mode, tail).map_err(|e| format!("{input}: {e}"))?, output)
        }
        ["elevated", input, output, ..] => {
            let mut opt = synth_convert::elevated::Options { tail: 2.0, ..Default::default() };
            let mut rest = args[3..].iter();
            while let Some(a) = rest.next() {
                match a.as_str() {
                    "--table" => {
                        let t = rest.next().ok_or("--table needs 7 or 8")?;
                        opt.table = Some(t.parse::<u8>().map_err(|_| format!("--table `{t}` is not 7 or 8"))?);
                    }
                    "--build" => {
                        let b = rest.next().ok_or("--build needs a build name")?;
                        opt.build = Some(synth_convert::elevated::build(b).map_err(|e| e.to_string())?);
                    }
                    "--solo" => {
                        let k = rest.next().ok_or("--solo needs a synth number")?;
                        opt.solo = Some(k.parse::<usize>().map_err(|_| format!("--solo `{k}` is not a number"))?);
                    }
                    t => opt.tail = t.parse::<f64>().ok().filter(|t| *t >= 0.0).ok_or_else(|| format!("tail `{t}` is not a number of seconds"))?,
                }
            }
            let asm = String::from_utf8_lossy(&read(input)?).into_owned();
            let h = std::path::Path::new(input).with_file_name("music.h");
            let header = String::from_utf8_lossy(&read(&h.to_string_lossy())?).into_owned();
            finish(synth_convert::elevated::convert(&asm, &header, opt).map_err(|e| format!("{input}: {e}"))?, output)
        }
        ["tf3", input, output] | ["tf3", input, output, "--editor"] => {
            let mode = if args.len() > 3 { synth_convert::tf3::Mode::Editor } else { synth_convert::tf3::Mode::Player };
            let text = String::from_utf8_lossy(&read(input)?).into_owned();
            let params = synth_convert::e3prj::read_preset(&text).map_err(|e| format!("{input}: {e}"))?;
            let (chunk, warnings) = synth_convert::tf3song::preset_chunk(&params, mode);
            warnings.iter().for_each(|w| eprintln!("synth-convert: warning: {w}"));
            std::fs::write(output, chunk).map_err(|e| format!("{output}: {e}"))
        }
        ["tf4m-tfm", input, output] => {
            let (tfm, warnings) = synth_convert::tfm::tf4m_to_tfm(&read(input)?).map_err(|e| format!("{input}: {e}"))?;
            warnings.iter().for_each(|w| eprintln!("synth-convert: warning: {w}"));
            std::fs::write(output, tfm).map_err(|e| format!("{output}: {e}"))
        }
        ["tf4m", input, output] | ["tf4m", input, output, _] => {
            let tail = match args.get(3) {
                Some(t) => t.parse::<f64>().ok().filter(|t| *t >= 0.0).ok_or_else(|| format!("tail `{t}` is not a number of seconds"))?,
                None => 4.0,
            };
            finish(synth_convert::tfm::convert_tf4m(&read(input)?, tail).map_err(|e| format!("{input}: {e}"))?, output)
        }
        ["patch", patch, events, output] => {
            let p = numbers(patch)?;
            let ph = phrase(events)?;
            let last = ph.iter().map(|e| e.0).max().unwrap_or(0) as f64;
            let length = (last + 1.0) * 512.0 / 44_100.0 + 2.0;
            finish(synth_convert::tfm::convert_patch(&p, &ph, 120, length).map_err(|e| format!("{patch}: {e}"))?, output)
        }
        ["xm-phrase", patches, call, record, variant, output] => {
            let p = synth_convert::cauldron::load(&text(patches)?).map_err(|e| format!("{patches}: {e}"))?;
            let c = p.call(call).ok_or_else(|| format!("{patches}: no call `{call}` (jizz, bluish, song0)"))?;
            let num = |s: &str, what: &str| s.parse::<usize>().map_err(|_| format!("{what} `{s}` is not a number"));
            let (record, variant) = (num(record, "record")?, num(variant, "variant")?);
            let r = c.records.get(record).ok_or_else(|| format!("{call} has {} records, not {}", c.records.len(), record + 1))?;
            if variant >= r.variants as usize {
                return Err(format!("{call} record {record} has {} variants", r.variants));
            }
            let (song, lead) = synth_convert::cauldron::phrase_song(c, record, variant, 44100);
            eprintln!("lead-frames {lead}");
            std::fs::write(output, song.write().map_err(|e| e.to_string())?).map_err(|e| format!("{output}: {e}"))
        }
        ["xm", input, patches, output, ref rest @ ..] => {
            // options: --names <tracks.json>, --controls tick|row|note, --thin <bytes>, --keep-layers, --split-pitches, --dry, --exact-chain
            use synth_convert::cauldron::import::{ControlRate, Options};
            let (mut names, mut opts) = (None, Options::default());
            let mut it = rest.iter().peekable();
            while let Some(&o) = it.next() {
                match o {
                    "--keep-layers" => {
                        opts.keep_layers = true;
                        continue;
                    }
                    "--split-pitches" => {
                        opts.split_pitches = true;
                        continue;
                    }
                    "--dry" => {
                        opts.dry = true;
                        continue;
                    }
                    "--exact-chain" => {
                        opts.exact_chain = true;
                        continue;
                    }
                    _ => {}
                }
                match (o, it.next()) {
                    ("--names", Some(&f)) => names = Some(f),
                    ("--controls", Some(&c)) => opts.controls = ControlRate::parse(c).ok_or_else(|| format!("--controls {c}: expected tick, row or note"))?,
                    ("--thin", Some(&b)) => opts.thin = b.parse().map_err(|_| format!("--thin {b}: expected bytes 0-255"))?,
                    _ => return Err(USAGE.to_string()),
                }
            }
            // a mini-cauldron XM with its patch data (change add-cauldron-xm-import), or a plain XM with its generator
            // map (`xm-gen/1`, change add-plain-xm-import), told apart by the JSON's keys; an error writes nothing
            let json = text(patches)?;
            let x = synth_convert::xm::parse(&read(input)?).map_err(|e| format!("{input}: {e}"))?;
            let c = if synth_convert::xmgen::is_map(&json) {
                let m = synth_convert::xmgen::load(&json).map_err(|e| format!("{patches}: {e}"))?;
                let src = synth_convert::xmgen::GenSource::new(&m, &x).map_err(|e| format!("{patches}: {e}"))?;
                synth_convert::xm::convert::convert(&src, &x, 44100, opts)
            } else {
                let p = synth_convert::cauldron::load(&json).map_err(|e| format!("{patches}: {e}"))?;
                synth_convert::cauldron::import::convert_with(&p, &x, 44100, opts)
            }
            .map_err(|e| format!("{input}: {e}"))?;
            for w in &c.warnings {
                eprintln!("warning: {w}");
            }
            eprintln!("tracks {} phrase, {} stored", c.tracks.0, c.tracks.1);
            eprintln!("layers {} dropped ({} same-tick, {} echoes)", c.dropped.0 + c.dropped.1, c.dropped.0, c.dropped.1);
            eprintln!("ambience {} delay, {} reverb tracks", c.ambience.0, c.ambience.1);
            eprintln!("clips {} idle left out", c.idle_clips);
            eprintln!("pingpong-seconds {:.1}", c.pingpong);
            eprintln!("muted-seconds {:.1}", c.muted);
            eprintln!("lead-frames {}", c.lead);
            if let Some(names) = names {
                // the track names as a JSON array (the master excluded), for `song import --meta`'s `tracks`
                let json = format!("[{}]", c.names.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(","));
                std::fs::write(names, json).map_err(|e| format!("{names}: {e}"))?;
            }
            std::fs::write(output, c.song.write().map_err(|e| e.to_string())?).map_err(|e| format!("{output}: {e}"))
        }
        ["xm-triggers", input] => {
            // the replay's triggers as "<start s> <first-tick volume> <offset> <channel> <instrument> <sample> <note>" lines (parity onset check, task 5.2)
            let x = synth_convert::xm::parse(&read(input)?).map_err(|e| format!("{input}: {e}"))?;
            let r = synth_convert::xm::replay::replay(&x, 44100).map_err(|e| format!("{input}: {e}"))?;
            for t in &r.triggers {
                println!("{:.6} {:.4} {} {} {} {} {}", t.at, t.ticks.first().map_or(0.0, |c| c.vol), t.offset, t.channel, t.instrument + 1, t.sample, t.note);
            }
            eprintln!("length {:.6}", r.length);
            Ok(())
        }
        ["migrate", input, output] => {
            let blob = std::fs::read(input).map_err(|e| format!("{input}: {e}"))?;
            let song = synth_convert::model::SongM::read(&blob).map_err(|e| format!("{input}: {e}"))?;
            std::fs::write(output, song.write().map_err(|e| format!("{input}: {e}"))?).map_err(|e| format!("{output}: {e}"))
        }
        ["features", input] => {
            println!("{}", synth_convert::features::features(&read(input)?).map_err(|e| format!("{input}: {e}"))?.join(","));
            Ok(())
        }
        ["features", input, ref rest @ ..] => {
            use synth_convert::features as f;
            let (mut json, mut cost) = (false, None);
            let mut it = rest.iter();
            while let Some(a) = it.next() {
                match *a {
                    "--explain" => json = false,
                    "--json" => json = true,
                    "--cost" => cost = Some(text(it.next().ok_or("--cost needs a file")?)?),
                    _ => return Err(USAGE.into()),
                }
            }
            let table = cost.as_deref().map(f::read_cost);
            let needs = f::explain(&read(input)?, table.as_ref()).map_err(|e| format!("{input}: {e}"))?;
            print!("{}", if json { f::render_json(&needs) } else { f::render_text(&needs) });
            Ok(())
        }
        ["rust", input, output] | ["rust", input, output, _] => {
            let bank = args.get(3).map(|b| read(b)).transpose()?;
            let name = std::path::Path::new(input).file_name().and_then(|n| n.to_str()).unwrap_or(input);
            let src = synth_convert::rust::generate(&read(input)?, bank.as_deref(), name).map_err(|e| format!("{input}: {e}"))?;
            std::fs::write(output, src).map_err(|e| format!("{output}: {e}"))
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(m) => {
            eprintln!("synth-convert: {m}");
            ExitCode::FAILURE
        }
    }
}
