use super::*;

/// The reference rate of the test records (Hz): note 60's slot pitch × 256, so note 60 plays them at pitch 1.
pub(crate) const RATE: f32 = 66_976.145;

/// A record writer for tests (the converter has its own, `synth-convert` `xmgen/poes.rs`).
#[derive(Default)]
pub(crate) struct W(pub Vec<u8>);

impl W {
    pub fn head(kind: u8, b: bool, comb: bool, skip: i32, frames: u32) -> W {
        let mut w = W(b"ER".to_vec());
        w.u8(VERSION).u8(kind).u8(b as u8 | (comb as u8) << 1).u32(skip as u32).u32(frames).f32(RATE);
        w
    }
    pub fn u8(&mut self, v: u8) -> &mut Self {
        self.0.push(v);
        self
    }
    pub fn u16(&mut self, v: u16) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }
    pub fn u32(&mut self, v: u32) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }
    pub fn f32(&mut self, v: f32) -> &mut Self {
        self.u32(v.to_bits())
    }
    pub fn f64(&mut self, v: f64) -> &mut Self {
        self.0.extend_from_slice(&v.to_bits().to_le_bytes());
        self
    }
}

/// A phrase record: `steps` steps of `len` frames, notes rising by 2, every gate 60 % but the last (100 %), slides
/// on odd steps, an LFO, the leaky integrator.
pub(crate) fn phrase(b: bool, steps: u8, len: u32) -> Vec<u8> {
    let mut w = W::head(kind::PHRASE, b, false, 3, steps as u32 * len);
    // values of Theta's instrument 9 and Pure's 13 (`tools/xm-gen/maps`), noise added
    w.u8(if b { 3 } else { 0 }).u8(1).u8(0).u8(tab::SAW).u8(tab::SQUARE).u8(tab::SAW).u8(steps).u32(len).u16(if b { 200 } else { 255 });
    w.f32(if b { 1.06 } else { 0.0 });
    let f: [f32; 11] = if b { [1.05, 0.001, 0.0002, 4.0, 0.01, 2.0, 2.01, 1.99, 3.0, 0.5, 0.0] } else { [240.0, 1e-4, 4e-4, 7.0, 0.02, 1.0, 1.99, 1.01, 6.0, 3.0, 3.0] };
    for v in f {
        w.f32(v);
    }
    for k in 0..17u8 {
        w.u8(10 + 2 * k);
    }
    for k in 0..17u8 {
        w.u8(if k == steps { 100 } else { 60 });
    }
    for k in 0..17u8 {
        w.u8(k & 1);
    }
    if b {
        w.u8(1).u8(tab::SINE).u8(1).f32(2.0).f32(-0.01).f32(0.0);
    } else {
        w.u8(1).u8(tab::SINE).u8(1).f32(50.0).f32(0.05).f32(0.0);
    }
    let st: [f32; 6] = if b { [6.36, 0.0, 0.0, -319.75, 0.0, 1.7e-7] } else { [10.0, 31.8, -25.84, 3193.78, 31.8, 24.52] };
    for v in st {
        w.f32(v);
    }
    w.u32(0x8_39B7);
    w.0
}

fn pad(frames: u32) -> Vec<u8> {
    let mut w = W::head(kind::PAD, false, false, 5, frames);
    w.u8(tab::SQUARE).u8(0).u8(2).u8(1).u8(1).u8(3).u8(8).u16(20).u16(0);
    for v in [0.3f32, 64.0, 8.0, 1.0, 20.0, 12.0, 1.0001] {
        w.f32(v);
    }
    w.f64(0.0001).u8(3).u8(0);
    for v in [1.0f32, 1.2, 40.0, 3.5, 0.0] {
        w.f32(v);
    }
    for k in 0..3u32 {
        w.f32(k as f32 * 7.5).u32(0x1234 + k).f32(0.5).f32(-0.25);
    }
    w.0
}

