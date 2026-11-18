//! Quad's generators (Pure and Theta, 1998; change add-poespack-softsynth) as generator-map engines: each generated
//! sample is a record (`unisynth::osc::record`, design D3) written into the chunk's sample section and named by the
//! slot's raw sample index. A map record holds the generator's parameters, its steps and its entry state as numbers,
//! f32 values as their u32 bit patterns ([`encode`] writes the record layout from it).

use serde_json::Value;
use unisynth::osc::record::{kind, tab, MAGIC, VERSION};

/// The record kind of a map engine id (design D1).
pub fn kind_of(engine: &str) -> Option<u8> {
    Some(match engine {
        "phrase-voice" => kind::PHRASE,
        "additive-pad" => kind::PAD,
        "sine-chirp" => kind::CHIRP,
        "partial-stack" => kind::STACK,
        "sine-mix" => kind::MIX,
        "noise-burst" => kind::BURST,
        _ => return None,
    })
}

struct W(Vec<u8>);

impl W {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.0.extend_from_slice(&v.to_bits().to_le_bytes());
    }
}

/// Field reader over a map record: every error names the field's path.
struct P<'a>(&'a Value, String);

impl<'a> P<'a> {
    fn at(&self, k: &str) -> Result<P<'a>, String> {
        self.0.get(k).map(|v| P(v, format!("{}.{k}", self.1))).ok_or(format!("`{}.{k}` missing", self.1))
    }
    fn opt(&self, k: &str) -> Option<P<'a>> {
        self.0.get(k).filter(|v| !v.is_null()).map(|v| P(v, format!("{}.{k}", self.1)))
    }
    fn idx(&self, i: usize) -> Result<P<'a>, String> {
        self.0.get(i).map(|v| P(v, format!("{}[{i}]", self.1))).ok_or(format!("`{}[{i}]` missing", self.1))
    }
    fn list(&self) -> Result<Vec<P<'a>>, String> {
        let a = self.0.as_array().ok_or(format!("`{}` is not a list", self.1))?;
        Ok(a.iter().enumerate().map(|(i, v)| P(v, format!("{}[{i}]", self.1))).collect())
    }
    fn int(&self, lo: i64, hi: i64) -> Result<i64, String> {
        self.0.as_i64().filter(|v| (lo..=hi).contains(v)).ok_or(format!("`{}` is not an integer in {lo}..={hi}", self.1))
    }
    /// An f32 bit pattern.
    fn bits(&self) -> Result<u32, String> {
        let b = self.int(0, u32::MAX as i64)? as u32;
        if f32::from_bits(b).is_finite() { Ok(b) } else { Err(format!("`{}` is not a finite f32", self.1)) }
    }
    fn f64(&self) -> Result<f64, String> {
        self.0.as_f64().filter(|v| v.is_finite()).ok_or(format!("`{}` is not a number", self.1))
    }
    fn str(&self) -> Result<&'a str, String> {
        self.0.as_str().ok_or(format!("`{}` is not a string", self.1))
    }
    fn table(&self) -> Result<u8, String> {
        Ok(match self.str()? {
            "sine" => tab::SINE,
            "cos" => tab::COS,
            "saw" => tab::SAW,
            "square" => tab::SQUARE,
            t => return Err(format!("`{}` names no table ({t})", self.1)),
        })
    }
}

