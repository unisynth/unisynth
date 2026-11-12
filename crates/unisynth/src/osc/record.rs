//! Record engine types (change add-poespack-softsynth): the generators of two precalc-sample intros (Quad's Pure and
//! Theta, 1998) played from per-sample records. A record (design D3) is a sample-section entry the slot names by its
//! raw sample index; it holds the generator's parameters, its sequence and its entry state, so the frames come from
//! one deterministic recurrence from that state.
//!
//! Six kinds (design D1): the phrase voice (three table oscillators and noise through an integrator, a gate and a
//! resonant filter, sixteen steps with slides), the additive pad, the sine chirp, the partial stack, the sine mix and
//! the noise burst. Pure's records (`B` build) use a second table set, a second filter and exact x87 sums where the
//! original's decimal constants make a double rounding flip a store, and may carry a comb stage ([`Comb`], design D9).
//!
//! The original ran with the FPU rounding toward zero: each f32 store truncates ([`f32t`]), the rest is f64 here
//! (x87 80-bit there, design D5).
//!
//! # Layout (little-endian, version 1)
//!
//! Header: `"ER"`, `u8` version, `u8` kind (1–6 = osc type (11–21) / 2 − 4), `u8` flags (bit 0 build B, bit 1
//! comb), `i32` skip, `u32` frames. Then the kind's body ([`Phrase`], [`Pad`], [`Chirp`], [`Stack`], [`Mix`],
//! [`Burst`], each documented with its fields in order), then the comb block when flagged. The parse consumes every
//! byte: a short or long entry is an error.

use super::engine::f32t;
use synth_core::mix::LoadError;

pub const MAGIC: [u8; 2] = *b"ER";
pub const VERSION: u8 = 1;
/// Longest record (call frames).
pub const MAX_FRAMES: u32 = 65_536;
/// Most partials of a pad or of all stacks of a record together.
pub const MAX_PARTIALS: usize = 32;
pub const MAX_STACKS: usize = 4;
pub const MAX_STEPS: usize = 16;
pub const MAX_SEGMENTS: usize = 8;
pub const MAX_HARMONICS: usize = 16;
/// Comb bounds (design D9): passes per round, longest delay, all delays of a record together (floats).
pub const MAX_PASSES: usize = 128;
pub const MAX_DELAY: u32 = 65_536;
pub const MAX_LINES: usize = 1 << 20;
/// Floats of a record's own table ([`Rec::aux`]).
pub const AUX_LEN: usize = 1024;

pub mod kind {
    pub const PHRASE: u8 = 1;
    pub const PAD: u8 = 2;
    pub const CHIRP: u8 = 3;
    pub const STACK: u8 = 4;
    pub const MIX: u8 = 5;
    pub const BURST: u8 = 6;
}
const FLAG_B: u8 = 1;
const FLAG_COMB: u8 = 2;

/// Table ids: sine, cosine, falling saw, square (and, in a stack, 4 = the record's harmonic formula).
pub mod tab {
    pub const SINE: u8 = 0;
    pub const COS: u8 = 1;
    pub const SAW: u8 = 2;
    pub const SQUARE: u8 = 3;
    pub const FORMULA: u8 = 4;
}

// ------------------------------------------------------------------------------------------------ numerics

#[inline]
fn ti(x: f64) -> i64 {
    x as i64
}

/// `a·b` as `p + e` exactly (Dekker's product: no FMA, which `libm` runs in software).
#[inline]
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let split = |x: f64| {
        let c = 134_217_729.0 * x; // 2^27 + 1
        let h = c - (c - x);
        (h, x - h)
    };
    let p = a * b;
    let ((ah, al), (bh, bl)) = (split(a), split(b));
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

/// Exact `a·c` (f32 times an f64 constant) stored to f32 toward zero (an x87 `fmul qword` + `fstp dword`).
pub fn mul_chop(a: f32, c: f64) -> f32 {
    let (p, e) = two_prod(a as f64, c);
    chop(p, e)
}

/// Exact `a + c` stored to f32 toward zero.
pub fn add_chop(a: f32, c: f64) -> f32 {
    let s = a as f64 + c;
    let bb = s - a as f64;
    chop(s, (a as f64 - (s - bb)) + (c - bb))
}

/// `hi + lo` (`lo` below half an f64 ulp of `hi`) stored to f32 toward zero.
fn chop(hi: f64, lo: f64) -> f32 {
    if hi == 0.0 {
        return f32t(lo);
    }
    let r = f32t(hi);
    if r as f64 == hi && lo != 0.0 && (lo < 0.0) != (hi < 0.0) {
        f32::from_bits(r.to_bits() - 1)
    } else {
        r
    }
}

/// The integer part of the exact `a·c`.
pub fn trunc_prod(a: f32, c: f64) -> i64 {
    let (p, e) = two_prod(a as f64, c);
    let t = ti(p);
    if t as f64 == p && e != 0.0 && (e < 0.0) != (p < 0.0) && p != 0.0 {
        t - p.signum() as i64
    } else {
        t
    }
}

/// The original's random generator: a 32-bit LCG, output its bits 16–30.
#[inline]
pub fn lcg(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(0x13A_4E35).wrapping_add(1);
    (*s >> 16) & 0x7fff
}

// ------------------------------------------------------------------------------------------------ tables

use core::sync::atomic::{AtomicU8, Ordering};

const TN: usize = 1024;
/// Theta's set (`A`: sine over 3.1427, saw, square, each with its last entry 0) and Pure's (`B`: sine and cosine
/// over π, the full saw), the square shared.
static mut TABLES: [[f32; TN]; 6] = [[0.0; TN]; 6];
static STATE: AtomicU8 = AtomicU8::new(0);
const SIN_A: usize = 0;
const SAW_A: usize = 1;
const SQR: usize = 2;
const SIN_B: usize = 3;
const COS_B: usize = 4;
const SAW_B: usize = 5;

/// Builds the tables (idempotent, as `tables::init`).
pub fn init() {
    if STATE.load(Ordering::Acquire) == 2 {
        return;
    }
    if STATE.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire).is_ok() {
        let mut t = [[0.0f32; TN]; 6];
        for i in 0..TN {
            let a = 2.0 * i as f64 * 3.1427 * 0.0009765625;
            let b = 2.0 * i as f64 * core::f64::consts::PI * 0.0009765625;
            if i < TN - 1 {
                t[SIN_A][i] = f32t(libm::sin(a) * 127.0);
                t[SAW_A][i] = (0x80 - (i / 4) as i32) as f32;
            }
            t[SQR][i] = if i < 511 { 127.0 } else if i == 511 || i == 1023 { 0.0 } else { -128.0 };
            t[SIN_B][i] = f32t(libm::sin(b) * 127.0);
            t[COS_B][i] = f32t(libm::cos(b) * 127.0);
            t[SAW_B][i] = (0x80 - (i / 4) as i32) as f32;
        }
        // SAFETY: only the thread that won the 0 → 1 transition writes; readers wait for state 2.
        unsafe { *core::ptr::addr_of_mut!(TABLES) = t };
        STATE.store(2, Ordering::Release);
    } else {
        while STATE.load(Ordering::Acquire) != 2 {
            core::hint::spin_loop();
        }
    }
}

/// Table `id` of the set (`b`: Pure's); `None` for an id the set lacks (Theta has no cosine).
pub fn table(b: bool, id: u8) -> Option<&'static [f32; TN]> {
    let i = match (b, id) {
        (false, tab::SINE) => SIN_A,
        (false, tab::SAW) => SAW_A,
        (_, tab::SQUARE) => SQR,
        (true, tab::SINE) => SIN_B,
        (true, tab::COS) => COS_B,
        (true, tab::SAW) => SAW_B,
        _ => return None,
    };
    debug_assert_eq!(STATE.load(Ordering::Relaxed), 2, "record::init not called");
    // SAFETY: read-only after `init` published it.
    Some(unsafe { &(*core::ptr::addr_of!(TABLES))[i] })
}