fn stack(frames: u32, comb: bool) -> Vec<u8> {
    let mut w = W::head(kind::STACK, true, comb, -100, frames);
    w.u8(2);
    // filtered, formula table, carried phase, a ramp
    w.u8(0).u8(tab::FORMULA).u8(3).u8(1).u8(3).u8(5).f32(0.34);
    w.u8(1).u16(5);
    for v in [1.3f32, 1.2, 8000.0, 503.0, 1.0, 1008.0, -1008.0, 12.0] {
        w.f32(v);
    }
    w.u8(1).f64(1.2e-5).f64(0.4);
    w.u16(1008).f32(-1.5).u8(2).u16(6).f32(100.0).f32(-1.0).u16(12).f32(5.0).f32(0.5).u8(0x80).u8(0x80);
    // LFO form
    w.u8(1).u8(tab::SAW).u8(2).u8(1).u8(2).f32(0.3).u32(frames + 7);
    for v in [20.0f32, 500.0, 1000.0, 4.0] {
        w.f32(v);
    }
    w.f64(0.1);
    if comb {
        w.f32(0.2).u8(0).u8(1).u8(2).u32(7).u32(5).u32(11);
    }
    w.0
}

fn burst() -> Vec<u8> {
    let mut w = W::head(kind::BURST, true, false, -79, 400);
    w.u32(968_294_408).f32(1.1).f32(0.01).f32(-50.0).u8(3);
    for (g, c, e) in [(6.0f32, 6.0f32, 100u32), (10.0, 6.2, 200), (14.0, 6.4, 300)] {
        w.f32(g).f32(c).u32(e);
    }
    w.0
}

fn chirp(b: bool) -> Vec<u8> {
    let mut w = W::head(kind::CHIRP, b, false, 16, 3000);
    w.f32(0.01).f32(0.0).f32(1.0).f64(if b { 0.0003 } else { 0.0002 }).f64(-0.0004);
    w.0
}

fn mixr() -> Vec<u8> {
    let mut w = W::head(kind::MIX, true, true, -104, 600);
    w.f32(1.2).f32(1.3).f32(0.0).f32(0.0).f32(0.0);
    w.f32(0.3).u8(0).u8(0).u8(2).u32(31).u32(57);
    w.0
}

/// Runs a record from its entry state at pitch `p`: the values (combs included, unrounded).
pub(crate) fn run_at(r: &Rec, n: usize, p: impl Into<Pitch> + Copy) -> Vec<f32> {
    let mut aux = vec![0.0f32; AUX_LEN];
    r.aux(&mut aux);
    let mut g = r.entry();
    let mut lines = vec![0.0f32; r.lines()];
    let mut comb = CombRun { lines: &mut lines, pos: 0 };
    (0..n).map(|_| r.frame(&mut g, &mut comb, &aux, p)).collect()
}

/// The original's 8-bit frames: the values at pitch 1, stored (`byte`).
pub(crate) fn run(r: &Rec, n: usize) -> Vec<i8> {
    run_at(r, n, 1.0).into_iter().map(|v| r.byte(v)).collect()
}

#[test]
fn tables_keep_the_originals_quirks() {
    init();
    let (sa, sb) = (table(false, tab::SINE).unwrap(), table(true, tab::SINE).unwrap());
    assert_eq!(sa[1023], 0.0, "Theta's last entries are 0");
    assert_eq!(table(false, tab::SAW).unwrap()[1023], 0.0);
    assert_eq!(table(true, tab::SAW).unwrap()[1023], -127.0, "Pure's saw runs to the end");
    let sq = table(true, tab::SQUARE).unwrap();
    assert_eq!((sq[0], sq[510], sq[511], sq[512], sq[1022], sq[1023]), (127.0, 127.0, 0.0, -128.0, -128.0, 0.0));
    // Theta's sine runs over 3.1427 (not π): entry 512 is past the zero crossing
    assert!(sa[512] < 0.0 && sb[512].abs() < 1e-3);
    // stored truncating toward zero
    assert_eq!(sb[256], 127.0);
    for i in 0..1024 {
        let x = libm::sin(2.0 * i as f64 * core::f64::consts::PI * 0.0009765625) * 127.0;
        assert!((sb[i] as f64).abs() <= x.abs() && (x - sb[i] as f64).abs() < 1e-5);
    }
    assert_eq!(sa[100], f32t(libm::sin(2.0 * 100.0 * 3.1427 * 0.0009765625) * 127.0));
    assert!(table(false, tab::COS).is_none());
}

