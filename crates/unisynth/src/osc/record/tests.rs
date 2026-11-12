use super::*;

/// A record writer for tests (the converter has its own, `synth-convert` `xmgen/poes.rs`).
#[derive(Default)]
pub(crate) struct W(pub Vec<u8>);

impl W {
    pub fn head(kind: u8, b: bool, comb: bool, skip: i32, frames: u32) -> W {
        let mut w = W(b"ER".to_vec());
        w.u8(VERSION).u8(kind).u8(b as u8 | (comb as u8) << 1).u32(skip as u32).u32(frames);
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

/// Runs a record from its entry state: the 8-bit frames (`byte` of each generator value, combs included).
pub(crate) fn run(r: &Rec, n: usize) -> Vec<i8> {
    let mut aux = vec![0.0f32; AUX_LEN];
    r.aux(&mut aux);
    let mut g = r.entry();
    let mut lines = vec![0.0f32; r.lines()];
    let mut comb = CombRun { lines: &mut lines, pos: 0 };
    (0..n).map(|_| r.frame(&mut g, &mut comb, &aux)).collect()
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
    filter_a(&mut f, 0, 2.0, 10.0, 25.0);
    let v = (10.0 - 14.0) / (2.0 + 3.0) + 2.0 / 255.0 * 0.5;
    assert_eq!((f.vel, f.out), (f32t(v), f32t(v + 1.0)));
    // Theta mode 4: differentiator before the loop, output stored mid-way
    let mut f = Flt { out: 1.0, vel: 0.5, prev: 4.0 };
    filter_a(&mut f, 4, 2.0, 10.0, 1.0);
    let x = -((6.0 + 1.0) * 2.0);
    let v = x / (2.0 + -0.6) + 0.5 / 2.0;
    assert_eq!((f.vel, f.out, f.prev), (f32t(v), f32t(v + 7.0), 10.0));
    // Pure mode 5: differentiator, then the velocity added twice
    let mut f = Flt { out: 1.0, vel: 0.5, prev: 4.0 };
    filter_b(&mut f, 5, 2.0, 10.0, 1.0);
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
    assert!(bad(&|b| b[2] = 2), "version");
    assert!(bad(&|b| b.push(0)), "long");
    assert!(bad(&|b| {
        b.pop();
    }), "short");
    assert!(bad(&|b| b[4] |= 4), "unknown flag");
    assert!(bad(&|b| b[9..13].copy_from_slice(&65_537u32.to_le_bytes())), "frames");
    assert!(bad(&|b| b[14..16].copy_from_slice(&[9, 9])), "mode / integrator");
    let res = 13 + 3 + 3 + 1 + 4 + 2 + 4;
    assert!(bad(&|b| b[res..res + 4].copy_from_slice(&f32::NAN.to_bits().to_le_bytes())), "non-finite");
    assert!(bad(&|b| b[res + 44 + 20] = 101), "gate above 100 %");
    // a Theta record may not name Pure's cosine
    assert!(bad(&|b| b[16] = tab::COS));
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
    let x: Vec<f32> = (0..r.frames).map(|_| r.step(&mut g, &aux)).collect();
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
                filter_b(&mut f, 0, t.res, x, t.cutoff);
                phase = stack_phase(t, sine, n as f64, (n as f64 / t.vib_n as f64 + 1.0) * t.vib_mul as f64, pos, phase);
                buf[pos as usize] = f32t(buf[pos as usize] as f64 + f.out as f64);
            }
        }
    }
    let mut g = r.entry();
    let live: Vec<f32> = (0..r.frames).map(|_| r.step(&mut g, &aux)).collect();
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
    assert_eq!(phrase(false, 4, 300).len(), 13 + 155);
}

/// A run over owned pool stand-ins.
fn with_run<R>(bytes: &[u8], kind: u8, f: impl FnOnce(&mut RecRun) -> R) -> R {
    let r = Rec::parse(bytes, kind).unwrap();
    let mut aux = vec![0.0f32; AUX_LEN];
    r.aux(&mut aux);
    let (s, b, l) = run_need(&r);
    let (mut snaps, mut buf, mut lines) = (vec![Gen::default(); s], vec![0i8; b], vec![0.0f32; l]);
    let mut run = RecRun::new(r, &aux, &mut snaps, &mut buf, &mut lines);
    f(&mut run)
}

/// The XM frames of a record from frame 0 (call frame = XM frame + skip), output scale.
fn xm_frames(bytes: &[u8], kind: u8, n: usize) -> Vec<f32> {
    let r = Rec::parse(bytes, kind).unwrap();
    let all = run(&r, r.frames as usize);
    (0..n)
        .map(|i| {
            let c = i as i64 + r.skip as i64;
            if (0..r.frames as i64).contains(&c) { all[c as usize] as f32 / 128.0 } else { 0.0 }
        })
        .collect()
}

#[test]
fn a_run_plays_the_frames_from_the_xm_window() {
    let bytes = phrase(false, 4, 1500);
    let want = xm_frames(&bytes, kind::PHRASE, 6100);
    with_run(&bytes, kind::PHRASE, |run| {
        assert_eq!(run.start(0, false), 3, "the window starts 3 frames into the call");
        let got: Vec<f32> = (0..6100).map(|_| run.next()).collect();
        assert_eq!(got, want);
        assert_eq!(run.snapshots(), 6, "a snapshot every 1024 call frames");
        run.reset();
        assert_eq!(run.snapshots(), 0, "a reset clears the watermark");
    });
}