#[inline]
fn rd(t: &[f32; TN], x: i64) -> f64 {
    t[(x & 0x3ff) as usize] as f64
}

// ------------------------------------------------------------------------------------------------ reader

struct Rd<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Rd<'a> {
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], LoadError> {
        let s = self.b.get(self.i..self.i.checked_add(n).ok_or(LoadError::BadChunk)?).ok_or(LoadError::BadChunk)?;
        self.i += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, LoadError> {
        Ok(self.bytes(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, LoadError> {
        let b = self.bytes(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Result<u32, LoadError> {
        let b = self.bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn f32(&mut self) -> Result<f32, LoadError> {
        let v = f32::from_bits(self.u32()?);
        if v.is_finite() { Ok(v) } else { Err(LoadError::BadChunk) }
    }
    fn f64(&mut self) -> Result<f64, LoadError> {
        let b = self.bytes(8)?;
        let v = f64::from_bits(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]));
        if v.is_finite() { Ok(v) } else { Err(LoadError::BadChunk) }
    }
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]])
}

fn ok(c: bool) -> Result<(), LoadError> {
    if c { Ok(()) } else { Err(LoadError::BadChunk) }
}

// ------------------------------------------------------------------------------------------------ records

/// The filter's state: output, velocity, previous input.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flt {
    pub out: f32,
    pub vel: f32,
    pub prev: f32,
}

/// Theta's filter (six modes: loop gain 14 or 2, with or without a differentiator; resonance from `2^(c/25)` or
/// `2^c`). Modes 1, 2, 4 and 5 keep the previous input.
fn filter_a(f: &mut Flt, mode: u8, res: f32, inp: f32, c: f32) {
    filter_a_den(f, mode, res, inp, c, den_a(mode, c))
}

/// Theta's resonance denominator at cutoff `c` (constant cutoffs compute it once).
fn den_a(mode: u8, c: f32) -> f64 {
    if mode < 3 { pow2(c as f64 / 25.0) + 3.0 } else { pow2(c as f64) + -0.6 }
}

/// Pure's resonance denominator at cutoff `c`.
fn den_b(c: f32) -> f64 {
    pow2(c as f64) + -0.6
}

#[inline]
fn pow2(x: f64) -> f64 {
    libm::pow(2.0, x)
}

fn filter_a_den(f: &mut Flt, mode: u8, res: f32, inp: f32, c: f32, den: f64) {
    let g = if mode < 3 { 14.0 } else { 2.0 };
    let (inp, c) = (inp as f64, c as f64);
    let x = match mode {
        0 | 3 => inp - f.out as f64 * g,
        1 | 4 => {
            let t = f32t(inp - f.prev as f64) as f64;
            f.prev = inp as f32;
            let x = t + f.out as f64;
            f.out = f32t(x);
            -(x * g)
        }
        2 | 5 => {
            let t = f32t((inp - f.prev as f64) * c) as f64;
            f.prev = inp as f32;
            t - f.out as f64 * g
        }
        _ => return,
    };
    let x = if mode < 3 { x / den + res as f64 / 255.0 * f.vel as f64 } else { x / den + f.vel as f64 / res as f64 };
    f.vel = f32t(x);
    f.out = f32t(x + f.out as f64);
}

/// Pure's filter (modes 0, 2, 3, 5: loop gain 2, resonance `2^c − 0.6`; 3 and 5 add the velocity once more).
fn filter_b(f: &mut Flt, mode: u8, res: f32, inp: f32, c: f32) {
    filter_b_den(f, mode, res, inp, c, den_b(c))
}

fn filter_b_den(f: &mut Flt, mode: u8, res: f32, inp: f32, c: f32, den: f64) {
    let (inp, c) = (inp as f64, c as f64);
    let x = if mode == 2 || mode == 5 {
        let t = f32t((inp - f.prev as f64) * c) as f64;
        f.prev = inp as f32;
        t - f.out as f64 * 2.0
    } else {
        inp - f.out as f64 * 2.0
    };
    let s = x / den + f.vel as f64 / res as f64;
    f.vel = f32t(s);
    let o = f32t(s + f.out as f64);
    f.out = if mode == 3 || mode == 5 { f32t(f.vel as f64 + o as f64) } else { o };
}

/// Clips the 8-bit output in place (Theta: `[bias − 128, 127 − bias]`) and returns its integer part.
fn clip8(out: &mut f32, bias: u8) -> f32 {
    let (hi, lo) = ((0x7f - bias as i32) as f32, (bias as i32 - 0x80) as f32);
    if *out > hi {
        *out = hi;
    }
    if *out < lo {
        *out = lo;
    }
    ti(*out as f64) as f32
}

/// A low-frequency sine: `tab[phase]·depth·sign/128 + depth`, the phase stepping by `rate` from `phase0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lfo {
    pub on: bool,
    pub tab: u8,
    pub sign: i8,
    pub depth: f32,
    pub rate: f32,
    pub phase0: f32,
}

/// Kind 1. Body: `u8` mode, integrator (0 direct, 1 leaky, 2 held), clip bias, three oscillator tables, steps (1–16);
/// `u32` step length; `u16` cutoff maximum; `f32` integrator divisor (B; Theta's is 1.02), res, rise, slide, base,
/// noise gain, three ratios, three gains; 51 `u8` track bytes (17 notes, 17 gate %, 17 slide flags; entry 0 is
/// the previous step); LFO `u8` on, table, `i8` sign, `f32` depth, rate, start phase; entry state `f32` cutoff,
/// input, output, phase, previous input, velocity, `u32` LCG state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phrase<'a> {
    pub mode: u8,
    pub integrator: u8,
    pub bias: u8,
    pub waves: [u8; 3],
    pub steps: u8,
    pub step_len: u32,
    pub max_cutoff: f32,
    pub div: f64,
    pub res: f32,
    pub rise: f32,
    pub slide: f32,
    pub base: f32,
    pub noise: f32,
    pub ratios: [f32; 3],
    pub gains: [f32; 3],
    pub track: &'a [u8],
    pub lfo: Lfo,
    pub cutoff: f32,
    pub input: f32,
    pub flt: Flt,
    pub phase: f32,
    pub rng: u32,
}

/// One pad partial's entry state: phase, vibrato rate or LCG state, vibrato filter output and velocity.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadPart {
    pub phase: f32,
    pub rate: f32,
    pub rng: u32,
    pub out: f32,
    pub vel: f32,
}

/// Kind 2 (Theta's three pads as one form, design D1). Body: `u8` wave table, law (0 accumulated, 1 closed form),
/// vibrato (0 none, 1 sine, 2 filtered noise), post filter on, first-frame overflow, partials (1–20), noise shift;
/// `i16` noise scale; `u16` index multiplier (closed form); `f32` gain, div, base, mul, vibrato depth, vibrato cutoff,
/// vibrato res; `f64` cutoff rise; post filter `u8` mode, clip bias, `f32` cutoff, res, output, velocity, previous
/// input; per partial `f32` phase, `u32` rate bits (sine) or LCG state (noise), `f32` output, velocity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad<'a> {
    pub wave: u8,
    pub closed: bool,
    pub vibrato: u8,
    pub filter: bool,
    pub overflow: bool,
    pub partials: u8,
    pub noise_shift: u8,
    pub noise_scale: i16,
    pub index_mul: u16,
    pub gain: f32,
    pub div: f32,
    pub base: f32,
    pub mul: f32,
    pub depth: f32,
    pub vib_cut: f32,
    pub vib_res: f32,
    pub rise: f64,
    pub post_mode: u8,
    pub post_bias: u8,
    pub post_cut: f32,
    pub post_res: f32,
    pub post: Flt,
    parts: &'a [u8],
}