#[test]
fn the_lcg_runs_the_originals_recurrence() {
    let mut s = 0x8_39B7u32;
    let a = lcg(&mut s);
    assert_eq!(s, 0x8_39B7u32.wrapping_mul(0x13A_4E35).wrapping_add(1));
    assert_eq!(a, (s >> 16) & 0x7fff);
}

#[test]
fn stores_truncate_toward_zero_and_exact_sums_chop_the_exact_value() {
    assert_eq!(f32t(0.1), f32::from_bits(0.1f32.to_bits() - 1));
    assert_eq!(f32t(-0.1), f32::from_bits((-0.1f32).to_bits() - 1));
    // 0.3·3 rounds up to 0.9000000000000001 in f64 but the exact product is below: the chop keeps the lower f32
    let a = 3.0f32;
    assert_eq!(mul_chop(a, 0.3), f32t(0.9));
    // an f32 grid point reached only by rounding: the exact value lies below it
    let g = 1.0f32;
    let c = -(f32::EPSILON as f64) / 4.0 - 1e-30;
    assert_eq!(add_chop(g, c), f32::from_bits(1.0f32.to_bits() - 1));
    assert_eq!(add_chop(g, 0.0), 1.0);
    assert_eq!((trunc_prod(10.0, 0.7), ti(10.0 * 0.7)), (6, 7), "0.7 is below 7/10 in f64; the product rounds up to 7");
    assert_eq!(trunc_prod(100.0, 1.02), 102 - (100.0f64 * 1.02 < 102.0) as i64);
}

#[test]
fn filters_take_one_hand_computed_step() {
    // Theta mode 0: x = in − 14·out; p = x / (2^(c/25) + 3); w = res/255·vel; vel = p + w; out += vel
    let mut f = Flt { out: 1.0, vel: 0.5, prev: 0.0 };
    filter_a(&mut f, 0, 2.0, 10.0, 25.0, 1.0);
    let v = (10.0 - 14.0) / (2.0 + 3.0) + 2.0 / 255.0 * 0.5;
    assert_eq!((f.vel, f.out), (f32t(v), f32t(v + 1.0)));
    // Theta mode 4: differentiator before the loop, output stored mid-way
    let mut f = Flt { out: 1.0, vel: 0.5, prev: 4.0 };
    filter_a(&mut f, 4, 2.0, 10.0, 1.0, 1.0);
    let x = -((6.0 + 1.0) * 2.0);
    let v = x / (2.0 + -0.6) + 0.5 / 2.0;
    assert_eq!((f.vel, f.out, f.prev), (f32t(v), f32t(v + 7.0), 10.0));
    // Pure mode 5: differentiator, then the velocity added twice
    let mut f = Flt { out: 1.0, vel: 0.5, prev: 4.0 };
    filter_b(&mut f, 5, 2.0, 10.0, 1.0, 1.0);
    let s = (6.0 - 2.0) / (2.0 + -0.6) + 0.25;
    assert_eq!((f.vel, f.out), (f32t(s), f32t(f32t(s) as f64 + f32t(s + 1.0) as f64)));
}

#[test]
fn records_parse_and_every_kind_runs() {
    for (bytes, k) in [
        (phrase(false, 4, 300), kind::PHRASE),
        (phrase(true, 4, 300), kind::PHRASE),
        (pad(500), kind::PAD),
        (chirp(false), kind::CHIRP),
        (chirp(true), kind::CHIRP),
        (stack(500, true), kind::STACK),
        (mixr(), kind::MIX),
        (burst(), kind::BURST),
    ] {
        let r = Rec::parse(&bytes, k).unwrap_or_else(|e| panic!("kind {k}: {e:?}"));
        let y = run(&r, r.frames as usize + 50);
        assert!(y.iter().any(|&v| v != 0), "kind {k} is silent");
        assert!(y[r.frames as usize..].iter().all(|&v| v == 0), "kind {k} sounds past its frames");
        // deterministic from the entry state
        assert_eq!(y, run(&r, r.frames as usize + 50));
    }
}

