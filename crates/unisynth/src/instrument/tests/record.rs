//! Record engine types in the voice (change add-poespack-softsynth): the record named by the raw sample index, the
//! chunk's record rules, the clock from the slot pitch, the note-on bytes, voice level (design D7.2).

use super::{on, render, with_ins, Ev, UInstrument};
use crate::osc::record::tests::{phrase, run};
use crate::osc::record::{kind, Rec};
use crate::params::{e, env, o, osc, osc_type, smp_index, DEFAULTS};
use synth_core::device::Device;
use synth_core::mix::LoadError;

/// One engine frame per output frame at note 60 (as the engine types' test).
const RATE: f64 = 256.0 * 261.625_565_300_598_6 * (1.0 - 1e-6);

fn patch(ty: usize, index: f32, edits: &[(usize, f32)], entries: &[&[u8]]) -> Vec<u8> {
    let mut v = DEFAULTS;
    v[env(0, e::ATTACK)] = 0.0;
    v[env(0, e::SUSTAIN)] = 1.0;
    v[osc(0, o::TYPE)] = osc_type::encode(ty);
    v[smp_index(0)] = index;
    for &(i, x) in edits {
        v[i] = x;
    }
    crate::chunk::encode(&v, entries)
}

fn rec() -> Vec<u8> {
    phrase(false, 4, 1500)
}

fn play(edits: &[(usize, f32)], evs: &[Ev], n: usize) -> Vec<f32> {
    let r = rec();
    with_ins(&patch(osc_type::PHRASE_VOICE, 1.0, edits, &[&r]), RATE, |ins| render(ins, RATE, evs, n, 512)).0
}

/// The record's XM frames from `start`, forward or backward (output scale).
fn frames(start: usize, back: bool, n: usize) -> Vec<f32> {
    let r = rec();
    let p = Rec::parse(&r, kind::PHRASE).unwrap();
    let all = run(&p, p.frames as usize);
    let at = |i: i64| {
        let c = i + p.skip as i64;
        if (0..p.frames as i64).contains(&c) { all[c as usize] as f32 / 128.0 } else { 0.0 }
    };
    (0..n as i64).map(|k| if back { at((start as i64 - k).max(0)) } else { at(start as i64 + k) }).collect()
}

fn bytes(hi: u8, lo: u8, back: bool) -> Vec<(usize, f32)> {
    vec![(osc(0, o::TRACKING), hi as f32 / 255.0), (osc(0, o::PM_OUT), lo as f32 / 255.0), (osc(0, o::FEEDBACK), if back { 1.0 } else { 0.0 })]
}

const FADE: usize = 16;

fn delayed(out: &[f32], want: &[f32], delay: usize, tol: f32) {
    let k = (FADE..out.len()).max_by(|&a, &b| want[a - delay].abs().total_cmp(&want[b - delay].abs())).unwrap();
    let g = out[k] / want[k - delay];
    let peak = want.iter().fold(0.0f32, |m, v| m.max(v.abs())) * g.abs();
    assert!(g.abs() > 0.1, "gain {g}");
    for i in FADE..out.len() {
        assert!((out[i] - g * want[i - delay]).abs() <= tol * peak, "frame {i}: {} vs {}", out[i], g * want[i - delay]);
    }
}

#[test]
fn at_one_engine_frame_per_output_frame_the_slot_is_the_record_two_frames_late() {
    let out = play(&[], &[on(0, 60)], 3000);
    delayed(&out, &frames(0, false, 3000), 2, 2e-3);
}

#[test]
fn speed_follows_pitch() {
    let low = play(&[], &[on(0, 60)], 2400);
    let high = play(&[], &[on(0, 72)], 1200);
    for n in FADE..1190 {
        assert!((high[n] - low[2 * n + 1]).abs() < 2e-3, "frame {n}: {} vs {}", high[n], low[2 * n + 1]);
    }
}

#[test]
fn the_start_and_backward_bytes() {
    let out = play(&bytes(1, 3, false), &[on(0, 60)], 800);
    delayed(&out, &frames(4096 + 48, false, 800), 2, 2e-3);
    let out = play(&bytes(0, 200, true), &[on(0, 60)], 3300);
    let want = frames(3200, true, 3300);
    assert!(want[0] != want[100]);
    // the clock sits 1e-6 under one frame: over 3000 frames the resampler's phase drifts 0.003 frames (D7.2: a
    // backward pass is exact at engine-frame level, `osc::record` tests)
    delayed(&out, &want, 2, 3e-3);
}