impl Pad<'_> {
    pub fn part(&self, k: usize) -> PadPart {
        let w = |j| u32_at(self.parts, 4 * k + j);
        PadPart { phase: f32::from_bits(w(0)), rate: f32::from_bits(w(1)), rng: w(1), out: f32::from_bits(w(2)), vel: f32::from_bits(w(3)) }
    }
}

/// Kind 3. Body: `f32` velocity, phase, gain; `f64` velocity step, gain step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chirp {
    pub vel: f32,
    pub phase: f32,
    pub gain: f32,
    pub vel_step: f64,
    pub gain_step: f64,
}

/// One stack of kind 4. Fields: `u8` form (0 filtered, 1 LFO), table (or 4 formula), partial count, the partial
/// numbers (`u8` each); `f32` gain. Filtered: `u8` carry, `u16` position divisor, `f32` cutoff, res, vibrato
/// divisor, vibrato n, vibrato mul, wrap limit, wrap step, start phase, `u8` ramp on, `f64` ramp, ramp end. LFO:
/// `u32` fill, `f32` depth, div, LFO div, add, `f64` rate multiplier. Formula (table 4): `u16` length (≤ 1022),
/// `f32` mean, `u8` harmonics (≤ 16), each `u16` number, `f32` amplitude, phase; two `i8` tail entries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StackT<'a> {
    pub lfo: bool,
    pub tab: u8,
    pub partials: &'a [u8],
    pub gain: f32,
    pub carry: bool,
    pub pos_div: u16,
    pub cutoff: f32,
    pub res: f32,
    pub vib_div: f32,
    pub vib_n: f32,
    pub vib_mul: f32,
    pub wrap_limit: f32,
    pub wrap_sub: f32,
    pub phase0: f32,
    pub ramp: Option<(f64, f64)>,
    pub fill: u32,
    pub depth: f32,
    pub div: f32,
    pub lfo_div: f32,
    pub add: f32,
    pub rate_mul: f64,
}

/// A stored single cycle as its mean and harmonics: entry `i < length` = `floor(dc + Σ a·cos(2π·h·i/length + φ) +
/// 0.5)`, then the two tail entries, then zeros.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Formula<'a> {
    pub length: u16,
    pub dc: f32,
    harm: &'a [u8],
    pub tail: [i8; 2],
}

impl Formula<'_> {
    pub fn build(&self, t: &mut [f32]) {
        let n = self.length as usize;
        for (i, v) in t.iter_mut().enumerate().take(TN) {
            *v = if i < n {
                let mut s = self.dc as f64;
                for k in 0..self.harm.len() / 10 {
                    let b = &self.harm[10 * k..];
                    let h = u16::from_le_bytes([b[0], b[1]]) as f64;
                    let a = f32::from_bits(u32::from_le_bytes([b[2], b[3], b[4], b[5]])) as f64;
                    let p = f32::from_bits(u32::from_le_bytes([b[6], b[7], b[8], b[9]])) as f64;
                    s += a * libm::cos(2.0 * core::f64::consts::PI * h * i as f64 / n as f64 + p);
                }
                libm::floor(s + 0.5) as f32
            } else if i < n + 2 {
                self.tail[i - n] as f32
            } else {
                0.0
            };
        }
    }
}

/// Kind 4. Body: `u8` stack count (1–4), the stacks ([`StackT`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stack<'a> {
    pub n: u8,
    pub stacks: [Option<StackT<'a>>; MAX_STACKS],
    pub formula: Option<Formula<'a>>,
}

/// Kind 5. Body: `f32` cutoff, res; entry state `f32` output, velocity, phase.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mix {
    pub cutoff: f32,
    pub res: f32,
    pub out: f32,
    pub vel: f32,
    pub phase: f32,
}

/// Kind 6. Body: `u32` noise seed; `f32` res, velocity, previous input; `u8` segments (1–8), each `f32` gain,
/// cutoff, `u32` last position (rising, below frames).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst<'a> {
    pub seed: u32,
    pub res: f32,
    pub vel: f32,
    pub prev: f32,
    segs: &'a [u8],
}

impl Burst<'_> {
    pub fn segments(&self) -> usize {
        self.segs.len() / 12
    }
    pub fn segment(&self, k: usize) -> (f32, f32, u32) {
        (f32::from_bits(u32_at(self.segs, 3 * k)), f32::from_bits(u32_at(self.segs, 3 * k + 1)), u32_at(self.segs, 3 * k + 2))
    }
}

/// The comb stage (design D9). Block: `f32` gain, `u8` clip bias, `u8` pre passes, main passes, then each pass's
/// `u32` delay (pre first). Pass k is a feedback comb `y[n] = x[n] + g·y[n − D]` over the previous pass's output.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Comb<'a> {
    pub gain: f32,
    pub bias: u8,
    pub pre: u8,
    delays: &'a [u8],
}