#[test]
fn bad_records_are_errors() {
    let good = phrase(false, 4, 300);
    let bad = |f: &dyn Fn(&mut Vec<u8>)| {
        let mut b = good.clone();
        f(&mut b);
        Rec::parse(&b, kind::PHRASE).is_err()
    };
    assert!(Rec::parse(&good, kind::PAD).is_err(), "wrong kind");
    assert!(bad(&|b| b[0] = b'G'), "magic");
    assert!(bad(&|b| b[2] = 1), "version 1");
    assert!(bad(&|b| b.push(0)), "long");
    assert!(bad(&|b| {
        b.pop();
    }), "short");
    assert!(bad(&|b| b[4] |= 4), "unknown flag");
    assert!(bad(&|b| b[9..13].copy_from_slice(&65_537u32.to_le_bytes())), "frames");
    assert!(bad(&|b| b[13..17].copy_from_slice(&0.5f32.to_bits().to_le_bytes())), "rate below 1 Hz");
    assert!(bad(&|b| b[13..17].copy_from_slice(&f32::INFINITY.to_bits().to_le_bytes())), "rate");
    assert!(bad(&|b| b[17..19].copy_from_slice(&[9, 9])), "mode / integrator");
    let res = 17 + 3 + 3 + 1 + 4 + 2 + 4;
    assert!(bad(&|b| b[res..res + 4].copy_from_slice(&f32::NAN.to_bits().to_le_bytes())), "non-finite");
    assert!(bad(&|b| b[res + 44 + 20] = 101), "gate above 100 %");
    // a Theta record may not name Pure's cosine
    assert!(bad(&|b| b[20] = tab::COS));
    // comb bounds
    let comb = |d: &[u32], pre: u8| -> bool {
        let mut b = stack(500, false);
        b[4] |= 2;
        let mut w = W(b);
        w.f32(0.2).u8(0).u8(pre).u8(d.len() as u8 - pre);
        for &x in d {
            w.u32(x);
        }
        Rec::parse(&w.0, kind::STACK).is_ok()
    };
    assert!(comb(&[7, 5], 0));
    assert!(!comb(&[70_000], 0), "delay");
    assert!(!comb(&[0], 0), "zero delay");
    assert!(!comb(&vec![1; 129], 0), "passes");
    assert!(!comb(&vec![65_536; 17], 0), "sum past 2^20");
    assert!(!comb(&[5], 1), "no main pass");
}

#[test]
fn the_comb_stage_is_the_originals_in_place_comb_without_the_fold() {
    let bytes = stack(500, true);
    let r = Rec::parse(&bytes, kind::STACK).unwrap();
    let c = r.comb.unwrap();
    assert_eq!((c.pre, c.passes(), r.lines()), (1, 3, 23));
    let mut aux = vec![0.0f32; AUX_LEN];
    r.aux(&mut aux);
    let mut g = r.entry();
    let x: Vec<f32> = (0..r.frames).map(|_| r.step(&mut g, &aux, 1.0)).collect();
    // offline: every pass in place over the buffer, ascending
    let mut buf = x.clone();
    for k in 0..c.passes() {
        let d = c.delay(k) as usize;
        for i in 0..buf.len() - d {
            buf[i + d] = f32t(buf[i] as f64 * c.gain as f64 + buf[i + d] as f64);
        }
    }
    let mut lines = vec![0.0f32; r.lines()];
    let mut run = CombRun { lines: &mut lines, pos: 0 };
    let live: Vec<f32> = x.iter().map(|&v| run.step(&c, v)).collect();
    assert_eq!(live, buf);
    run.clear();
    assert_eq!(run.step(&c, 1.0), 1.0);
}

