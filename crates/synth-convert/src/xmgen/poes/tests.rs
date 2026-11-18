use super::*;
use unisynth::osc::record::{CombRun, Rec, AUX_LEN};

fn zenekk() -> std::path::PathBuf {
    std::env::var("ZENEKK_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Downloads/zenekk"))
}

fn map(intro: &str) -> crate::xmgen::Map {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/xm-gen/maps").join(format!("{intro}.json"));
    crate::xmgen::load(&std::fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn every_committed_record_encodes() {
    for intro in ["quad-theta", "quad-pure"] {
        let mut n = 0;
        for e in map(intro).samples {
            if let Some(g) = e.generated {
                encode(&g.engine, &g.params, crate::cauldron::R).unwrap_or_else(|err| panic!("{intro} instrument {}: {err}", e.instrument));
                n += 1;
            }
        }
        assert_eq!(n, if intro == "quad-theta" { 23 } else { 31 });
    }
}

#[test]
fn errors_name_the_field() {
    let m = map("quad-theta");
    let g = m.samples.iter().find_map(|e| e.generated.clone().filter(|g| g.engine == "phrase-voice")).unwrap();
    let mut p = g.params.clone();
    p["track"][20] = 101.into();
    assert_eq!(encode("phrase-voice", &p, crate::cauldron::R).unwrap_err(), "`params.track[20]` is not an integer in 0..=100");
    let mut p = g.params.clone();
    p["state"].as_object_mut().unwrap().remove("rng");
    assert!(encode("phrase-voice", &p, crate::cauldron::R).unwrap_err().contains("params.state.rng"));
}

/// Frame-level parity (design D7.1): each record against the executable's samples (`$ZENEKK_DIR/xm-gen/<intro>.
/// reference.xm`, Theta and Pure's records without a comb) or Pure's pre-comb buffers (`precomb/`, task 2.5), over the
/// call's own frames. Target: ≤ 1 off on ≥ 99.9 % of the frames, none off by more than 8. Pure's instrument 1 is
/// approximate by design (D9) and only reported.
#[test]
fn records_match_the_originals_frames() {
    let dir = zenekk().join("xm-gen");
    if !dir.join("quad-theta.reference.xm").exists() {
        eprintln!("skipped: no reference material in {}", dir.display());
        return;
    }
    let mut fails = vec![];
    for intro in ["quad-theta", "quad-pure"] {
        let xm = crate::xm::parse(&std::fs::read(dir.join(format!("{intro}.reference.xm"))).unwrap()).unwrap();
        for e in map(intro).samples {
            let Some(g) = e.generated else { continue };
            let bytes = encode(&g.engine, &g.params, crate::cauldron::R).unwrap();
            let r = Rec::parse(&bytes, kind_of(&g.engine).unwrap()).unwrap();
            let mut aux = vec![0.0f32; AUX_LEN];
            r.aux(&mut aux);
            let mut st = r.entry();
            let mut lines = vec![0.0f32; r.lines()];
            let mut comb = CombRun { lines: &mut lines, pos: 0 };
            let (mut vals, mut outs) = (vec![], vec![]);
            for _ in 0..r.frames {
                let mut s2 = st;
                vals.push(r.step(&mut s2, &aux, 1.0));
                outs.push(r.byte(r.frame(&mut st, &mut comb, &aux, 1.0)) as f64);
            }
            let (got, want): (Vec<f64>, Vec<f64>) = if r.comb.is_some() {
                let f = std::fs::read(dir.join(format!("precomb/{intro}-ins{:02}.f32", e.instrument))).unwrap();
                let want = f.chunks(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64);
                vals.iter().map(|&v| v as f64).zip(want).unzip()
            } else {
                let data = &xm.instruments[e.instrument - 1].samples[e.sample].data;
                (0..data.len())
                    .filter_map(|j| {
                        let c = j as i64 + r.skip as i64;
                        (0..r.frames as i64).contains(&c).then(|| (outs[c as usize], (data[j] >> 8) as f64))
                    })
                    .unzip()
            };
            let d: Vec<f64> = got.iter().zip(&want).map(|(a, b)| (a - b).abs()).collect();
            let n = d.len().max(1) as f64;
            let exact = d.iter().filter(|&&x| x == 0.0).count() as f64 / n;
            let near = d.iter().filter(|&&x| x <= 1.0).count() as f64 / n;
            let max = d.iter().cloned().fold(0.0, f64::max);
            let pass = near >= 0.999 && max <= 8.0;
            let first = d.iter().position(|&x| x > 1.0);
            eprintln!("{intro} ins {:2} {:13} frames {:6} exact {:7.3}% <=1 {:7.3}% max {max:8.3} first>1 {first:?} {}", e.instrument, g.engine, d.len(), exact * 100.0, near * 100.0, if pass { "OK" } else { "FAIL" });
            if !pass && !(intro == "quad-pure" && e.instrument == 1) {
                fails.push(format!("{intro} {}", e.instrument));
            }
        }
    }
    assert!(fails.is_empty(), "outside the target: {fails:?}");
}

/// Spec "Converted song" / "Fudge unchanged" (design D6): the converted Theta and Pure load, every generated track's
/// slot 1 is its record type naming its record, and the songs hold no PCM but the stored samples (GSM entries only).
#[test]
fn the_converted_quad_songs_load_with_their_records() {
    let z = zenekk();
    for (intro, xm, stored) in [("quad-theta", "Quad - Theta.xm", 4), ("quad-pure", "Quad - Pure.xm", 3)] {
        let Ok(bytes) = std::fs::read(z.join(xm)) else {
            eprintln!("skip: {xm} absent");
            continue;
        };
        let x = crate::xm::parse(&bytes).unwrap();
        let m = map(intro);
        let c = crate::xm::convert::convert(&crate::xmgen::GenSource::new(&m, &x).unwrap(), &x, 44100, crate::cauldron::import::Options::default()).unwrap();
        let blob = c.song.write().unwrap();
        let song = crate::model::SongM::read(&blob).unwrap();
        let (mut records, mut gsm) = (0, 0);
        for d in song.devices.iter().filter(|d| d.kind == unisynth::kind::INSTRUMENT) {
            let ch = unisynth::chunk::Chunk::parse(&d.chunk).unwrap_or_else(|e| panic!("{intro}: {e:?}"));
            for k in 0..ch.sample_count() {
                if ch.is_record_entry(k) {
                    records += 1;
                } else {
                    gsm += 1;
                }
            }
            if let Some((kind, body)) = ch.record_of(0) {
                let v = ch.values();
                assert_eq!(v[unisynth::params::osc(0, unisynth::params::o::SHAPE + unisynth::params::shape::REC_KEY_FOLLOW)], 1.0, "{intro}: key-follow 1");
                assert_eq!(v[unisynth::params::osc(0, unisynth::params::o::SHAPE + unisynth::params::shape::REC_TIME_FOLLOW)], 1.0, "{intro}: time follow 1");
                // the reference rate is a playback rate of the song (8363 Hz × 2^(n/12) with the finetune, D10)
                let r = unisynth::osc::record::Rec::parse(body, kind).unwrap();
                assert!((2000.0..200_000.0).contains(&r.rate), "{intro}: rate {}", r.rate);
            }
        }
        assert_eq!(gsm, c.tracks.1, "{intro}: GSM entries are the stored samples' tracks ({stored} samples)");
        assert!(records >= if intro == "quad-theta" { 23 } else { 31 }, "{intro}: {records} records");
        assert!(synth_core::mix::Song::parse(&blob).is_ok(), "{intro}: the song parses");
    }
}

#[test]
fn a_ping_pong_pass_plays_backward() {
    // design D13: a record without a comb (Theta's pad) is seekable, its backward pass a backward note at its top
    use crate::cauldron::PEv;
    use crate::xmgen::Engine;
    let m = map("quad-theta");
    let g = m.samples.iter().find_map(|e| e.generated.clone().filter(|g| g.engine == "additive-pad")).unwrap();
    let e = ENGINES.iter().find(|e| e.id == g.engine).unwrap();
    assert!(e.seekable(&g.params));
    let seg = |t0, t1, x0, x1| crate::cauldron::import::Seg { t0, t1, x0, x1 };
    let path = crate::cauldron::import::Path { segs: vec![seg(0.0, 100.0, 0.0, 4800.0), seg(100.0, 150.0, 4800.0, 2400.0)], end: 150.0, pieces: vec![], backward: 50.0 };
    let gens: Vec<_> = e.events(&g.params, 1.0, &path).into_iter().filter_map(|v| if let PEv::Gen { hi, lo, back } = v.what { Some((v.at, hi, lo, back)) } else { None }).collect();
    assert_eq!(gens, vec![(0.0, 0, 0, 0), (100.0, 1, 44, 255)], "4800 = 1·4096 + 44·16");
}

#[test]
fn a_comb_records_later_runs_keep_its_lines() {
    use crate::cauldron::PEv;
    use crate::xmgen::Engine;
    let m = map("quad-pure");
    let g = m.samples.iter().find_map(|e| e.generated.clone().filter(|g| g.params.get("comb").is_some())).unwrap();
    let e = ENGINES.iter().find(|e| e.id == g.engine).unwrap();
    assert!(!e.seekable(&g.params));
    let path = crate::cauldron::import::Path {
        segs: vec![
            crate::cauldron::import::Seg { t0: 0.0, t1: 100.0, x0: 0.0, x1: 100.0 },
            crate::cauldron::import::Seg { t0: 100.0, t1: 150.0, x0: 50.0, x1: 100.0 },
        ],
        end: 150.0,
        pieces: vec![],
        backward: 0.0,
    };
    let backs: Vec<u8> = e.events(&g.params, 44100.0, &path).iter().filter_map(|v| if let PEv::Gen { back, .. } = v.what { Some(back) } else { None }).collect();
    assert_eq!(backs, [0, 255]);
}

#[test]
#[ignore]
fn zz_bench_records() {
    for intro in ["quad-theta", "quad-pure"] {
        for e in map(intro).samples {
            let Some(g) = e.generated else { continue };
            let bytes = encode(&g.engine, &g.params, crate::cauldron::R).unwrap();
            let r = Rec::parse(&bytes, kind_of(&g.engine).unwrap()).unwrap();
            let mut aux = vec![0.0f32; AUX_LEN];
            r.aux(&mut aux);
            let t = std::time::Instant::now();
            let mut st = r.entry();
            let te = t.elapsed();
            let t = std::time::Instant::now();
            let mut s = 0.0f32;
            for _ in 0..r.frames {
                s += r.step(&mut st, &aux, 1.0);
            }
            let d = t.elapsed();
            eprintln!("{intro} {:2} {:13} entry {:8.3} ms  {:7.1} ns/frame {s}", e.instrument, g.engine, te.as_secs_f64() * 1e3, d.as_secs_f64() * 1e9 / r.frames as f64);
        }
    }
}

/// Spec "Record reference rate" (D10, D14): the reference is the rate held longest; each note is timed at its own
/// rate (time follow 1: an octave up lasts half as long, as the original's sample).
#[test]
fn the_reference_rate_is_the_longest_held_and_notes_keep_their_own_timing() {
    use crate::xm::{Cell, Env, Instrument, Pattern, Sample, Xm};
    let m = map("quad-theta");
    let e = m.samples.iter().find(|e| e.generated.as_ref().is_some_and(|g| g.engine == "sine-chirp")).unwrap();
    let g = e.generated.clone().unwrap();
    let len = g.length as usize;
    let s = Sample { name: "c".into(), loop_start: 0, loop_len: 0, volume: 64, finetune: 0, loop_kind: 0, bits16: false, pan: 128, relative: 0, data: vec![0; len] };
    let ins = Instrument { name: "i".into(), keymap: [0; 96], vol_env: Env::default(), pan_env: Env::default(), vibrato: [0; 4], fadeout: 0, samples: vec![s] };
    // C-5 three times, C-6 once
    let note = |n: u8| Cell { note: n, instrument: 1, ..Cell::default() };
    let mut rows = vec![];
    for n in [61, 61, 61, 73] {
        rows.push(note(n));
        rows.extend((0..15).map(|_| Cell::default()));
    }
    let x = Xm { name: "t".into(), channels: 1, restart: 0, linear: true, speed: 6, bpm: 125, order: vec![0], patterns: vec![Pattern { rows: rows.len() as u16, cells: rows }], instruments: vec![ins], mix: Default::default() };
    let map = crate::xmgen::Map { intro: "t".into(), samples: vec![crate::xmgen::Entry { instrument: 1, sample: 0, generated: Some(g) }] };
    let src = crate::xmgen::GenSource::new(&map, &x).unwrap();
    let r = crate::xm::replay::replay(&x, 44100).unwrap();
    use crate::xm::convert::Source;
    let ids = src.ids(&x).unwrap();
    let refs = crate::xm::convert::reference_rates(&src, &r, &ids);
    let c5 = 2.0 * 8363.0;
    assert!((refs[&0] - c5).abs() < 0.01, "{refs:?}");
    // the converted song: every note lasts the sample's frames at its own rate
    let conv = crate::xm::convert::convert(&src, &x, 44100, crate::cauldron::import::Options::default()).unwrap();
    let song = crate::model::SongM::read(&conv.song.write().unwrap()).unwrap();
    let at = |hz: f64| len as f64 / hz * 44100.0;
    let mut lens = vec![];
    for t in &song.tracks {
        let mut at = 0i64;
        for &(d, _, v) in &song.lanes[t.lane] {
            at += d as i64;
            if v.is_none() {
                lens.push(d as f64);
            }
        }
        let _ = at;
    }
    lens.sort_by(f64::total_cmp);
    assert_eq!(lens.len(), 4, "{lens:?}");
    let want = [at(2.0 * c5), at(c5), at(c5), at(c5)];
    assert!(lens.iter().zip(want).all(|(&l, w)| (l - w).abs() < 2.0), "{want:?} frames: {lens:?}");
}

/// Diagnostic (ignored): Theta's pad (instrument 6) at pitches 0.5 and 2, ours and the pitch-1 render resampled,
/// written to /tmp/padp/*.f32 for comparison.
#[test]
#[ignore]
fn dump_pad_pitches() {
    use unisynth::osc::record::{CombRun, Pitch, AUX_LEN};
    let m = map("quad-theta");
    let g = m.samples.iter().find(|e| e.instrument == 6).and_then(|e| e.generated.clone()).unwrap();
    let bytes = encode(&g.engine, &g.params, crate::cauldron::R).unwrap();
    let r = Rec::parse(&bytes, kind_of(&g.engine).unwrap()).unwrap();
    let mut aux = vec![0.0f32; AUX_LEN];
    r.aux(&mut aux);
    let run = |p: Pitch| {
        let mut st = r.entry();
        let mut lines = vec![0.0f32; r.lines()];
        let mut comb = CombRun { lines: &mut lines, pos: 0 };
        (0..r.frames).map(|_| r.value(r.frame(&mut st, &mut comb, &aux, p))).collect::<Vec<f32>>()
    };
    std::fs::create_dir_all("/tmp/padp").unwrap();
    let put = |n: &str, v: &[f32]| std::fs::write(format!("/tmp/padp/{n}.f32"), v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    let one = run(Pitch::ONE);
    put("one", &one);
    for (n, k) in [("half", 0.5), ("double", 2.0)] {
        put(&format!("{n}-kf1"), &run(Pitch::new(k, 1.0)));
        put(&format!("{n}-kf0"), &run(Pitch::new(k, 0.0)));
        // the original: the pitch-1 sample read at k frames per frame
        let rs: Vec<f32> = (0..r.frames as usize).map(|i| {
            let x = i as f64 * k;
            let j = x as usize;
            if j + 1 >= one.len() { 0.0 } else { (one[j] as f64 * (1.0 - x.fract()) + one[j + 1] as f64 * x.fract()) as f32 }
        }).collect();
        put(&format!("{n}-resampled"), &rs);
    }
    eprintln!("frames {} rate {}", r.frames, r.rate);
}