impl Comb<'_> {
    pub fn passes(&self) -> usize {
        self.delays.len() / 4
    }
    pub fn delay(&self, k: usize) -> u32 {
        u32_at(self.delays, k)
    }
    /// Floats of all delay lines.
    pub fn lines(&self) -> usize {
        (0..self.passes()).map(|k| self.delay(k) as usize).sum()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Body<'a> {
    Phrase(Phrase<'a>),
    Pad(Pad<'a>),
    Chirp(Chirp),
    Stack(Stack<'a>),
    Mix(Mix),
    Burst(Burst<'a>),
}

/// A parsed record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rec<'a> {
    pub kind: u8,
    /// Pure's build: table set B, Pure's filter, exact x87 sums.
    pub b: bool,
    /// The XM sample's offset into the generator's call: XM frame f is call frame f + skip.
    pub skip: i32,
    pub frames: u32,
    pub body: Body<'a>,
    pub comb: Option<Comb<'a>>,
}

/// The kind of a sample-section entry, if it starts like a record.
pub fn is_record(entry: &[u8]) -> bool {
    entry.len() >= 2 && entry[..2] == MAGIC
}

impl<'a> Rec<'a> {
    /// Parses and checks a record of `kind` (design D3, D9).
    pub fn parse(entry: &'a [u8], kind: u8) -> Result<Self, LoadError> {
        let r = &mut Rd { b: entry, i: 0 };
        ok(r.bytes(2)? == MAGIC && r.u8()? == VERSION && r.u8()? == kind)?;
        let flags = r.u8()?;
        ok(flags & !(FLAG_B | FLAG_COMB) == 0)?;
        let b = flags & FLAG_B != 0;
        let skip = r.u32()? as i32;
        let frames = r.u32()?;
        ok((1..=MAX_FRAMES).contains(&frames) && skip.unsigned_abs() <= MAX_FRAMES)?;
        init();
        let tab_ok = |id: u8| table(b, id).is_some();
        let mode_ok = |m: u8| if b { matches!(m, 0 | 2 | 3 | 5) } else { m < 6 };
        let body = match kind {
            kind::PHRASE => {
                let (mode, integrator, bias) = (r.u8()?, r.u8()?, r.u8()?);
                let waves = [r.u8()?, r.u8()?, r.u8()?];
                let steps = r.u8()?;
                let step_len = r.u32()?;
                let max_cutoff = r.u16()? as f32;
                let div = r.f32()?;
                let mut f = [0.0f32; 11];
                for v in f.iter_mut() {
                    *v = r.f32()?;
                }
                let track = r.bytes(51)?;
                let lfo = Lfo { on: r.u8()? != 0, tab: r.u8()?, sign: r.u8()? as i8, depth: r.f32()?, rate: r.f32()?, phase0: r.f32()? };
                let (cutoff, input, out, phase, prev, vel) = (r.f32()?, r.f32()?, r.f32()?, r.f32()?, r.f32()?, r.f32()?);
                let rng = r.u32()?;
                ok(mode_ok(mode) && integrator < 3 && waves.iter().all(|&w| tab_ok(w)) && (!lfo.on || tab_ok(lfo.tab)))?;
                ok((1..=MAX_STEPS as u8).contains(&steps) && step_len >= 1 && track[17..34].iter().all(|&g| g <= 100))?;
                ok(steps as u64 * step_len as u64 <= MAX_FRAMES as u64 && f[0] != 0.0 && (!b || div >= 0.0))?;
                let div = if b { div as f64 } else { 1.02 };
                Body::Phrase(Phrase {
                    mode, integrator, bias, waves, steps, step_len, max_cutoff, div,
                    res: f[0], rise: f[1], slide: f[2], base: f[3], noise: f[4],
                    ratios: [f[5], f[6], f[7]], gains: [f[8], f[9], f[10]], track, lfo,
                    cutoff, input, flt: Flt { out, vel, prev }, phase, rng,
                })
            }
            kind::PAD => {
                ok(!b)?;
                let (wave, law, vibrato, filter, overflow, partials, noise_shift) = (r.u8()?, r.u8()?, r.u8()?, r.u8()?, r.u8()?, r.u8()?, r.u8()?);
                let noise_scale = r.u16()? as i16;
                let index_mul = r.u16()?;
                let mut f = [0.0f32; 7];
                for v in f.iter_mut() {
                    *v = r.f32()?;
                }
                let rise = r.f64()?;
                let (post_mode, post_bias) = (r.u8()?, r.u8()?);
                let (post_cut, post_res, out, vel, prev) = (r.f32()?, r.f32()?, r.f32()?, r.f32()?, r.f32()?);
                ok(tab_ok(wave) && law < 2 && vibrato < 3 && (1..=20).contains(&partials) && noise_shift < 32)?;
                ok(mode_ok(post_mode) && f[1] != 0.0 && (vibrato != 2 || f[6] != 0.0) && (filter == 0 || post_res != 0.0))?;
                ok((law == 1) == (vibrato == 0))?;
                let parts = r.bytes(16 * partials as usize)?;
                let pad = Pad {
                    wave, closed: law == 1, vibrato, filter: filter != 0, overflow: overflow != 0, partials, noise_shift, noise_scale, index_mul,
                    gain: f[0], div: f[1], base: f[2], mul: f[3], depth: f[4], vib_cut: f[5], vib_res: f[6], rise,
                    post_mode, post_bias, post_cut, post_res, post: Flt { out, vel, prev }, parts,
                };
                for k in 0..partials as usize {
                    let p = pad.part(k);
                    ok(p.phase.is_finite() && p.out.is_finite() && p.vel.is_finite() && (vibrato != 1 || p.rate.is_finite()))?;
                }
                Body::Pad(pad)
            }
            kind::CHIRP => {
                let c = Chirp { vel: r.f32()?, phase: r.f32()?, gain: r.f32()?, vel_step: r.f64()?, gain_step: r.f64()? };
                Body::Chirp(c)
            }
            kind::STACK => {
                ok(b)?;
                let n = r.u8()?;
                ok((1..=MAX_STACKS as u8).contains(&n))?;
                let mut stacks = [None; MAX_STACKS];
                let mut formula = None;
                let mut total = 0;
                for s in stacks.iter_mut().take(n as usize) {
                    let (form, tb, np) = (r.u8()?, r.u8()?, r.u8()?);
                    let partials = r.bytes(np as usize)?;
                    total += np as usize;
                    ok(form < 2 && np >= 1 && total <= MAX_PARTIALS && partials.iter().all(|&p| p >= 1))?;
                    ok(tab_ok(tb) || (tb == tab::FORMULA && form == 0 && formula.is_none()))?;
                    let gain = r.f32()?;
                    let mut t = StackT {
                        lfo: form == 1, tab: tb, partials, gain, carry: false, pos_div: 1, cutoff: 0.0, res: 1.0,
                        vib_div: 1.0, vib_n: 1.0, vib_mul: 0.0, wrap_limit: 0.0, wrap_sub: 0.0, phase0: 0.0, ramp: None,
                        fill: 0, depth: 0.0, div: 1.0, lfo_div: 1.0, add: 0.0, rate_mul: 0.0,
                    };
                    if form == 0 {
                        t.carry = r.u8()? != 0;
                        t.pos_div = r.u16()?;
                        let mut f = [0.0f32; 8];
                        for v in f.iter_mut() {
                            *v = r.f32()?;
                        }
                        [t.cutoff, t.res, t.vib_div, t.vib_n, t.vib_mul, t.wrap_limit, t.wrap_sub, t.phase0] = f;
                        let on = r.u8()?;
                        let ramp = (r.f64()?, r.f64()?);
                        t.ramp = (on != 0).then_some(ramp);
                        ok(t.pos_div >= 1 && t.res != 0.0 && t.vib_div != 0.0 && t.vib_n != 0.0)?;
                    } else {
                        t.fill = r.u32()?;
                        [t.depth, t.div, t.lfo_div, t.add] = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
                        t.rate_mul = r.f64()?;
                        ok(t.div != 0.0 && t.lfo_div != 0.0 && t.fill >= frames && t.fill <= 1 << 20)?;
                    }
                    if tb == tab::FORMULA {
                        let length = r.u16()?;
                        let dc = r.f32()?;
                        let nh = r.u8()? as usize;
                        let harm = r.bytes(10 * nh)?;
                        let tail = [r.u8()? as i8, r.u8()? as i8];
                        ok((1..=TN as u16 - 2).contains(&length) && nh <= MAX_HARMONICS)?;
                        for k in 0..nh {
                            let a = f32::from_bits(u32::from_le_bytes([harm[10 * k + 2], harm[10 * k + 3], harm[10 * k + 4], harm[10 * k + 5]]));
                            let p = f32::from_bits(u32::from_le_bytes([harm[10 * k + 6], harm[10 * k + 7], harm[10 * k + 8], harm[10 * k + 9]]));
                            ok(a.is_finite() && p.is_finite())?;
                        }
                        formula = Some(Formula { length, dc, harm, tail });
                    }
                    *s = Some(t);
                }
                Body::Stack(Stack { n, stacks, formula })
            }
            kind::MIX => {
                ok(b)?;
                let m = Mix { cutoff: r.f32()?, res: r.f32()?, out: r.f32()?, vel: r.f32()?, phase: r.f32()? };
                ok(m.res != 0.0)?;
                Body::Mix(m)
            }
            kind::BURST => {
                ok(b)?;
                let (seed, res, vel, prev) = (r.u32()?, r.f32()?, r.f32()?, r.f32()?);
                let n = r.u8()? as usize;
                let segs = r.bytes(12 * n)?;
                let bu = Burst { seed, res, vel, prev, segs };
                ok((1..=MAX_SEGMENTS).contains(&n) && res != 0.0)?;
                let mut last = 0;
                for k in 0..n {
                    let (g, c, end) = bu.segment(k);
                    ok(g.is_finite() && c.is_finite() && end > last && end < frames)?;
                    last = end;
                }
                Body::Burst(bu)
            }
            _ => return Err(LoadError::BadChunk),
        };
        let comb = if flags & FLAG_COMB != 0 {
            ok(b)?;
            let gain = r.f32()?;
            let (bias, pre, main) = (r.u8()?, r.u8()?, r.u8()?);
            ok(pre as usize <= MAX_PASSES && main as usize <= MAX_PASSES && main >= 1 && bias < 128)?;
            let delays = r.bytes(4 * (pre as usize + main as usize))?;
            let c = Comb { gain, bias, pre, delays };
            let mut sum = 0usize;
            for k in 0..c.passes() {
                let d = c.delay(k);
                ok((1..=MAX_DELAY).contains(&d))?;
                sum = sum.checked_add(d as usize).ok_or(LoadError::BadChunk)?;
            }
            ok(sum <= MAX_LINES)?;
            Some(c)
        } else {
            None
        };
        ok(r.i == entry.len())?;
        Ok(Rec { kind, b, skip, frames, body, comb })
    }

    /// Floats of the comb's delay lines (0 without a comb).
    pub fn lines(&self) -> usize {
        self.comb.map_or(0, |c| c.lines())
    }

    /// Whether the record reads its own table ([`Rec::aux`]): a stack with a formula, the burst's noise.
    pub fn has_aux(&self) -> bool {
        matches!(self.body, Body::Stack(Stack { formula: Some(_), .. }) | Body::Burst(_))
    }

    /// Builds the record's own table ([`AUX_LEN`] floats, once per slot): the stack's formula cycle, or the burst's
    /// noise (entry j = the j-th LCG draw from the seed, `(r >> 7) − 128`).
    pub fn aux(&self, t: &mut [f32]) {
        match self.body {
            Body::Stack(Stack { formula: Some(f), .. }) => f.build(t),
            Body::Burst(b) => {
                let mut s = b.seed;
                for v in t.iter_mut().take(TN) {
                    *v = ((lcg(&mut s) >> 7) as i32 - 0x80) as f32;
                }
            }
            _ => {}
        }
    }

    /// The final 8-bit value of a generator value (the comb's bias for a comb record).
    pub fn byte(&self, v: f32) -> i8 {
        let bias = self.comb.map_or(0, |c| c.bias) as i64;
        ti(v as f64).clamp(bias - 0x80, 0x7f - bias) as i8
    }
}

// ------------------------------------------------------------------------------------------------ state

/// A partial's running state (pad and stack): phase, vibrato or LFO phase, LCG state, filter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part {
    pub phase: f32,
    pub aux: f32,
    pub rng: u32,
    pub flt: Flt,
    /// The partial's constant factor (computed at entry: the original computed it every frame, the same way).
    pub k: f64,
    /// An LFO partial's phase step.
    pub rate: f32,
}

/// The generator's running state before call frame `c` (fixed size: a snapshot copies it, design D4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gen {
    /// The next call frame.
    pub c: u32,
    /// Phrase: step (1-based), frame in step. Burst: segment.
    pub k: u32,
    pub i: u32,
    pub flt: Flt,
    pub phase: f32,
    pub pitch: f32,
    pub rate: f32,
    pub cut: f32,
    pub inp: f32,
    pub lph: f32,
    pub vel: f32,
    pub gain: f32,
    pub rng: u32,
    pub gains: [f32; MAX_STACKS],
    pub parts: [Part; MAX_PARTIALS],
    /// Phrase: the step's target pitch `2^(note/12)` and its gate frame.
    pub b: f64,
    pub thr: f64,
}

impl Gen {
    const ZERO: Gen = Gen {
        c: 0, k: 0, i: 0, flt: Flt { out: 0.0, vel: 0.0, prev: 0.0 }, phase: 0.0, pitch: 0.0, rate: 0.0, cut: 0.0, inp: 0.0,
        lph: 0.0, vel: 0.0, gain: 0.0, rng: 0, gains: [0.0; MAX_STACKS],
        parts: [Part { phase: 0.0, aux: 0.0, rng: 0, flt: Flt { out: 0.0, vel: 0.0, prev: 0.0 }, k: 0.0, rate: 0.0 }; MAX_PARTIALS],
        b: 0.0,
        thr: 0.0,
    };
}

impl Default for Gen {
    fn default() -> Self {
        Gen::ZERO
    }
}

/// Everything a generator reads besides its record: the formula table of a stack (else unused).
pub type Aux<'t> = &'t [f32];

impl Rec<'_> {
    /// The state before call frame 0. A stack replays each carried partial's phase over the frames (the phases do not
    /// depend on the signal), and each LFO partial's phase over its fill: the original ran its partials one after the
    /// other, this engine runs them frame by frame.
    pub fn entry(&self) -> Gen {
        let mut g = Gen::ZERO;
        match &self.body {
            Body::Phrase(p) => {
                g.k = 1;
                g.flt = p.flt;
                g.inp = p.input;
                g.cut = p.cutoff;
                g.phase = p.phase;
                g.rng = p.rng;
                g.lph = p.lfo.phase0;
                g.pitch = f32t(libm::exp2(p.track[p.steps as usize] as i8 as f64 / 12.0));
            }
            Body::Pad(p) => {
                for k in 0..p.partials as usize {
                    let q = p.part(k);
                    g.parts[k] = Part { phase: q.phase, aux: 0.0, rng: q.rng, flt: Flt { out: q.out, vel: q.vel, prev: 0.0 }, k: (k + 1) as f64 / p.div as f64 + 1.0, rate: q.rate };
                }
                g.flt = p.post;
                g.cut = p.post_cut;
            }
            Body::Chirp(c) => {
                g.vel = c.vel;
                g.phase = c.phase;
                g.gain = c.gain;
            }
            Body::Stack(s) => {
                let sine = table(true, tab::SINE).unwrap();
                let mut j = 0;
                for (si, t) in s.stacks.iter().flatten().enumerate() {
                    g.gains[si] = t.gain;
                    let mut phase = t.phase0;
                    for &n in t.partials {
                        let n = n as f64;
                        if t.lfo {
                            let rate = mul_chop(n as f32, t.rate_mul);
                            let mut ph = 0.0f32;
                            for _ in 0..t.fill {
                                ph = f32t(rate as f64 + ph as f64);
                            }
                            g.parts[j].phase = ph;
                            g.parts[j].rate = rate;
                            g.parts[j].k = n / t.div as f64 + 1.0;
                        } else {
                            g.parts[j].k = (n / t.vib_n as f64 + 1.0) * t.vib_mul as f64;
                            if !t.carry {
                                phase = 0.0;
                            }
                            g.parts[j].phase = phase;
                            for pos in 0..self.frames {
                                phase = stack_phase(t, sine, n, g.parts[j].k, pos, phase);
                            }
                        }
                        j += 1;
                    }
                }
            }
            Body::Mix(m) => {
                g.flt = Flt { out: m.out, vel: m.vel, prev: 0.0 };
                g.phase = m.phase;
                g.cut = m.cutoff;
            }
            Body::Burst(b) => {
                g.flt = Flt { out: 0.0, vel: b.vel, prev: b.prev };
            }
        }
        g
    }

    /// The generator value of call frame `g.c` (before the comb), and `g` moves on one frame. Past the record's
    /// frames, or past the generator's own end, it is 0 (the state then holds).
    pub fn step(&self, g: &mut Gen, aux: Aux) -> f32 {
        let c = g.c;
        if c >= self.frames {
            return 0.0;
        }
        g.c = c + 1;
        match &self.body {
            Body::Phrase(p) => self.phrase(p, g),
            Body::Pad(p) => pad(p, g, c),
            Body::Chirp(ch) => self.chirp(ch, g),
            Body::Stack(s) => stack(s, g, aux, c),
            Body::Mix(m) => mix(m, g, c, self.frames),
            Body::Burst(b) => burst(b, g, aux, c),
        }
    }

    /// The 8-bit frame at call frame `g.c` (0 past the record's frames), through the comb when the record has one;
    /// `g` and the comb move on one frame.
    pub fn frame(&self, g: &mut Gen, comb: &mut CombRun, aux: Aux) -> i8 {
        if g.c >= self.frames {
            return 0;
        }
        let v = self.step(g, aux);
        self.byte(match &self.comb {
            Some(c) => comb.step(c, v),
            None => v,
        })
    }

    fn phrase(&self, p: &Phrase, g: &mut Gen) -> f32 {
        let n = p.steps as u32;
        if g.k > n {
            return 0.0;
        }
        let k = g.k as usize;
        let t = p.track;
        let note = |j: usize| (if j == 0 { t[n as usize] } else { t[j] }) as i8 as f64;
        if g.i == 0 {
            g.b = libm::exp2(note(k) / 12.0);
            g.thr = t[17 + k] as f64 / 100.0 * p.step_len as f64;
            if t[17 + k - 1] < 100 {
                g.cut = p.base;
            }
            let a = libm::exp2(note(k - 1) / 12.0);
            let mut rate = f32t((a - g.b) * p.slide as f64);
            if rate < 0.0 {
                rate = f32t(rate as f64 * -1.0);
            }
            g.rate = rate;
            if t[34 + k] == 0 {
                g.pitch = f32t(g.b);
            }
        }
        let (b, thr) = (g.b, g.thr);
        g.cut = f32t(p.rise as f64 + g.cut as f64);
        let lv = if p.lfo.on {
            let tb = table(self.b, p.lfo.tab).unwrap();
            let d = p.lfo.depth as f64;
            let lv = f32t(rd(tb, ti(g.lph as f64)) * 0.0078125 * (d * p.lfo.sign as f64) + d);
            g.lph = f32t(p.lfo.rate as f64 + g.lph as f64);
            lv
        } else {
            0.0
        };
        let mut cf = f32t(lv as f64 + g.cut as f64);
        if cf > p.max_cutoff {
            cf = p.max_cutoff;
        }
        if cf < 0.0 {
            cf = 0.0;
        }
        if g.pitch as f64 > b {
            g.pitch = f32t(g.pitch as f64 - g.rate as f64);
        }
        if (g.pitch as f64) < b {
            g.pitch = f32t(g.rate as f64 + g.pitch as f64);
        }
        let m = if self.b { 1.0 } else { 2.0 };
        let mut acc = 0.0f32;
        for j in 0..3 {
            let w = rd(table(self.b, p.waves[j]).unwrap(), ti(p.ratios[j] as f64 * m * g.phase as f64)) * p.gains[j] as f64;
            acc = if j == 0 { f32t(w) } else { f32t(w + acc as f64) };
        }
        let rv = ((lcg(&mut g.rng) >> 7) as i32 - 0x80) as f64;
        acc = f32t(rv * p.noise as f64 + acc as f64);
        match p.integrator {
            0 => g.inp = acc,
            1 => {
                let d = f32t(acc as f64 - g.flt.prev as f64);
                g.flt.prev = acc;
                g.inp = f32t(g.inp as f64 / p.div + d as f64);
            }
            _ => {}
        }
        if g.i as f64 >= thr {
            g.inp = 0.0;
        }
        if self.b {
            filter_b(&mut g.flt, p.mode, p.res, g.inp, cf);
        } else {
            filter_a(&mut g.flt, p.mode, p.res, g.inp, cf);
        }
        g.phase = f32t(g.pitch as f64 + g.phase as f64);
        let y = if self.b { g.flt.out } else { clip8(&mut g.flt.out, p.bias) };
        g.i += 1;
        if g.i == p.step_len {
            if t[17 + k] < 100 {
                g.flt.out = 0.0;
                g.flt.vel = f32t(g.flt.vel as f64 * 0.5);
            }
            g.i = 0;
            g.k += 1;
        }
        y
    }

    fn chirp(&self, ch: &Chirp, g: &mut Gen) -> f32 {
        g.vel = if self.b { add_chop(g.vel, ch.vel_step) } else { f32t(g.vel as f64 + ch.vel_step) };
        let x = 1.0 / g.vel as f64 + g.phase as f64;
        g.phase = f32t(x);
        let o = f32t(rd(table(self.b, tab::SINE).unwrap(), ti(x) + 0x100) * g.gain as f64);
        if 0.0 < g.gain {
            g.gain = if self.b { add_chop(g.gain, ch.gain_step) } else { f32t(g.gain as f64 + ch.gain_step) };
        }
        ti(o as f64).clamp(-128, 127) as f32
    }
}