#[test]
fn a_stack_runs_frame_by_frame_what_the_original_ran_partial_by_partial() {
    let bytes = stack(300, false);
    let r = Rec::parse(&bytes, kind::STACK).unwrap();
    let Body::Stack(s) = r.body else { unreachable!() };
    let mut aux = vec![0.0f32; AUX_LEN];
    r.aux(&mut aux);
    let sine = table(true, tab::SINE).unwrap();
    // partial-major, as the original
    let mut buf = vec![0.0f32; r.frames as usize];
    for t in s.stacks.iter().flatten() {
        let mut phase = t.phase0;
        for &n in t.partials {
            if t.lfo {
                let rate = mul_chop(n as f32, t.rate_mul);
                let (mut ph, mut lfo) = (0.0f32, vec![]);
                for i in 0..t.fill {
                    if i < r.frames {
                        lfo.push(f32t(rd(sine, ti(ph as f64)) * 0.0078125 * t.depth as f64 + t.depth as f64));
                    }
                    ph = f32t(rate as f64 + ph as f64);
                }
                let mut phase = ph;
                for pos in 0..r.frames as usize {
                    let c = f32t((1.0 + lfo[pos] as f64) / t.lfo_div as f64);
                    let x = (c as f64 + t.add as f64) * (n as f64 / t.div as f64 + 1.0) + phase as f64;
                    phase = f32t(x);
                    buf[pos] = f32t(table(true, t.tab).unwrap()[(ti(x) & 0x3ff) as usize] as f64 * t.gain as f64 + buf[pos] as f64);
                }
                continue;
            }
            let mut f = Flt::default();
            let mut gain = t.gain;
            if !t.carry {
                phase = 0.0;
            }
            for pos in 0..r.frames {
                if let Some((ramp, to)) = t.ramp {
                    if (gain as f64) < to {
                        gain = add_chop(gain, ramp);
                    }
                }
                let x = f32t(aux[(ti(phase as f64) & 0x3ff) as usize] as f64 * gain as f64);
                filter_b(&mut f, 0, t.res, x, t.cutoff, 1.0);
                phase = stack_phase(t, sine, n as f64, (n as f64 / t.vib_n as f64 + 1.0) * t.vib_mul as f64, pos, phase);
                buf[pos as usize] = f32t(buf[pos as usize] as f64 + f.out as f64);
            }
        }
    }
    let mut g = r.entry();
    let live: Vec<f32> = (0..r.frames).map(|_| r.step(&mut g, &aux, 1.0)).collect();
    assert_eq!(live, buf);
}

#[test]
fn the_formula_rebuilds_its_cycle() {
    let bytes = stack(10, false);
    let r = Rec::parse(&bytes, kind::STACK).unwrap();
    let mut t = vec![9.0f32; AUX_LEN];
    r.aux(&mut t);
    let want = |i: f64| libm::floor(-1.5 + 100.0 * libm::cos(2.0 * core::f64::consts::PI * 6.0 * i / 1008.0 - 1.0) + 5.0 * libm::cos(2.0 * core::f64::consts::PI * 12.0 * i / 1008.0 + 0.5) + 0.5) as f32;
    assert_eq!((t[0], t[17]), (want(0.0), want(17.0)));
    assert_eq!((t[1008], t[1009], t[1010], t[1023]), (-128.0, -128.0, 0.0, 0.0));
}

#[test]
fn a_phrase_body_is_155_bytes() {
    assert_eq!(phrase(false, 4, 300).len(), 17 + 155);
}

/// A run over owned pool stand-ins.
fn with_run<R>(bytes: &[u8], kind: u8, f: impl FnOnce(&mut RecRun) -> R) -> R {
    let r = Rec::parse(bytes, kind).unwrap();
    let mut aux = vec![0.0f32; AUX_LEN];
    r.aux(&mut aux);
    let (s, l) = run_need(&r);
    let (mut snaps, mut lines) = (vec![Gen::default(); s], vec![0.0f32; l]);
    let mut run = RecRun::new(r, &aux, &mut snaps, &mut lines);
    f(&mut run)
}

/// The XM frames of a record from frame 0 at pitch `p` (call frame = XM frame + skip), output scale.
fn xm_frames(bytes: &[u8], kind: u8, n: usize, p: f64) -> Vec<f32> {
    let r = Rec::parse(bytes, kind).unwrap();
    let all = run_at(&r, r.frames as usize, p);
    (0..n)
        .map(|i| {
            let c = i as i64 + r.skip as i64;
            if (0..r.frames as i64).contains(&c) { r.value(all[c as usize]) } else { 0.0 }
        })
        .collect()
}

#[test]
fn a_run_plays_the_frames_from_the_xm_window_unrounded() {
    let bytes = phrase(false, 4, 1500);
    let want = xm_frames(&bytes, kind::PHRASE, 6100, 1.0);
    let r = Rec::parse(&bytes, kind::PHRASE).unwrap();
    let bytes8 = run(&r, 6100);
    with_run(&bytes, kind::PHRASE, |run| {
        assert_eq!(run.start(0, false, 1.0), 0, "pitch 1: the cache, nothing replayed at the note-on");
        let got: Vec<f32> = (0..6100).map(|_| run.next(1.0)).collect();
        assert_eq!(got, want);
        // the original's 8-bit store of each value is its byte; the run does not round
        assert!(got.iter().zip(&bytes8[3..]).all(|(&v, &b)| r.byte(v * 128.0) == b));
        assert!(got.iter().any(|&v| v * 128.0 != (v * 128.0).trunc()));
        assert_eq!(run.snapshots(), 6, "a snapshot every 1024 call frames");
        run.reset();
        assert_eq!(run.snapshots(), 0, "a reset clears the watermark");
    });
}

