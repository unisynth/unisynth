//! Record engine types in the voice (change add-poespack-softsynth): the record named by the raw sample index, the
//! chunk's record rules, the generator at its reference rate and the slot pitch as its pitch (design D10), the
//! note-on bytes, voice level (design D7.2).

use super::{on, render, with_ins, Ev, UInstrument};
use crate::osc::record::tests::{phrase, run_at};
use crate::osc::record::{kind, Rec};
use crate::params::{e, env, o, osc, osc_type, smp_index, DEFAULTS};
use synth_core::device::Device;
use synth_core::mix::LoadError;

/// The song rate: one call frame per output frame (the test records' reference rate, as the engine types' test).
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

/// Plays the test record; time follow 0 (the fixed time base, D10) unless `edits` set it.
fn play(edits: &[(usize, f32)], evs: &[Ev], n: usize) -> Vec<f32> {
    let r = rec();
    let mut all = vec![(osc(0, o::SHAPE + crate::params::shape::REC_TIME_FOLLOW), 0.0)];
    all.extend_from_slice(edits);
    with_ins(&patch(osc_type::PHRASE_VOICE, 1.0, &all, &[&r]), RATE, |ins| render(ins, RATE, evs, n, 512)).0
}

/// The record's XM frames from `start` at pitch `pitch` (output scale).
fn frames(start: usize, pitch: f64, n: usize) -> Vec<f32> {
    let r = rec();
    let p = Rec::parse(&r, kind::PHRASE).unwrap();
    let all = run_at(&p, p.frames as usize, pitch);
    let at = |i: i64| {
        let c = i + p.skip as i64;
        if (0..p.frames as i64).contains(&c) { p.value(all[c as usize]) } else { 0.0 }
    };
    (0..n as i64).map(|k| at(start as i64 + k)).collect()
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
    delayed(&out, &frames(0, 1.0, 3000), 2, 2e-3);
}

#[test]
fn the_note_is_the_generators_pitch_and_the_timing_stays() {
    // note 72: the generator at pitch 2, still one call frame per output frame
    let high = play(&[], &[on(0, 72)], 3000);
    // the clock sits 1e-6 over one call frame: at pitch 2 the resampler's 0.003-frame drift shows more
    delayed(&high, &frames(0, 2.0, 3000), 2, 5e-3);
    // the slot's own tuning is pitch too: an octave down
    let low = play(&[(osc(0, o::OCTAVE), 0.4)], &[on(0, 60)], 3000);
    let want = frames(0, 0.5, 3000);
    assert_ne!(want, frames(0, 1.0, 3000));
    delayed(&low, &want, 2, 5e-3);
}

#[test]
fn key_follow_is_shape_0() {
    use crate::osc::record::Pitch;
    let r = rec();
    let p = Rec::parse(&r, kind::PHRASE).unwrap();
    let want = |pt: Pitch| {
        let all = run_at(&p, p.frames as usize, pt);
        (0..3000i64).map(|k| { let c = k + p.skip as i64; if (0..p.frames as i64).contains(&c) { p.value(all[c as usize]) } else { 0.0 } }).collect::<Vec<f32>>()
    };
    let shape0 = |v: f32| vec![(osc(0, o::SHAPE + crate::params::shape::REC_KEY_FOLLOW), v)];
    let full = play(&shape0(1.0), &[on(0, 72)], 3000);
    let none = play(&shape0(0.0), &[on(0, 72)], 3000);
    let (wf, wn) = (want(Pitch { r: 2.0, s: 2.0 }), want(Pitch { r: 2.0, s: 1.0 }));
    assert_ne!(wf, wn);
    delayed(&full, &wf, 2, 5e-3);
    delayed(&none, &wn, 2, 5e-3);
}

#[test]
fn the_start_and_backward_bytes() {
    let out = play(&bytes(1, 3, false), &[on(0, 60)], 800);
    delayed(&out, &frames(4096 + 48, 1.0, 800), 2, 2e-3);
    // the backward byte plays backward from there (design D13)
    let out = play(&bytes(0, 200, true), &[on(0, 60)], 1300);
    let mut rev = frames(3200 - 1299, 1.0, 1300);
    rev.reverse();
    delayed(&out, &rev, 2, 2e-3);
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

#[test]
fn time_follow_is_shape_1() {
    // design D14: at time follow 1 the clock follows the pitch and the generator runs at pitch 1 (the original's
    // arithmetic): an octave down plays the pitch-1 frames at half speed; at 0 the clock stays (D10)
    use crate::osc::record::Pitch;
    let (tick, p) = crate::osc::record_clock(0.75, (2.0 * 0.75 / crate::osc::engine::FRAMES_PER_CYCLE) as f32, 1.0, 1.0);
    assert_eq!((tick, p.r, p.s), (1.5, 1.0, 1.0));
    let (tick, p) = crate::osc::record_clock(0.75, (2.0 * 0.75 / crate::osc::engine::FRAMES_PER_CYCLE) as f32, 1.0, 0.0);
    assert_eq!(tick, 0.75);
    assert!((p.r - 2.0).abs() < 1e-6 && (p.s - 2.0).abs() < 1e-6);
    let _ = Pitch::ONE;
    let shape1 = |v: f32| vec![(osc(0, o::SHAPE + crate::params::shape::REC_TIME_FOLLOW), v), (osc(0, o::OCTAVE), 0.4)];
    // the gate of step 1 closes at call frame 900: at 1800 output frames when the clock follows, at 900 when not
    let e = |y: &[f32], s: usize| y[s..s + 150].iter().map(|v| v * v).sum::<f32>();
    let low = play(&shape1(1.0), &[on(0, 60)], 4000);
    assert!(e(&low, 1500) > 10.0 * e(&low, 2700), "follows: still open at 1500, closed by 2700");
    assert!(e(&low, 1000) > 0.1 * e(&low, 500), "follows: not closed at 1000");
    let fixed = play(&shape1(0.0), &[on(0, 60)], 4000);
    assert!(e(&fixed, 700) > 10.0 * e(&fixed, 1250), "fixed: closed by 1250 (step 2 at 1500)");
    delayed(&fixed, &frames(0, 0.5, 4000), 2, 5e-3);
}