fn pad(p: &Pad, g: &mut Gen, e: u32) -> f32 {
    let w = table(false, p.wave).unwrap();
    let sine = table(false, tab::SINE).unwrap();
    let over = p.overflow && e == 0;
    let vib_den = if p.vibrato == 2 { den_a(3, p.vib_cut) } else { 0.0 };
    let mut acc = if over { p.post.out } else { 0.0 };
    let n = p.partials as usize;
    for k in 0..n {
        let s = &mut g.parts[k];
        let idx = if !p.closed {
            let lv = match p.vibrato {
                1 => {
                    let d = p.depth as f64;
                    let lv = f32t(rd(sine, ti(s.aux as f64)) * 0.0078125 * d + d);
                    s.aux = f32t(s.rate as f64 + s.aux as f64);
                    lv
                }
                2 => {
                    let inp = (((lcg(&mut s.rng) >> p.noise_shift) as i64) * p.noise_scale as i64) as f32;
                    filter_a_den(&mut s.flt, 3, p.vib_res, inp, p.vib_cut, vib_den);
                    s.flt.out
                }
                _ => 0.0,
            };
            let t = f32t((1.0 + lv as f64) / 1000.0);
            let x = s.k * (t as f64 + p.base as f64) * p.mul as f64 + s.phase as f64;
            s.phase = f32t(x);
            ti(x)
        } else {
            let t = f32t((k + 1) as f64 / p.div as f64);
            ti(e as f64 * (t as f64 + p.base as f64)) * p.index_mul as i64
        };
        if !over || k == n - 1 {
            acc = f32t(rd(w, idx) * p.gain as f64 + acc as f64);
        }
    }
    if p.filter {
        filter_a(&mut g.flt, p.post_mode, p.post_res, acc, g.cut);
        g.cut = f32t(g.cut as f64 + p.rise);
        clip8(&mut g.flt.out, 0)
    } else {
        let mut a = acc;
        clip8(&mut a, p.post_bias)
    }
}