/// The record bytes of a map entry of `engine` at reference rate `rate` (Hz; design D3, D10); errors name the field.
pub fn encode(engine: &str, params: &Value, rate: f64) -> Result<Vec<u8>, String> {
    let k = kind_of(engine).ok_or(format!("{engine} is no record engine"))?;
    let p = P(params, "params".into());
    let b = p.opt("tables").map(|t| t.int(1, 2)).transpose()? == Some(2);
    let comb = p.opt("comb");
    let mut w = W(MAGIC.to_vec());
    w.u8(VERSION);
    w.u8(k);
    w.u8(b as u8 | (comb.is_some() as u8) << 1);
    w.u32(p.at("skip")?.int(-65_536, 65_536)? as i32 as u32);
    let frames = match p.opt("frames") {
        Some(f) => f.int(1, 65_536)?,
        None => p.at("steps")?.int(1, 16)? * p.at("step_len")?.int(1, 65_536)?,
    };
    w.u32(frames as u32);
    let r = rate as f32;
    if !(1.0..=unisynth::osc::record::MAX_RATE).contains(&r) {
        return Err(format!("reference rate {rate} Hz is outside 1..={}", unisynth::osc::record::MAX_RATE));
    }
    w.u32(r.to_bits());
    let bits = |w: &mut W, q: &P, k: &str| -> Result<(), String> { Ok(w.u32(q.at(k)?.bits()?)) };
    match k {
        kind::PHRASE => {
            w.u8(p.at("mode")?.int(0, 5)? as u8);
            let (integ, div) = if b {
                let d = p.at("integrator_div")?.bits()?;
                let v = f32::from_bits(d);
                (if v >= 1.0 { 1 } else if v == 0.0 { 0 } else { 2 }, d)
            } else {
                (match p.at("integrator")?.int(0, 255)? { 0 => 0, 1 => 1, _ => 2 }, 0)
            };
            w.u8(integ);
            w.u8(p.opt("clip_bias").map(|q| q.int(0, 127)).transpose()?.unwrap_or(0) as u8);
            let waves = p.at("waves")?.list()?;
            if waves.len() != 3 {
                return Err("`params.waves` does not hold 3 tables".into());
            }
            for x in &waves {
                w.u8(x.table()?);
            }
            w.u8(p.at("steps")?.int(1, 16)? as u8);
            w.u32(p.at("step_len")?.int(1, 65_536)? as u32);
            w.u16(if b { p.at("max_cutoff")?.int(0, 65_535)? as u16 } else { 255 });
            w.u32(div);
            for f in ["res", "rise", "slide", "base", "noise"] {
                bits(&mut w, &p, f)?;
            }
            for f in ["ratios", "gains"] {
                for i in 0..3 {
                    w.u32(p.at(f)?.idx(i)?.bits()?);
                }
            }
            let track = p.at("track")?.list()?;
            if track.len() != 51 {
                return Err("`params.track` does not hold 51 values".into());
            }
            for (i, x) in track.iter().enumerate() {
                w.u8(if i < 17 { x.int(-128, 127)? as i8 as u8 } else { x.int(0, 100)? as u8 });
            }
            match p.opt("lfo") {
                None => w.0.extend_from_slice(&[0; 15]),
                Some(l) => {
                    w.u8(1);
                    w.u8(match l.opt("tab") {
                        Some(t) => t.table()?,
                        None => tab::SINE,
                    });
                    w.u8(l.at("sign")?.int(-1, 1)? as i8 as u8);
                    bits(&mut w, &l, "depth")?;
                    bits(&mut w, &l, "rate")?;
                    w.u32(l.opt("phase0").map(|q| q.bits()).transpose()?.unwrap_or(0));
                }
            }
            let st = p.at("state")?;
            for f in ["cutoff", "input", "out", "phase", "prev", "vel"] {
                bits(&mut w, &st, f)?;
            }
            w.u32(st.at("rng")?.int(0, u32::MAX as i64)? as u32);
        }
        kind::PAD => {
            w.u8(p.at("wave")?.table()?);
            let closed = match p.at("law")?.str()? {
                "accum" => false,
                "closed" => true,
                l => return Err(format!("`params.law` is not accum or closed ({l})")),
            };
            w.u8(closed as u8);
            let vib = match p.opt("vibrato").map(|v| v.str()).transpose()? {
                None => 0,
                Some("sine") => 1,
                Some("noise") => 2,
                Some(v) => return Err(format!("`params.vibrato` is not sine or noise ({v})")),
            };
            w.u8(vib);
            w.u8(p.at("filter")?.0.as_bool().ok_or("`params.filter` is not a flag")? as u8);
            w.u8(p.opt("first_frame_overflow").and_then(|q| q.0.as_bool()).unwrap_or(false) as u8);
            let n = p.at("partials")?.int(1, 20)? as usize;
            w.u8(n as u8);
            let int = |k: &str, hi: i64| -> Result<i64, String> { p.opt(k).map(|q| q.int(-hi, hi)).transpose().map(|v| v.unwrap_or(0)) };
            w.u8(int("noise_shift", 31)? as u8);
            w.u16(int("noise_scale", 32_767)? as i16 as u16);
            w.u16(int("index_mul", 65_535)? as u16);
            for f in ["gain", "div", "base", "mul", "depth", "vib_cut", "vib_res"] {
                w.u32(p.opt(f).map(|q| q.bits()).transpose()?.unwrap_or(0));
            }
            w.f64(p.opt("rise").map(|q| q.f64()).transpose()?.unwrap_or(0.0));
            let post = p.at("post")?;
            w.u8(post.at("mode")?.int(0, 5)? as u8);
            w.u8(post.at("clip_bias")?.int(0, 127)? as u8);
            for f in ["cut", "res", "out", "vel", "prev"] {
                bits(&mut w, &post, f)?;
            }
            let list = p.at("list")?.list()?;
            for i in 0..n {
                match list.get(i) {
                    None if list.is_empty() => w.0.extend_from_slice(&[0; 16]),
                    None => return Err(format!("`params.list[{i}]` missing")),
                    Some(q) => {
                        w.u32(q.opt("phase").map(|v| v.bits()).transpose()?.unwrap_or(0));
                        w.u32(match (q.opt("rate"), q.opt("rng")) {
                            (Some(r), _) => r.bits()?,
                            (None, Some(r)) => r.int(0, u32::MAX as i64)? as u32,
                            _ => 0,
                        });
                        w.u32(q.opt("out").map(|v| v.bits()).transpose()?.unwrap_or(0));
                        w.u32(q.opt("vel").map(|v| v.bits()).transpose()?.unwrap_or(0));
                    }
                }
            }
        }
        kind::CHIRP => {
            for f in ["vel", "phase", "gain"] {
                bits(&mut w, &p, f)?;
            }
            w.f64(p.opt("vel_step").map(|q| q.f64()).transpose()?.unwrap_or(0.0002));
            w.f64(p.opt("gain_step").map(|q| q.f64()).transpose()?.unwrap_or(-0.0004));
        }
        kind::STACK => {
            let stacks = p.at("stacks")?.list()?;
            w.u8(stacks.len() as u8);
            for s in &stacks {
                let lfo = match s.at("form")?.str()? {
                    "filtered" => false,
                    "lfo" => true,
                    f => return Err(format!("`{}.form` is not filtered or lfo ({f})", s.1)),
                };
                w.u8(lfo as u8);
                let t = s.at("tab")?;
                w.u8(if t.0.is_object() { tab::FORMULA } else { t.table()? });
                let parts = s.at("partials")?.list()?;
                w.u8(parts.len() as u8);
                for x in &parts {
                    w.u8(x.int(1, 255)? as u8);
                }
                bits(&mut w, s, "gain")?;
                if !lfo {
                    w.u8(match s.at("phase")?.str()? {
                        "carry" => 1,
                        "reset" => 0,
                        f => return Err(format!("`{}.phase` is not carry or reset ({f})", s.1)),
                    });
                    w.u16(s.at("pos_div")?.int(1, 65_535)? as u16);
                    for f in ["cutoff", "res", "vib_div", "vib_n", "vib_mul", "wrap_limit", "wrap_sub", "phase0"] {
                        bits(&mut w, s, f)?;
                    }
                    match s.opt("ramp") {
                        Some(r) => {
                            w.u8(1);
                            w.f64(r.f64()?);
                            w.f64(s.at("ramp_to")?.f64()?);
                        }
                        None => {
                            w.u8(0);
                            w.f64(0.0);
                            w.f64(0.0);
                        }
                    }
                } else {
                    w.u32(s.at("fill")?.int(1, 1 << 20)? as u32);
                    for f in ["depth", "div", "lfo_div", "add"] {
                        bits(&mut w, s, f)?;
                    }
                    w.f64(s.at("rate_mul")?.f64()?);
                }
                if t.0.is_object() {
                    w.u16(t.at("length")?.int(1, 1022)? as u16);
                    bits(&mut w, &t, "dc")?;
                    let h = t.at("harmonics")?.list()?;
                    w.u8(h.len() as u8);
                    for x in &h {
                        w.u16(x.idx(0)?.int(0, 65_535)? as u16);
                        w.u32(x.idx(1)?.bits()?);
                        w.u32(x.idx(2)?.bits()?);
                    }
                    for i in 0..2 {
                        w.u8(t.at("tail")?.idx(i)?.int(-128, 127)? as i8 as u8);
                    }
                }
            }
        }
        kind::MIX => {
            bits(&mut w, &p, "cutoff")?;
            bits(&mut w, &p, "res")?;
            let st = p.at("state")?;
            for f in ["out", "vel", "phase"] {
                bits(&mut w, &st, f)?;
            }
        }
        _ => {
            w.u32(p.at("noise_seed")?.int(0, u32::MAX as i64)? as u32);
            bits(&mut w, &p, "res")?;
            bits(&mut w, &p, "vel")?;
            bits(&mut w, &p.at("state")?, "prev")?;
            let segs = p.at("segments")?.list()?;
            w.u8(segs.len() as u8);
            for s in &segs {
                w.u32(s.idx(0)?.bits()?);
                w.u32(s.idx(1)?.bits()?);
                w.u32(s.idx(2)?.int(0, 65_536)? as u32);
            }
        }
    }
    if let Some(c) = comb {
        bits(&mut w, &c, "gain")?;
        w.u8(c.at("bias")?.int(0, 127)? as u8);
        let pre = c.opt("pre").map(|q| q.list()).transpose()?.unwrap_or_default();
        let main = c.at("passes")?.list()?;
        w.u8(pre.len() as u8);
        w.u8(main.len() as u8);
        for d in pre.iter().chain(&main) {
            w.u32(d.int(1, 65_536)? as u32);
        }
    }
    unisynth::osc::record::Rec::parse(&w.0, k).map_err(|_| format!("{engine}: the record is out of the engine's bounds"))?;
    Ok(w.0)
}