#[test]
fn values_clamp_to_the_8_bit_range_unrounded() {
    let pb = pad(10);
    let r = Rec::parse(&pb, kind::PAD).unwrap();
    assert_eq!((r.value(300.0), r.value(-300.0), r.value(1.5)), (127.0 / 128.0, -1.0, 1.5 / 128.0));
}

#[test]
fn a_seek_equals_the_run_from_frame_0_at_one_pitch() {
    let bytes = phrase(true, 4, 1500);
    for p in [1.0, 1.5] {
        let want = xm_frames(&bytes, kind::PHRASE, 6000, p);
        for start in (0..6000).step_by(1000).chain([1023 - 3, 1024 - 3, 5990]) {
            with_run(&bytes, kind::PHRASE, |run| {
                run.start(start as i64, false, p);
                let got: Vec<f32> = (0..50).map(|_| run.next(p)).collect();
                let n = 50.min(6000 - start);
                assert_eq!(&got[..n], &want[start..start + n], "from {start} at {p}");
            });
        }
    }
}

#[test]
fn a_ping_pong_turn_plays_the_forward_frames_reversed() {
    // design D13: forward 0..3700, then backward from 3699 to 0 (the turn on the written blocks, the lower blocks
    // filled ahead), at pitch 1.5: exactly the forward values reversed, a few steps per frame at most
    let bytes = phrase(false, 4, 1500);
    let p = 1.5;
    let want = xm_frames(&bytes, kind::PHRASE, 3700, p);
    with_run(&bytes, kind::PHRASE, |run| {
        run.start(0, false, p);
        let fwd: Vec<f32> = (0..3700).map(|_| run.next(p)).collect();
        assert_eq!(fwd, want);
        let skip = run.rec.skip as i64;
        assert_eq!(run.start(3699, true, p), 0, "the turn replays nothing");
        let mut worst = 0;
        let back: Vec<f32> = (0..3700)
            .map(|_| {
                let s = run.steps;
                let v = run.next(p);
                worst = worst.max(run.steps - s);
                v
            })
            .collect();
        let mut rev = want.clone();
        rev.reverse();
        assert_eq!(back[..3700 - skip as usize], rev[..3700 - skip as usize]);
        assert!(worst <= 3, "at most {worst} steps per frame");
        // and forward again from the loop start: the run from frame 0's values
        run.start(500, false, p);
        let again: Vec<f32> = (0..300).map(|_| run.next(p)).collect();
        assert_eq!(again, want[500..800]);
    });
}

#[test]
fn a_backward_start_without_a_forward_pass_reverses_the_run() {
    let bytes = phrase(false, 4, 1500);
    let want = xm_frames(&bytes, kind::PHRASE, 4000, 1.0);
    with_run(&bytes, kind::PHRASE, |run| {
        run.start(3500, true, 1.0);
        let got: Vec<f32> = (0..400).map(|_| run.next(1.0)).collect();
        let mut rev = want[3101..=3500].to_vec();
        rev.reverse();
        assert_eq!(got, rev);
    });
}