/// A filtered stack partial's next phase (`n` its number, `pos` the frame).
/// `k` = `(n / vib_n + 1)·vib_mul`.
fn stack_phase(t: &StackT, sine: &[f32; TN], n: f64, k: f64, pos: u32, phase: f32) -> f32 {
    let i = (pos / (t.pos_div as u32 * n as u32)) as i64;
    stack_step(t, f32t(rd(sine, i) / t.vib_div as f64 + k), phase)
}

/// A filtered partial's phase after a step of `pitch`.
#[inline]
fn stack_step(t: &StackT, pitch: f32, phase: f32) -> f32 {
    let mut ph = f32t(pitch as f64 + phase as f64);
    if ph > t.wrap_limit {
        ph = f32t(ph as f64 + t.wrap_sub as f64);
    }
    ph
}

fn stack(s: &Stack, g: &mut Gen, aux: Aux, pos: u32) -> f32 {
    let sine = table(true, tab::SINE).unwrap();
    let mut acc = 0.0f32;
    let mut j = 0;
    for (si, t) in s.stacks.iter().flatten().enumerate() {
        let tb: &[f32] = if t.tab == tab::FORMULA { aux } else { &table(true, t.tab).unwrap()[..] };
        let tb = |x: i64| tb[(x & 0x3ff) as usize] as f64;
        if t.lfo {
            for _ in t.partials {
                let q = &mut g.parts[j];
                let d = t.depth as f64;
                let lv = f32t(rd(sine, ti(q.aux as f64)) * 0.0078125 * d + d);
                q.aux = f32t(q.rate as f64 + q.aux as f64);
                let c = f32t((1.0 + lv as f64) / t.lfo_div as f64);
                let x = (c as f64 + t.add as f64) * q.k + q.phase as f64;
                q.phase = f32t(x);
                acc = f32t(tb(ti(x)) * t.gain as f64 + acc as f64);
                j += 1;
            }
            continue;
        }
        if let Some((ramp, to)) = t.ramp {
            if (g.gains[si] as f64) < to {
                g.gains[si] = add_chop(g.gains[si], ramp);
            }
        }
        let gain = g.gains[si] as f64;
        let den = den_b(t.cutoff);
        for &n in t.partials {
            let q = &mut g.parts[j];
            let x = f32t(tb(ti(q.phase as f64)) * gain);
            filter_b_den(&mut q.flt, 0, t.res, x, t.cutoff, den);
            // the vibrato pitch holds while its table index does (`pos / (pos_div·n)`): cached in `aux`/`rng`
            let i = pos / (t.pos_div as u32 * n as u32);
            if i != q.rng || pos == 0 {
                q.rng = i;
                q.aux = f32t(rd(sine, i as i64) / t.vib_div as f64 + q.k);
            }
            q.phase = stack_step(t, q.aux, q.phase);
            acc = f32t(acc as f64 + q.flt.out as f64);
            j += 1;
        }
    }
    acc
}