/// A record engine of the map (design D1): its map id, its record kind and its v3 oscillator type.
pub struct RecordEngine {
    id: &'static str,
    ty: usize,
}

/// The six record engines.
pub static ENGINES: [RecordEngine; 6] = {
    use unisynth::params::osc_type as t;
    [
        RecordEngine { id: "phrase-voice", ty: t::PHRASE_VOICE },
        RecordEngine { id: "additive-pad", ty: t::ADDITIVE_PAD },
        RecordEngine { id: "sine-chirp", ty: t::SINE_CHIRP },
        RecordEngine { id: "partial-stack", ty: t::PARTIAL_STACK },
        RecordEngine { id: "sine-mix", ty: t::SINE_MIX },
        RecordEngine { id: "noise-burst", ty: t::NOISE_BURST },
    ]
};

/// A record with a comb stage (design D9): it plays forward only, and its delay lines carry over a loop re-entry.
fn has_comb(params: &Value) -> bool {
    params.get("comb").is_some_and(|c| !c.is_null())
}

impl super::Engine for RecordEngine {
    fn id(&self) -> &'static str {
        self.id
    }
    /// Without a comb: a ping-pong pass plays backward (D13); a comb record plays forward (D9).
    fn seekable(&self, params: &Value) -> bool {
        !has_comb(params)
    }
    fn validate(&self, params: &Value) -> Result<(), String> {
        encode(self.id, params, crate::cauldron::R).map(|_| ())
    }
    fn reference_rate(&self) -> bool {
        true
    }
    /// The stand-in clocked slot (the type and the record come after the migration), as Fudge's engines: one voice,
    /// full level from the note-on, a 1 ms release. The record's 8-bit frames / 128 are at Fudge's full scale.
    /// Key follow 1 (D10) and time follow 1 (D14): the whole generator at the note's speed, as the original's
    /// resampled sample.
    fn instrument(&self, _params: &Value, clock: f64) -> [f32; unisynth::params::old::COUNT] {
        use unisynth::params::shape::{REC_KEY_FOLLOW, REC_TIME_FOLLOW};
        super::fudge::instrument(&[(REC_KEY_FOLLOW, 1.0), (REC_TIME_FOLLOW, 1.0)], clock)
    }
    fn v3_type(&self) -> Option<usize> {
        Some(self.ty)
    }
    fn record(&self, params: &Value, rate: f64) -> Option<Vec<u8>> {
        Some(encode(self.id, params, rate).expect("validated"))
    }
    /// One note per run of the sample (a backward pass backward, D13); a comb record's later runs of one trigger
    /// (loop re-entries, ping-pong turns played forward) carry the backward byte, which keeps its delay lines running
    /// (D9).
    fn events(&self, params: &Value, _clock: f64, path: &crate::cauldron::import::Path) -> Vec<crate::cauldron::PhraseEv> {
        let mut evs = super::tone_events(path, self.seekable(params));
        if has_comb(params) {
            let mut first = true;
            for e in evs.iter_mut() {
                if let crate::cauldron::PEv::Gen { back, .. } = &mut e.what {
                    *back = if first { 0 } else { 255 };
                    first = false;
                }
            }
        }
        evs
    }
}

#[cfg(test)]
mod tests;