#[test]
fn the_pitch_scales_the_oscillators_and_keeps_the_timing() {
    // the chirp: twice the phase steps, twice the zero crossings; the gain decay is the same
    let cb = chirp(false);
    let r = Rec::parse(&cb, kind::CHIRP).unwrap();
    let cross = |y: &[f32]| y.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count() as f64;
    let (a, b) = (run_at(&r, 3000, 1.0), run_at(&r, 3000, 2.0));
    let ratio = cross(&b) / cross(&a);
    assert!((1.8..2.2).contains(&ratio), "{ratio}");
    let peak = |y: &[f32]| y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!((peak(&a[2000..]) - peak(&b[2000..])).abs() <= 1.0 + 0.05 * peak(&a[2000..]));
    // the phrase: the gates close at the same frames at every pitch (silence after the 60 % gate of step 1 holds
    // long enough that the filter rings out the same way)
    let pb = phrase(false, 4, 1500);
    let r = Rec::parse(&pb, kind::PHRASE).unwrap();
    for p in [0.5, 1.0, 2.0] {
        let y = run_at(&r, 6000, p);
        let e = |s: usize| y[s..s + 100].iter().map(|v| v * v).sum::<f32>();
        assert!(e(800) > e(1400) * 10.0, "{p}: the gate of step 1 closes at 900");
        assert!(y[r.frames as usize - 10..].len() == 10);
    }
    // every kind: another pitch, other values, the same length
    for (bytes, k) in [(stack(500, true), kind::STACK), (mixr(), kind::MIX), (burst(), kind::BURST)] {
        let r = Rec::parse(&bytes, k).unwrap();
        let (a, b) = (run_at(&r, r.frames as usize + 10, 1.0), run_at(&r, r.frames as usize + 10, 1.26));
        assert_ne!(a, b, "kind {k}");
        assert!(b[r.frames as usize..].iter().all(|&v| v == 0.0));
    }
    // the pad (its test filter passes almost nothing): the partials' phases run r times as fast, the vibrato noise
    // the same
    let pb = pad(500);
    let r = Rec::parse(&pb, kind::PAD).unwrap();
    let phases = |p: f64| {
        let mut g = r.entry();
        (0..400).for_each(|_| {
            r.step(&mut g, &[], p);
        });
        g.parts
    };
    let (a, b) = (phases(1.0), phases(2.0));
    for k in 0..3 {
        assert_eq!(a[k].rng, b[k].rng);
        let ratio = (b[k].phase - 7.5 * k as f32) / (a[k].phase - 7.5 * k as f32);
        assert!((ratio - 2.0).abs() < 1e-3, "partial {k}: {ratio}");
    }
}

#[test]
fn comb_lines_keep_running_on_the_backward_byte_and_clear_otherwise() {
    let bytes = stack(500, true);
    with_run(&bytes, kind::STACK, |run| {
        let skip = run.rec.skip as i64;
        let first = |run: &mut RecRun, back: bool| {
            run.start(-skip + 100, back, 1.0);
            (0..300).map(|_| run.next(1.0)).collect::<Vec<f32>>()
        };
        run.start(0, false, 1.0);
        for _ in 0..(500 - skip) {
            run.next(1.0);
        }
        let kept = first(run, true);
        let fresh = first(run, false);
        assert_ne!(kept, fresh, "the re-entry carries the previous pass's tail");
        // a fresh trigger equals a fresh run's frames from that frame
        let r = Rec::parse(&bytes, kind::STACK).unwrap();
        let mut aux = vec![0.0f32; AUX_LEN];
        r.aux(&mut aux);
        let mut g = r.entry();
        for _ in 0..100 {
            r.step(&mut g, &aux, 1.0);
        }
        let mut lines = vec![0.0f32; r.lines()];
        let mut comb = CombRun { lines: &mut lines, pos: 0 };
        let want: Vec<f32> = (0..300).map(|_| r.value(r.frame(&mut g, &mut comb, &aux, 1.0))).collect();
        assert_eq!(fresh, want);
    });
}

#[test]
fn the_synthetic_phrases_move() {
    for b in [false, true] {
        let bytes = phrase(b, 4, 1500);
        let r = Rec::parse(&bytes, kind::PHRASE).unwrap();
        let y = run(&r, 6000);
        let d: std::collections::BTreeSet<i8> = y.iter().cloned().collect();
        assert!(d.len() > 40, "{b}: {} values", d.len());
        assert!(y.windows(2).filter(|w| w[0] != w[1]).count() > 3000, "{b}");
    }
}

#[test]
fn a_loop_re_entry_replays_once() {
    // another pitch than 1 (the live run; pitch 1 is the cache's)
    let bytes = stack(5000, true);
    with_run(&bytes, kind::STACK, |run| {
        let skip = run.rec.skip as i64;
        run.start(0, false, 1.5);
        let mut first = vec![];
        for _ in 0..3 {
            for _ in 0..1500 {
                run.next(1.5);
            }
            first.push(run.start(-skip + 2100, true, 1.5));
        }
        assert!(first[0] > 0 && first[1] == 0 && first[2] == 0, "{first:?}");
    });
}