/// The sine mix's reads: phase multiplier, gain, and whether the index is the exact product's integer part.
const MIXES: [(f64, f64, bool); 4] = [(1.02, 0.2, true), (0.98, 0.33, true), (4.0, 0.45, false), (7.0, 0.6, false)];

fn mix(m: &Mix, g: &mut Gen, c: u32, frames: u32) -> f32 {
    if c + 1 >= frames {
        return 0.0;
    }
    let sine = table(true, tab::SINE).unwrap();
    let mut a = rd(sine, ti(g.phase as f64)) as f32;
    for &(mul, gain, exact) in &MIXES {
        let idx = if exact { trunc_prod(g.phase, mul) } else { ti(g.phase as f64 * mul) };
        let v = sine[(idx & 0x3ff) as usize] as f64;
        let (p, e) = two_prod(v, gain);
        let s = p + a as f64;
        let bb = s - p;
        let t = (p - (s - bb)) + (a as f64 - bb);
        a = chop(s, t + e);
    }
    g.phase = f32t(32.0 + g.phase as f64);
    filter_b(&mut g.flt, 0, m.res, a, g.cut);
    if g.cut < 8.0 {
        g.cut = add_chop(g.cut, 0.0005);
    }
    f32t(g.flt.out as f64 * 0.5)
}

fn burst(b: &Burst, g: &mut Gen, aux: Aux, pos: u32) -> f32 {
    if pos == 0 {
        return 0.0;
    }
    let mut y = 0.0;
    // a segment's last position is also the next one's first: that frame runs both, the later one wins
    while (g.k as usize) < b.segments() {
        let (g0, cut, end) = b.segment(g.k as usize);
        let first = if g.k == 0 { 1 } else { b.segment(g.k as usize - 1).2 };
        if pos > end {
            g.k += 1;
            continue;
        }
        if pos == first {
            g.gain = g0;
        }
        g.gain = mul_chop(g.gain, 0.996);
        let v = aux[(pos & 0x3ff) as usize];
        filter_b(&mut g.flt, 2, b.res, f32t(v as f64 * g.gain as f64), cut);
        y = g.flt.out;
        if pos == end && (g.k as usize) + 1 < b.segments() {
            g.k += 1;
            continue;
        }
        break;
    }
    y
}


// ------------------------------------------------------------------------------------------------ comb

/// The comb stage's running state over its delay lines (pool floats, [`Comb::lines`] of them): per pass a ring
/// of its delay.
pub struct CombRun<'p> {
    pub lines: &'p mut [f32],
    pub pos: u32,
}

impl CombRun<'_> {
    pub fn clear(&mut self) {
        self.lines.iter_mut().for_each(|v| *v = 0.0);
        self.pos = 0;
    }

    /// One frame through every pass in order: `y = f32(x + g·y[−D])`.
    pub fn step(&mut self, c: &Comb, x: f32) -> f32 {
        let g = c.gain as f64;
        let mut x = x;
        let mut base = 0;
        for k in 0..c.passes() {
            let d = c.delay(k) as usize;
            let line = &mut self.lines[base..base + d];
            let i = self.pos as usize % d;
            let y = f32t(line[i] as f64 * g + x as f64);
            line[i] = y;
            x = y;
            base += d;
        }
        self.pos = self.pos.wrapping_add(1);
        x
    }
}

// ------------------------------------------------------------------------------------------------ the ring

/// Snapshot interval and count (design D4): 64 × 1024 call frames cover [`MAX_FRAMES`].
pub const S: usize = 1024;
pub const SNAPS: usize = 64;

/// A record slot's per-voice state (design D4), from the pool: the record, its own table, the entry state, the running
/// state, the snapshots, two blocks of 8-bit frames and the comb lines. A note-on does not touch the snapshots: they
/// hold the one deterministic run from the entry state, valid up to the watermark, which only [`RecRun::reset`]
/// clears.
pub struct RecRun<'a> {
    pub rec: Rec<'a>,
    aux: &'a [f32],
    entry: Gen,
    cur: Gen,
    snaps: &'a mut [Gen],
    /// The highest valid snapshot (−1: none).
    mark: i32,
    buf: &'a mut [i8],
    /// Per block buffer: the block it holds (−1 none) and its valid frames `lo..hi` (offsets in the block).
    tag: [i32; 2],
    lo: [u32; 2],
    hi: [u32; 2],
    /// Backward: the block being filled ahead (the other buffer), its state and next offset.
    fill: Option<(i32, Gen, u32)>,
    comb: CombRun<'a>,
    /// The next call frame, the direction, and whether forward frames come from the running state (else from a block).
    c: i64,
    back: bool,
    live: bool,
    /// Generator steps taken so far (tests, the budget measurement).
    pub steps: u64,
    /// The state at the last forward note-on's frame off the snapshot grid (a loop's start): its later re-entries
    /// replay nothing.
    anchor: Option<Gen>,
}

/// Replay bursts across all runs (the budget measurement, design D4; `probe` builds only): per record kind, the
/// most steps one note-on took, the most one frame took, the note-ons that replayed and their steps.
#[cfg(feature = "probe")]
pub mod stats {
    use core::sync::atomic::{AtomicU64, Ordering::Relaxed};
    pub static START_MAX: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
    pub static FRAME_MAX: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
    pub static BURSTS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
    pub static BURST_STEPS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
    pub static STARTS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
    pub(super) fn start(kind: u8, n: u64) {
        let k = kind as usize;
        START_MAX[k].fetch_max(n, Relaxed);
        STARTS[k].fetch_add(1, Relaxed);
        if n > 0 {
            BURSTS[k].fetch_add(1, Relaxed);
            BURST_STEPS[k].fetch_add(n, Relaxed);
        }
    }
    pub(super) fn frame(kind: u8, n: u64) {
        FRAME_MAX[kind as usize].fetch_max(n, Relaxed);
    }
}

/// Pool sizes of one record slot of one voice: snapshots, block bytes, comb floats.
pub fn run_need(r: &Rec) -> (usize, usize, usize) {
    (SNAPS, if r.comb.is_some() { 0 } else { 2 * S }, r.lines())
}

impl<'a> RecRun<'a> {
    /// `aux` is the slot's own table ([`Rec::aux`], built once per slot), `snaps`/`buf`/`lines` this voice's pool
    /// slices ([`run_need`]).
    pub fn new(rec: Rec<'a>, aux: &'a [f32], snaps: &'a mut [Gen], buf: &'a mut [i8], lines: &'a mut [f32]) -> Self {
        let entry = rec.entry();
        let mut r = RecRun {
            rec, aux, entry, cur: entry, snaps, mark: -1, buf, tag: [-1; 2], lo: [0; 2], hi: [0; 2], fill: None,
            comb: CombRun { lines, pos: 0 }, c: 0, back: false, live: true, steps: 0, anchor: None,
        };
        r.reset();
        r
    }

    /// A fresh load (`UInstrument::reset`): no snapshot, no block, empty comb lines, frame 0.
    pub fn reset(&mut self) {
        self.mark = -1;
        self.anchor = None;
        self.tag = [-1; 2];
        self.fill = None;
        self.comb.clear();
        self.cur = self.entry;
        self.c = self.rec.skip as i64;
        self.back = false;
        self.live = true;
    }

    /// The valid snapshots (watermark + 1).
    pub fn snapshots(&self) -> usize {
        (self.mark + 1) as usize
    }

    fn blk(c: i64) -> (i32, usize, u32) {
        let b = (c / S as i64) as i32;
        (b, (b & 1) as usize, (c % S as i64) as u32)
    }