#[test]
fn an_automated_sample_index_changes_nothing() {
    let r = rec();
    let c = patch(osc_type::PHRASE_VOICE, 1.0, &[], &[&r]);
    let a = with_ins(&c, RATE, |ins| render(ins, RATE, &[on(0, 60)], 1000, 512)).0;
    let b = with_ins(&c, RATE, |ins| {
        ins.set_param(smp_index(0), 2.0);
        render(ins, RATE, &[on(0, 60)], 1000, 512)
    })
    .0;
    assert_eq!(a, b);
}

#[test]
fn the_chunk_rules_for_records() {
    let r = rec();
    let need = |c: Vec<u8>| UInstrument::need(&c).err();
    // missing: index 2 of 1 entry, or index 0
    assert_eq!(need(patch(osc_type::PHRASE_VOICE, 2.0, &[], &[&r])), Some(LoadError::BadChunk));
    assert_eq!(need(patch(osc_type::PHRASE_VOICE, 0.0, &[], &[&r])), Some(LoadError::BadChunk));
    // the wrong kind: a chirp slot names a phrase record
    assert_eq!(need(patch(osc_type::SINE_CHIRP, 1.0, &[], &[&r])), Some(LoadError::BadChunk));
    // too long: 17 steps of 4096 frames
    let mut long = r.clone();
    long[9..13].copy_from_slice(&70_000u32.to_le_bytes());
    assert_eq!(need(patch(osc_type::PHRASE_VOICE, 1.0, &[], &[&long])), Some(LoadError::BadChunk));
    // named twice: a GSM sampler names the record too
    let sampler = [(osc(1, o::TYPE), osc_type::encode(osc_type::SAMPLER)), (smp_index(1), 1.0)];
    assert_eq!(need(patch(osc_type::PHRASE_VOICE, 1.0, &sampler, &[&r])), Some(LoadError::BadChunk));
    // a sampler naming a record entry no record slot names reads it as GSM
    assert!(need(patch(osc_type::OFF, 0.0, &sampler, &[&r])).is_some());
    assert_eq!(need(patch(osc_type::PHRASE_VOICE, 1.0, &[], &[&r])), None);
    // two record slots may play one record (each voice keeps its own run)
    let twin = [(osc(1, o::TYPE), osc_type::encode(osc_type::PHRASE_VOICE)), (smp_index(1), 1.0)];
    assert_eq!(need(patch(osc_type::PHRASE_VOICE, 1.0, &twin, &[&r])), None);
}

#[cfg(feature = "std")]
#[test]
fn a_records_only_phrase_song_needs_the_phrase_module_and_no_gsm() {
    let r = rec();
    let n = crate::needs::instrument(&patch(osc_type::PHRASE_VOICE, 1.0, &[], &[&r]), &|_| None).unwrap();
    assert!(n.contains(&crate::module::OSC_PHRASE_VOICE));
    assert!(!n.contains(&crate::module::SAMPLE_GSM));
    for (t, m) in [
        (osc_type::ADDITIVE_PAD, crate::module::OSC_ADDITIVE_PAD),
        (osc_type::SINE_CHIRP, crate::module::OSC_SINE_CHIRP),
        (osc_type::PARTIAL_STACK, crate::module::OSC_PARTIAL_STACK),
        (osc_type::SINE_MIX, crate::module::OSC_SINE_MIX),
        (osc_type::NOISE_BURST, crate::module::OSC_NOISE_BURST),
    ] {
        let mut v = DEFAULTS;
        v[osc(0, o::TYPE)] = osc_type::encode(t);
        let n = crate::needs::instrument(&crate::chunk::encode(&v, &[]), &|_| None);
        assert!(n.is_err() || n.unwrap().contains(&m), "{t}");
    }
}

#[test]
fn a_reset_clears_the_watermark() {
    let r = rec();
    with_ins(&patch(osc_type::PHRASE_VOICE, 1.0, &[], &[&r]), RATE, |ins| {
        render(ins, RATE, &[on(0, 60)], 3000, 512);
        let marks = |ins: &UInstrument| ins.voices().iter().filter_map(|v| v.record_run(0)).map(|r| r.snapshots()).max().unwrap();
        assert!(marks(ins) >= 2);
        ins.reset();
        assert_eq!(marks(ins), 0);
    });
}