#[test]
fn at_pitch_1_each_frame_is_computed_once() {
    // design D15: a forward pass, a backward pass and a re-entry, then a fresh note from 0: the generator steps once
    // per call frame reached, and every pass gives the run's values
    let bytes = phrase(false, 4, 1500);
    let want = xm_frames(&bytes, kind::PHRASE, 4000, 1.0);
    with_run(&bytes, kind::PHRASE, |run| {
        let skip = run.rec.skip as u64;
        run.start(0, false, 1.0);
        let fwd: Vec<f32> = (0..4000).map(|_| run.next(1.0)).collect();
        assert_eq!(fwd, want);
        assert_eq!(run.steps, 4000 + skip);
        run.start(3999, true, 1.0);
        let back: Vec<f32> = (0..2000).map(|_| run.next(1.0)).collect();
        assert!(back.iter().zip(want[2000..].iter().rev()).all(|(a, b)| a == b));
        run.start(1000, false, 1.0);
        let again: Vec<f32> = (0..3000).map(|_| run.next(1.0)).collect();
        assert_eq!(again, want[1000..]);
        assert_eq!(run.steps, 4000 + skip, "nothing computed twice");
        // a seek past the computed frames computes those between once
        run.start(5000, false, 1.0);
        run.next(1.0);
        assert_eq!(run.steps, 5001 + skip);
        // the comb record's comb runs live on the cached values: the same as a run without the cache
    });
    let cb = stack(500, true);
    let r = Rec::parse(&cb, kind::STACK).unwrap();
    assert!(r.comb.is_some());
    let want = xm_frames(&cb, kind::STACK, r.frames as usize, 1.0);
    with_run(&cb, kind::STACK, |run| {
        run.start(0, false, 1.0);
        let got: Vec<f32> = (0..want.len()).map(|_| run.next(1.0)).collect();
        assert_eq!(got, want);
    });
}

#[test]
fn the_tick_is_the_reference_rate_over_the_song_rate() {
    with_run(&pad(10), kind::PAD, |run| {
        run.set_rate(44_100.0);
        assert_eq!(run.tick, RATE as f64 / 44_100.0);
    });
}

#[test]
fn key_follow_scales_the_filters_time() {
    assert_eq!(Pitch::new(2.0, 0.0), Pitch { r: 2.0, s: 1.0 });
    assert_eq!(Pitch::new(2.0, 1.0), Pitch { r: 2.0, s: 2.0 });
    assert!((Pitch::new(4.0, 0.5).s - 2.0).abs() < 1e-12);
    // an impulse into each resonant filter: at s = 2 it rings twice as fast and dies in about half the frames
    let ring = |f: &dyn Fn(&mut Flt, f32, f64), s: f64| {
        let mut st = Flt::default();
        (0..4000).map(|i| {
            f(&mut st, if i == 0 { 100.0 } else { 0.0 }, s);
            st.out
        }).collect::<Vec<f32>>()
    };
    let cross = |y: &[f32]| y.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count() as f64;
    let last = |y: &[f32]| y.iter().rposition(|v| v.abs() > 0.5).unwrap_or(0) as f64;
    let theta = |f: &mut Flt, x: f32, s: f64| filter_a(f, 0, 250.0, x, 100.0, s);
    let pure = |f: &mut Flt, x: f32, s: f64| filter_b(f, 0, 1.01, x, 4.0, s);
    for (name, f) in [("theta", &theta as &dyn Fn(&mut Flt, f32, f64)), ("pure", &pure)] {
        let (a, b) = (ring(f, 1.0), ring(f, 2.0));
        let (ca, cb) = (cross(&a[..last(&b) as usize]), cross(&b[..last(&b) as usize]));
        assert!((1.7..2.3).contains(&(cb / ca)), "{name}: crossings {ca} → {cb}");
        assert!((0.35..0.65).contains(&(last(&b) / last(&a))), "{name}: rings {} → {}", last(&a), last(&b));
        // far up it stays stable
        assert!(ring(f, 8.0).iter().all(|v| v.is_finite() && v.abs() < 1e4), "{name}");
    }
}