    fn buffered(&self, c: i64) -> bool {
        let (b, k, o) = Self::blk(c);
        self.tag[k] == b && (self.lo[k]..self.hi[k]).contains(&o)
    }

    /// The generator's state at call frame `c` (0 ≤ c ≤ frames): from the nearest valid snapshot at or below it (or the
    /// entry state), stepped forward, writing the snapshots it passes. Returns the steps taken.
    fn state_at(&mut self, c: i64, mut g: Gen) -> (Gen, usize) {
        let want = (c / S as i64) as i32;
        let s = want.min(self.mark);
        if g.c as i64 > c || (s >= 0 && (g.c as i64) < s as i64 * S as i64) {
            g = if s >= 0 { self.snaps[s as usize] } else { self.entry };
        }
        if let Some(a) = self.anchor {
            if (a.c as i64) <= c && a.c > g.c {
                g = a;
            }
        }
        let mut n = 0;
        while (g.c as i64) < c {
            self.snap(&g);
            self.rec.step(&mut g, self.aux);
            n += 1;
        }
        self.steps += n as u64;
        self.snap(&g);
        (g, n)
    }

    #[inline]
    fn snap(&mut self, g: &Gen) {
        let c = g.c as usize;
        if c % S == 0 && c < self.rec.frames as usize && (c / S) as i32 > self.mark {
            self.snaps[c / S] = *g;
            self.mark = (c / S) as i32;
        }
    }

    /// Fills block `b` into its buffer from a state at or before its start (a fallback burst, or a paced fill's rest).
    fn fill_block(&mut self, b: i32) -> usize {
        let (g, n) = self.state_at(b as i64 * S as i64, self.entry);
        let mut f = (b, g, 0);
        n + self.fill_steps(&mut f, S as u32)
    }

    /// Up to `n` steps of a fill; marks the block valid as it goes.
    fn fill_steps(&mut self, f: &mut (i32, Gen, u32), n: u32) -> usize {
        let (b, ref mut g, ref mut at) = *f;
        let k = (b & 1) as usize;
        if self.tag[k] != b {
            self.tag[k] = b;
            (self.lo[k], self.hi[k]) = (0, 0);
        }
        let end = (S as u32).min(self.rec.frames.saturating_sub(b as u32 * S as u32));
        let mut done = 0;
        while *at < end && done < n {
            self.snap(g);
            let y = self.rec.byte(self.rec.step(g, self.aux));
            self.buf[k * S + *at as usize] = y;
            self.steps += 1;
            *at += 1;
            self.hi[k] = *at;
            done += 1;
        }
        done as usize
    }

    /// A non-legato note-on at XM frame `start` (design D4): forwards, or backwards when `back` is set. A comb record
    /// never runs backward: the byte means its delay lines keep running (a loop re-entry, D9); otherwise they clear.
    /// Returns the replay steps it took (0 for a note-on from frame 0 or a turn).
    pub fn start(&mut self, start: i64, back: bool) -> usize {
        let s0 = self.steps;
        let n = self.start_(start, back);
        #[cfg(feature = "probe")]
        stats::start(self.rec.kind, self.steps - s0);
        let _ = s0;
        n
    }

    fn start_(&mut self, start: i64, back: bool) -> usize {
        let c = start.max(0) + self.rec.skip as i64;
        self.c = c;
        self.fill = None;
        if self.rec.comb.is_some() {
            if !back {
                self.comb.clear();
            }
            self.back = false;
            self.live = true;
            if !(0..=self.rec.frames as i64).contains(&c) {
                return 0;
            }
            let (g, n) = self.state_at(c, self.cur);
            self.cur = g;
            self.anchor = Some(g);
            return n;
        }
        self.back = back;
        if c < 0 || c >= self.rec.frames as i64 {
            self.live = !back;
            if !back && c < 0 {
                self.cur = self.entry;
            }
            return 0;
        }
        if back {
            return self.reach(c);
        }
        if self.buffered(c) {
            self.live = false;
            return 0;
        }
        self.live = true;
        let (g, n) = self.state_at(c, self.cur);
        self.cur = g;
        self.anchor = Some(g);
        n
    }

    /// The next frame (output scale: the 8-bit value / 128); the frame index moves one frame in the run's direction
    /// (backwards it holds at XM frame 0).
    pub fn next(&mut self) -> f32 {
        let s0 = self.steps;
        let y = self.next_();
        #[cfg(feature = "probe")]
        stats::frame(self.rec.kind, self.steps - s0);
        let _ = s0;
        y
    }

    fn next_(&mut self) -> f32 {
        let c = self.c;
        let frames = self.rec.frames as i64;
        if self.back {
            if c > self.rec.skip as i64 {
                self.c -= 1;
            }
            if c < 0 || c >= frames {
                return 0.0;
            }
            self.reach(c);
            let (b, k, o) = Self::blk(c);
            let y = self.buf[k * S + o as usize];
            // fill the block below while this one plays, paced over the frames left in it
            if b > 0 {
                let want = b - 1;
                if self.fill.map_or(true, |f| f.0 != want) {
                    self.fill = if self.tag[(want & 1) as usize] == want && self.lo[(want & 1) as usize] == 0 && self.hi[(want & 1) as usize] == S as u32 {
                        None
                    } else if want <= self.mark {
                        Some((want, self.snaps[want as usize], 0))
                    } else {
                        let (g, _) = self.state_at(want as i64 * S as i64, self.entry);
                        Some((want, g, 0))
                    };
                    if let Some((w, _, _)) = self.fill {
                        let kk = (w & 1) as usize;
                        self.tag[kk] = w;
                        (self.lo[kk], self.hi[kk]) = (0, 0);
                    }
                }
                if let Some(mut f) = self.fill {
                    let left = S as u32 - f.2;
                    let per = left.div_ceil(o + 1);
                    self.fill_steps(&mut f, per);
                    self.fill = (f.2 < S as u32).then_some(f);
                }
            }
            return y as f32 * (1.0 / 128.0);
        }
        self.c += 1;
        if c < 0 || c >= frames {
            return 0.0;
        }
        if !self.live {
            if self.buffered(c) {
                let (_, k, o) = Self::blk(c);
                return self.buf[k * S + o as usize] as f32 * (1.0 / 128.0);
            }
            self.live = true;
        }
        if self.cur.c as i64 != c {
            let (g, _) = self.state_at(c, self.cur);
            self.cur = g;
        }
        self.produce() as f32 * (1.0 / 128.0)
    }

    /// Makes frame `c` buffered for a backward run: a turn a few frames past the last forward frame (the loop end,
    /// rounded by the byte contract) runs the live state on to it in the same block; otherwise the block is filled
    /// from its snapshot (the fallback). Returns the steps taken.
    fn reach(&mut self, c: i64) -> usize {
        if self.buffered(c) {
            return 0;
        }
        let at = self.cur.c as i64;
        if at <= c && Self::blk(at).0 == Self::blk(c).0 && self.buffered(at - 1) {
            let s0 = self.steps;
            while (self.cur.c as i64) <= c {
                self.produce();
            }
            return (self.steps - s0) as usize;
        }
        self.fill_block(Self::blk(c).0)
    }

    /// The live frame at `cur.c`, written into its block; `cur` moves on.
    fn produce(&mut self) -> i8 {
        let c = self.cur.c as i64;
        if c as usize % S == 0 {
            let g = self.cur;
            self.snap(&g);
        }
        let y = self.rec.frame(&mut self.cur, &mut self.comb, self.aux);
        self.steps += 1;
        if self.rec.comb.is_none() {
            let (b, k, o) = Self::blk(c);
            if self.tag[k] != b || o != self.hi[k] {
                self.tag[k] = b;
                (self.lo[k], self.hi[k]) = (o, o);
            }
            self.buf[k * S + o as usize] = y;
            self.hi[k] = o + 1;
        }
        y
    }
}

#[cfg(test)]
pub(crate) mod tests;