#[test]
fn a_seek_equals_the_run_from_frame_0() {
    let bytes = phrase(true, 4, 1500);
    let want = xm_frames(&bytes, kind::PHRASE, 6000);
    for start in (0..6000).step_by(1000).chain([1023 - 3, 1024 - 3, 5990]) {
        with_run(&bytes, kind::PHRASE, |run| {
            run.start(start as i64, false);
            let got: Vec<f32> = (0..50).map(|_| run.next()).collect();
            let n = 50.min(6000 - start);
            assert_eq!(&got[..n], &want[start..start + n], "from {start}");
        });
    }
}

#[test]
fn a_backward_pass_is_the_forward_run_reversed_and_a_turn_replays_nothing() {
    for (bytes, k) in [(phrase(false, 4, 1500), kind::PHRASE), (pad(5000), kind::PAD)] {
        let n = 4990;
        let want = xm_frames(&bytes, k, n + 1);
        with_run(&bytes, k, |run| {
            run.start(0, false);
            for _ in 0..=n {
                run.next();
            }
            // the turn at the loop end: an off and an on at one frame, capacity 1, the same voice
            assert_eq!(run.start(n as i64, true), 0);
            let mut worst = 0;
            let got: Vec<f32> = (0..=n + 2)
                .map(|_| {
                    let s = run.steps;
                    let y = run.next();
                    worst = worst.max(run.steps - s);
                    y
                })
                .collect();
            let rev: Vec<f32> = (0..=n).rev().map(|i| want[i]).chain([want[0], want[0]]).collect();
            assert_eq!(got, rev, "kind {k}");
            assert!(worst <= 8, "kind {k}: {worst} steps in one frame");
            // turning forward again at frame 0 (the loop start): no replay either
            assert_eq!(run.start(0, false), 0);
            let fw: Vec<f32> = (0..3000).map(|_| run.next()).collect();
            assert_eq!(fw, want[..3000], "kind {k} forward after the turn");
        });
    }
}

#[test]
fn a_backward_note_on_without_a_forward_pass_replays_its_block() {
    let bytes = phrase(false, 4, 1500);
    let want = xm_frames(&bytes, kind::PHRASE, 4000);
    with_run(&bytes, kind::PHRASE, |run| {
        run.start(3500, true);
        let got: Vec<f32> = (0..=3500).map(|_| run.next()).collect();
        let rev: Vec<f32> = (0..=3500).rev().map(|i| want[i]).collect();
        assert_eq!(got, rev);
    });
}

#[test]
fn comb_lines_keep_running_on_the_backward_byte_and_clear_otherwise() {
    let bytes = stack(500, true);
    with_run(&bytes, kind::STACK, |run| {
        let skip = run.rec.skip as i64;
        let first = |run: &mut RecRun, back: bool| {
            run.start(-skip + 100, back);
            (0..300).map(|_| run.next()).collect::<Vec<f32>>()
        };
        run.start(0, false);
        for _ in 0..(500 - skip) {
            run.next();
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
            r.step(&mut g, &aux);
        }
        let mut lines = vec![0.0f32; r.lines()];
        let mut comb = CombRun { lines: &mut lines, pos: 0 };
        let want: Vec<f32> = (0..300).map(|_| r.frame(&mut g, &mut comb, &aux) as f32 / 128.0).collect();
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
    let bytes = stack(5000, true);
    with_run(&bytes, kind::STACK, |run| {
        let skip = run.rec.skip as i64;
        run.start(0, false);
        let mut first = vec![];
        for pass in 0..3 {
            for _ in 0..1500 {
                run.next();
            }
            let n = run.start(-skip + 2100, true);
            first.push(n);
            let _ = pass;
        }
        assert!(first[0] > 0 && first[1] == 0 && first[2] == 0, "{first:?}");
    });
}

#[test]
fn ping_pong_loops_stay_paced() {
    let bytes = pad(50_000);
    let mut s = 12345u32;
    let mut rnd = |n: u32| {
        s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (s >> 8) % n
    };
    for _ in 0..40 {
        let l = rnd(40_000) as i64;
        let e = l + 1 + rnd(9_000) as i64;
        with_run(&bytes, kind::PAD, |run| {
            run.start(0, false);
            for _ in 0..e {
                run.next();
            }
            let mut worst = (0, 0, 0);
            for pass in 0..6 {
                let (from, back) = if pass % 2 == 0 { (e, true) } else { (l, false) };
                let n0 = run.start(from, back);
                assert!(n0 <= 2, "turn {pass} at {from} (loop {l}..{e}): {n0} steps");
                for _ in 0..(e - l) {
                    let s0 = run.steps;
                    run.next();
                    if run.steps - s0 > worst.0 {
                        worst = (run.steps - s0, pass, from);
                    }
                }
            }
            assert!(worst.0 <= 8, "loop {l}..{e}: {worst:?}");
        });
    }
}
