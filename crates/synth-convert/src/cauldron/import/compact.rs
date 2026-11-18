//! The compact layout of a converted mini-cauldron XM (change compact-cauldron-xm-import): the XMs fake stereo and
//! reverb with extra channels (a note hard left and hard right, one side detuned, then quieter echo taps panned in
//! turn), and the split layout gives every playback-ratio class its own tracks. `layers` drops the repeats (dry,
//! centred, the absorbed copies' level kept); `pack` puts a record's phrase triggers on as few tracks as their overlap
//! and one track's pitch reach allow, and `pack_by` does the same for stored samples. What the layers did comes back
//! as effects on the track (`ambience`): the echo taps as a stereo delay (their times and sides), a small reverb on
//! a track whose triggers mostly had layers.

use super::{class_of, sounds, TrackPlan, MAX_CLASS, MAX_SHIFT, MIN_CLASS, R, SEGMENT_SPAN};
use crate::xm::replay::Replay;
use std::collections::BTreeMap;

/// How long (s) after a kept trigger a repeat on another channel (quieter, or a louder delayed double) still counts as
/// its echo tap.
pub const ECHO_WINDOW_S: f64 = 2.5;

/// What `layers` kept and dropped.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers {
    /// Kept trigger indices, ascending.
    pub keep: Vec<usize>,
    /// Dropped copies starting with a kept trigger, and dropped echo taps.
    pub same_tick: usize,
    pub echoes: usize,
    /// Per kept trigger (as `keep`): what it absorbed.
    pub absorbed: Vec<Absorbed>,
}

/// The layers a kept trigger absorbed: same-frame copies (`pair`) and echo taps.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Absorbed {
    pub pair: bool,
    pub taps: Vec<Tap>,
}

/// A dropped echo tap: seconds after its kept trigger, its first-tick pan, and its first-tick volume over the kept
/// trigger's (before absorption).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tap {
    pub delay: f64,
    pub pan: f64,
    pub gain: f64,
}

/// Drops the layered triggers of `r` (spec "Layered triggers dropped"): taken in time order, a trigger repeating a
/// kept one (same instrument, sample, note and offset, another channel) is dropped when it starts in the same frame,
/// or later, before the kept one's sounding `end` (output frame) and within `ECHO_WINDOW_S`, at any level (its tap
/// gain the first-tick ratio, or the loudest ticks' when the kept one fades in from silence). A kept trigger absorbs its same-frame copies' level (spec "Absorbed layers keep their level"): per side,
/// the first-tick levels of the copies at its own first-tick frequency add as amplitudes (identical signals), those of
/// detuned copies as powers; the sum sets its pan (equal-power) and scales its volume, on every tick.
pub fn layers(r: &mut Replay, end: impl Fn(usize) -> f64, rate: f64) -> Layers {
    let firsts: Vec<(f64, f64, f64)> = r.triggers.iter().map(|t| t.ticks.first().map_or((0.0, 0.5, 0.0), |k| (k.vol, k.pan, k.freq))).collect();
    let first = |i: usize| (firsts[i].0, firsts[i].1);
    // an echo's level against the kept one's (louder too: a delayed double): first ticks, or their loudest ticks when
    // the kept one starts silent (fading in)
    let peaks: Vec<f64> = r.triggers.iter().enumerate().map(|(i, t)| t.ticks.iter().take_while(|k| (k.frame as f64) < end(i)).fold(0.0f64, |m, k| m.max(k.vol))).collect();
    let gain = |i: usize, j: usize| if firsts[i].0 > 0.0 { firsts[j].0 / firsts[i].0 } else if peaks[i] > 0.0 { peaks[j] / peaks[i] } else { 0.0 };
    let lr = |(g, p): (f64, f64)| (g * (1.0 - p).sqrt(), g * p.sqrt());
    let mut order: Vec<usize> = (0..r.triggers.len()).collect();
    order.sort_by_key(|&i| (r.triggers[i].frame, r.triggers[i].channel));
    let key = |i: usize| {
        let t = &r.triggers[i];
        (t.instrument, t.sample, t.note, t.offset)
    };
    // kept triggers by key (latest last), and each kept one's absorbed left/right level: amplitudes of the copies at its
    // frequency (itself included), powers of the detuned ones
    let mut kept: BTreeMap<(usize, usize, u8, u32), Vec<usize>> = BTreeMap::new();
    let mut level: BTreeMap<usize, [f64; 4]> = BTreeMap::new();
    let mut absorbed: BTreeMap<usize, Absorbed> = BTreeMap::new();
    let (mut same_tick, mut echoes) = (0, 0);
    let mut keep = vec![];
    for &j in &order {
        let tj = &r.triggers[j];
        let hit = kept.get(&key(j)).and_then(|ks| {
            ks.iter().rev().copied().find(|&i| {
                let ti = &r.triggers[i];
                ti.channel != tj.channel
                    && (ti.frame == tj.frame
                        || ((tj.frame as f64) < end(i) && (tj.frame - ti.frame) as f64 <= ECHO_WINDOW_S * rate))
            })
        });
        match hit {
            Some(i) if r.triggers[i].frame == tj.frame => {
                let (l, rr) = lr(first(j));
                let e = level.get_mut(&i).unwrap();
                if firsts[j].2 == firsts[i].2 {
                    (e[0], e[1]) = (e[0] + l, e[1] + rr);
                } else {
                    (e[2], e[3]) = (e[2] + l * l, e[3] + rr * rr);
                }
                absorbed.entry(i).or_default().pair = true;
                same_tick += 1;
            }
            Some(i) => {
                let tap = Tap { delay: (tj.frame - r.triggers[i].frame) as f64 / rate, pan: first(j).1, gain: gain(i, j) };
                absorbed.entry(i).or_default().taps.push(tap);
                echoes += 1;
            }
            None => {
                kept.entry(key(j)).or_default().push(j);
                let (l, rr) = lr(first(j));
                level.insert(j, [l, rr, 0.0, 0.0]);
                keep.push(j);
            }
        }
    }
    for (&i, &[lc, rc, lp, rp]) in &level {
        let g0 = first(i).0;
        if !absorbed.get(&i).is_some_and(|a| a.pair) || g0 <= 0.0 {
            continue;
        }
        let (l2, r2) = (lc * lc + lp, rc * rc + rp);
        let g = (l2 + r2).sqrt();
        let (scale, pan) = (g / g0, r2 / (l2 + r2));
        for k in &mut r.triggers[i].ticks {
            k.vol *= scale;
            k.pan = pan;
        }
    }
    keep.sort_unstable();
    let absorbed = keep.iter().map(|i| absorbed.remove(i).unwrap_or_default()).collect();
    Layers { keep, same_tick, echoes, absorbed }
}

/// Ends each trigger (its path and ticks) at its last heard tick ([`sounds`]) when it is silent from there to its
/// path's end: what follows plays nothing, and the track is free for the next note (Theta: a pad chord fading out).
pub fn trim_silent(mut r: Replay, mut paths: Vec<super::Path>) -> (Replay, Vec<super::Path>) {
    for (t, p) in r.triggers.iter_mut().zip(&mut paths) {
        let heard = t.ticks.iter().filter(|k| (k.frame as f64) < p.end && sounds(k)).map(|k| (k.frame + k.frames as u64) as f64).fold(f64::MIN, f64::max);
        if heard > t.frame as f64 && heard < p.end {
            *p = super::clip(p, t.frame as f64, heard);
            t.ticks.retain(|k| (k.frame as f64) < heard);
        }
    }
    (r, paths)
}

/// Puts the phrase triggers of `r` on tracks (spec "Track grouping", default): in time order, a trigger joins the
/// first track of its record it overlaps nowhere (`span`) whose sounding pitch range, with its own, spans at most
/// `SEGMENT_SPAN`; the track's class is its triggers' most frequent `class_of`, moved into the range all reach.
pub fn pack(r: &Replay, ids: &[Vec<Option<(usize, usize)>>], decim: impl Fn(usize) -> u32, span: impl Fn(usize) -> (f64, f64)) -> Vec<TrackPlan> {
    struct Open {
        record: usize,
        triggers: Vec<usize>,
        classes: Vec<i32>,
        lo: f64,
        hi: f64,
        end: f64,
    }
    let mut order: Vec<usize> = (0..r.triggers.len()).collect();
    order.sort_by_key(|&i| (r.triggers[i].frame, r.triggers[i].channel));
    let mut open: Vec<Open> = vec![];
    for i in order {
        let t = &r.triggers[i];
        let Some((record, _)) = ids.get(t.instrument).and_then(|s| s.get(t.sample)).copied().flatten() else { continue };
        let (start, end) = span(i);
        let class = class_of(t, decim(record), end);
        // the sounding range (semitones from native) a track must reach; a trigger without one reaches its class
        let semis = |f: f64| 12.0 * (f * decim(record) as f64 / R).log2();
        let (mut lo, mut hi) = t
            .ticks
            .iter()
            .take_while(|k| (k.frame as f64) < end)
            .filter(|k| sounds(k) && semis(k.freq) >= MIN_CLASS as f64 - MAX_SHIFT)
            .fold((f64::MAX, f64::MIN), |(a, b), k| (a.min(semis(k.freq)), b.max(semis(k.freq))));
        if lo > hi {
            (lo, hi) = (class as f64, class as f64);
        }
        match open.iter_mut().find(|o| o.record == record && o.end <= start && o.hi.max(hi) - o.lo.min(lo) <= SEGMENT_SPAN) {
            Some(o) => {
                o.triggers.push(i);
                o.classes.push(class);
                (o.lo, o.hi, o.end) = (o.lo.min(lo), o.hi.max(hi), o.end.max(end));
            }
            None => open.push(Open { record, triggers: vec![i], classes: vec![class], lo, hi, end }),
        }
    }
    open.into_iter()
        .map(|o| {
            let mut count: BTreeMap<i32, usize> = BTreeMap::new();
            for &c in &o.classes {
                *count.entry(c).or_default() += 1;
            }
            // most frequent; a tie goes to the class nearest native
            let mode = count.iter().max_by_key(|(c, n)| (**n, std::cmp::Reverse(c.abs()))).map_or(0, |(c, _)| *c);
            let (lower, upper) = ((o.hi - MAX_SHIFT).ceil() as i32, (o.lo + MAX_SHIFT).floor() as i32);
            let class = mode.clamp(lower, upper.max(lower)).clamp(MIN_CLASS, MAX_CLASS);
            TrackPlan { record: o.record, class, triggers: o.triggers }
        })
        .collect()
}

/// Packs triggers keyed by `key` (`None`: not this kind) into tracks per key: in time order, a trigger joins the first
/// track of its key it overlaps nowhere (`span`), whatever its channel. Tracks keep their triggers in time order.
pub fn pack_by<K: Ord + Copy>(r: &Replay, key: impl Fn(usize) -> Option<K>, span: impl Fn(usize) -> (f64, f64)) -> Vec<(K, Vec<usize>)> {
    let mut order: Vec<usize> = (0..r.triggers.len()).collect();
    order.sort_by_key(|&i| (r.triggers[i].frame, r.triggers[i].channel));
    let mut out: Vec<(K, Vec<usize>, f64)> = vec![];
    for i in order {
        let Some(k) = key(i) else { continue };
        let (start, end) = span(i);
        match out.iter_mut().find(|(kk, _, e)| *kk == k && *e <= start) {
            Some((_, t, e)) => {
                t.push(i);
                *e = e.max(end);
            }
            None => out.push((k, vec![i], end)),
        }
    }
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|(k, t, _)| (k, t)).collect()
}

/// The effects that stand in for a track's dropped layers (change compact-cauldron-xm-import): the echo taps' stereo
/// delay and a small reverb.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ambience {
    pub echo: Option<Echo>,
    pub reverb: bool,
}

/// A two-tap stereo echo: the left and right tap times (s) and their level over the dry signal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Echo {
    pub left: f64,
    pub right: f64,
    pub gain: f64,
}

/// The small reverb on a layered track (freeverb mode after the mode value): no freeze, a small room, half damping,
/// full width, wet cut to 150 Hz–7 kHz, 12 % wet, 10 ms pre-delay.
pub const REVERB: [f32; 8] = [0.0, 0.3, 0.5, 1.0, 0.0807, 0.591, 0.12, 0.02];

/// One trigger's echo from its taps: the first left tap (pan below ½) and the first right one; a missing side takes
/// the other's time; the level is the two taps' RMS. `None` without taps.
fn echo_of(taps: &[Tap]) -> Option<Echo> {
    let mut by: Vec<&Tap> = taps.iter().collect();
    by.sort_by(|a, b| a.delay.total_cmp(&b.delay));
    let l = by.iter().find(|t| t.pan < 0.5).copied();
    let r = by.iter().find(|t| t.pan >= 0.5).copied();
    let (l, r) = match (l, r) {
        (Some(l), Some(r)) => (l, r),
        (Some(x), None) | (None, Some(x)) => (x, x),
        (None, None) => return None,
    };
    Some(Echo { left: l.delay, right: r.delay, gain: ((l.gain * l.gain + r.gain * r.gain) / 2.0).sqrt() })
}

/// A track's ambience from what its triggers absorbed: none unless at least half of them had layers; then the
/// reverb, and the echo most of the tapped triggers share (times to the millisecond, level to 1/64) when at least
/// half of the track's triggers had taps.
pub fn ambience(abs: &[&Absorbed]) -> Ambience {
    let n = abs.len();
    if 2 * abs.iter().filter(|a| a.pair || !a.taps.is_empty()).count() < n || n == 0 {
        return Ambience::default();
    }
    let echoes: Vec<Echo> = abs.iter().filter_map(|a| echo_of(&a.taps)).collect();
    let echo = if 2 * echoes.len() < n {
        None
    } else {
        let key = |e: &Echo| ((e.left * 1000.0).round() as i64, (e.right * 1000.0).round() as i64, (e.gain * 64.0).round() as i64);
        let mut count: BTreeMap<(i64, i64, i64), (usize, Echo)> = BTreeMap::new();
        for e in &echoes {
            count.entry(key(e)).or_insert((0, *e)).0 += 1;
        }
        count.values().max_by_key(|(c, _)| *c).map(|(_, e)| *e)
    };
    Ambience { echo, reverb: true }
}

/// Moves the ambience reverb of every track that ends in it ([`REVERB`], no lane on it) onto one shared bus (the
/// device stays the same, fully wet): each such track reaches the master at `1 − wet` and the bus at `wet`, the bus
/// the master at 1. Freeverb is linear, so the mix is the same up to rounding, with one reverb instead of one per
/// track. `song`'s last track is the master. Returns the device index map (old → new; a moved reverb maps to
/// `None`), or `None` when fewer than two tracks carry the reverb (nothing changes).
pub fn share_reverb(song: &mut crate::model::SongM) -> Option<Vec<Option<usize>>> {
    use crate::model::{Dev, Trk};
    use unisynth::{kind::REVERB as KIND, migrate::old_fx_mode_value as mode_value};
    let values = |wet: f32| {
        let mut v = vec![mode_value(KIND, 0)];
        v.extend(REVERB);
        v[7] = wet;
        unisynth::migrate::encode_old_fx(&v)
    };
    let chunk = values(REVERB[6]);
    let master = song.tracks.len() - 1;
    let sharing: Vec<usize> = (0..master)
        .filter(|&t| {
            let tr = &song.tracks[t];
            tr.devices.last().is_some_and(|&d| song.devices[d].kind == KIND && song.devices[d].chunk == chunk)
                && !tr.autos.iter().any(|a| a.device == tr.devices.len() - 1)
        })
        .collect();
    if sharing.len() < 2 {
        return None;
    }
    let gone: std::collections::BTreeSet<usize> = sharing.iter().map(|&t| *song.tracks[t].devices.last().unwrap()).collect();
    let mut map = vec![None; song.devices.len()];
    let mut kept = vec![];
    for (i, d) in std::mem::take(&mut song.devices).into_iter().enumerate() {
        if !gone.contains(&i) {
            map[i] = Some(kept.len());
            kept.push(d);
        }
    }
    song.devices = kept;
    for tr in &mut song.tracks {
        tr.devices = tr.devices.iter().filter_map(|&d| map[d]).collect();
    }
    let wet = REVERB[6];
    song.devices.push(Dev { kind: KIND, chunk: values(1.0) });
    let bus = Trk { volume: 1.0, receives: sharing.iter().map(|&t| (t, 0, wet)).collect(), devices: vec![song.devices.len() - 1], lane: song.lanes.len(), autos: vec![] };
    song.lanes.push(vec![]);
    song.tracks.insert(master, bus);
    let m = song.tracks.last_mut().unwrap();
    for r in &mut m.receives {
        if sharing.contains(&r.0) {
            r.2 *= 1.0 - wet;
        }
    }
    m.receives.push((master, 0, 1.0));
    Some(map)
}

impl Ambience {
    /// The devices after the track's post gain (`(kind, [mode value, p…])`, tempo delay then freeverb) at `tempo`
    /// BPM, and the track volume factor that keeps the dry signal at its level (each mixes dry at `1 − wet`). The
    /// delay has no feedback: each side plays its tap once, at `gain` (wet `gain/(1 + gain)`).
    pub fn devices(&self, tempo: i32) -> (Vec<(u8, Vec<f32>)>, f64) {
        use unisynth::migrate::old_fx_mode_value as mode_value;
        use unisynth::kind::{DELAY, REVERB as KIND};
        let (mut out, mut volume) = (vec![], 1.0);
        if let Some(e) = self.echo {
            let (cl, fl, _) = crate::cauldron::delay_time(e.left * 1000.0, tempo);
            let (cr, fr, _) = crate::cauldron::delay_time(e.right * 1000.0, tempo);
            let wet = e.gain / (1.0 + e.gain);
            out.push((DELAY, vec![mode_value(DELAY, 0), cl, fl, cr, fr, 0.0, 1.0, 0.0, 0.0, wet as f32]));
            volume /= 1.0 - wet;
        }
        if self.reverb {
            let mut v = vec![mode_value(KIND, 0)];
            v.extend(REVERB);
            out.push((KIND, v));
            volume /= 1.0 - REVERB[6] as f64;
        }
        (out, volume)
    }

    /// The longest echo tap (ms): the song tempo must reach it.
    pub fn longest_ms(&self) -> f64 {
        self.echo.map_or(0.0, |e| e.left.max(e.right) * 1000.0)
    }
}

/// The band-limiting low-pass cut from which the compact layout leaves it out: the band limit is inaudible there.
pub const OPEN_HZ: f64 = 16_000.0;

/// How far (full scale) a clip's input may pass its threshold and still count as idle: −80 dB, the float rounding
/// of a chain's gains.
pub const CLIP_SLACK: f64 = 1e-4;

/// Slims a chain's band-limiting low-pass (compact): one stage of the tempo delay's SVF high cut instead of
/// `LP_STAGES`, and none at all when its cut `hz` is at least `OPEN_HZ` and the track does not slide (a slide's cut
/// follows it down). Each stage removed takes its frame of latency with it.
pub fn slim_lowpass(chain: &mut crate::cauldron::Chain, hz: f64, slides: bool) {
    let Some((k, _)) = chain.lowpass else { return };
    let keep = if hz >= OPEN_HZ && !slides { 0 } else { chain.lp_stages.min(1) };
    let drop = chain.lp_stages - keep;
    chain.devices.drain(k + keep..k + chain.lp_stages);
    chain.latency -= drop as u32;
    chain.lp_stages = keep;
    if keep == 0 {
        chain.lowpass = None;
    }
}

/// The chain's clips (shaper clippers) as (track-local device index, threshold): device `i` of the chain is track
/// device `1 + i`.
pub fn clips(chain: &crate::cauldron::Chain) -> Vec<(usize, f64)> {
    use unisynth::{migrate::old_fx_mode_value as mode_value, kind::DISTORTION};
    chain.devices.iter().enumerate().filter(|(_, (k, v))| *k == DISTORTION && v[0] == mode_value(DISTORTION, 0)).map(|(i, (_, v))| (1 + i, v[2] as f64)).collect()
}

/// The peak (full scale, both channels) of a track's devices `..upto` playing its lane and automations alone at track
/// volume 1, over `length` s: what the device at `upto` receives.
pub fn input_peak(devs: &[crate::model::Dev], autos: &[crate::model::Auto], lane: &[crate::model::Ev], upto: usize, tempo: i32, rate: i32, length: f64) -> f64 {
    use crate::model::{SongM, Trk};
    use synth_core::mix::{Env, Player, Song, DEFAULT_SUB};
    use synth_core::pool::Pool;
    use unisynth::{device::UDevice, rng::Xorshift};
    let autos = autos.iter().filter(|a| a.device < upto).cloned().collect();
    let solo = SongM {
        tempo,
        rate,
        length,
        devices: devs[..upto].to_vec(),
        lanes: vec![lane.to_vec()],
        tracks: vec![Trk { volume: 1.0, receives: vec![], devices: (0..upto).collect(), lane: 0, autos }],
    };
    let blob = solo.write().expect("a converted track migrates");
    let song = Song::parse(&blob).expect("a converted track parses");
    let env = Env::for_song(&song, None);
    let need = Player::<UDevice, Xorshift>::required_pool(&song, &env, DEFAULT_SUB).expect("a converted track loads");
    let mut mem = vec![0u8; need];
    let mut pool = Pool::new(&mut mem);
    let mut p = Player::<UDevice, Xorshift>::new(song, &env, &mut pool, Xorshift::new(1), DEFAULT_SUB).expect("a converted track loads");
    let mut left = p.length_frames() as usize;
    let mut buf = vec![0f32; 2 * 8192];
    let mut peak = 0f32;
    while left > 0 {
        let n = left.min(8192);
        p.render_f32(&mut buf[..2 * n]);
        peak = buf[..2 * n].iter().fold(peak, |m, x| m.max(x.abs()));
        left -= n;
    }
    peak as f64
}

/// The track devices among `clips` (index, threshold) whose input never passes their threshold (by more than
/// `CLIP_SLACK`): each is a no-op there (the clipper is linear below its threshold), so leaving it out changes
/// nothing. Checked in chain order, one solo render of the devices before each.
pub fn idle_clips(devs: &[crate::model::Dev], autos: &[crate::model::Auto], lane: &[crate::model::Ev], clips: &[(usize, f64)], tempo: i32, rate: i32, length: f64) -> Vec<usize> {
    clips.iter().filter(|&&(i, at)| input_peak(devs, autos, lane, i, tempo, rate, length) <= at + CLIP_SLACK).map(|&(i, _)| i).collect()
}

/// Removes track device `at` (index 0 the instrument) and its automations; later devices' automations shift down.
pub fn remove_device(devs: &mut Vec<crate::model::Dev>, autos: &mut Vec<crate::model::Auto>, at: usize) {
    devs.remove(at);
    autos.retain(|a| a.device != at);
    for a in autos.iter_mut() {
        if a.device > at {
            a.device -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    /// Spec "Shared reverb bus": two tracks ending in the ambience reverb (and one without it) play the same through
    /// one shared bus, within float rounding.
    #[test]
    fn a_shared_reverb_bus_sounds_the_same() {
        use crate::model::{Dev, SongM, Trk};
        use synth_core::mix::{Env, Player, Song, DEFAULT_SUB};
        use synth_core::pool::Pool;
        use unisynth::{device::UDevice, rng::Xorshift};
        let ins = || {
            use unisynth::law::host as inv;
            use unisynth::params::old::{o, osc_type};
            let mut p = crate::patch::Patch::new();
            p.osc(0, o::TYPE, osc_type::encode(osc_type::BLIT));
            p.osc(0, o::GAIN, inv::inv_gain(1.0));
            p.env(0, 0.0, 0.0, 1.0, inv::inv_env_ms(5.0));
            Dev { kind: unisynth::kind::INSTRUMENT, chunk: unisynth::migrate::encode_old(&p.finish(), &[], &[]) }
        };
        let (rev, _) = super::Ambience { echo: None, reverb: true }.devices(120);
        let rev = || Dev { kind: rev[0].0, chunk: unisynth::migrate::encode_old_fx(&rev[0].1) };
        let lane = |n: u8, at: i32| vec![(at, n, Some(127)), (6000, n, None)];
        let mut song = SongM {
            tempo: 120,
            rate: 44100,
            length: 1.0,
            devices: vec![ins(), rev(), ins(), ins(), rev()],
            lanes: vec![lane(60, 0), lane(67, 3000), lane(72, 9000), vec![]],
            tracks: vec![
                Trk { volume: 0.7, receives: vec![], devices: vec![0, 1], lane: 0, autos: vec![] },
                Trk { volume: 1.0, receives: vec![], devices: vec![2], lane: 1, autos: vec![] },
                Trk { volume: 0.5, receives: vec![], devices: vec![3, 4], lane: 2, autos: vec![] },
                Trk { volume: 1.0, receives: vec![(0, 0, 1.0), (1, 0, 1.0), (2, 0, 1.0)], devices: vec![], lane: 3, autos: vec![] },
            ],
        };
        let render = |s: &SongM| {
            let blob = s.write().unwrap();
            let song = Song::parse(&blob).unwrap();
            let env = Env::for_song(&song, None);
            let need = Player::<UDevice, Xorshift>::required_pool(&song, &env, DEFAULT_SUB).unwrap();
            let mut mem = vec![0u8; need];
            let mut pool = Pool::new(&mut mem);
            let mut p = Player::<UDevice, Xorshift>::new(song, &env, &mut pool, Xorshift::new(1), DEFAULT_SUB).unwrap();
            let mut out = vec![0f32; 2 * 44100];
            p.render_f32(&mut out);
            out
        };
        let before = render(&song);
        let map = super::share_reverb(&mut song).expect("two tracks share it");
        assert_eq!(map, vec![Some(0), None, Some(1), Some(2), None]);
        assert_eq!(song.devices.iter().filter(|d| d.kind == unisynth::kind::REVERB).count(), 1);
        assert_eq!(song.tracks.len(), 5, "the bus sits before the master");
        let after = render(&song);
        let peak = before.iter().fold(0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.01);
        let worst = before.iter().zip(&after).fold(0f32, |m, (a, b)| m.max((a - b).abs()));
        assert!(worst <= 1e-5 * peak.max(1.0), "worst {worst} of peak {peak}");
        // a single reverb track stays as it is
        let mut one = SongM { devices: vec![ins(), rev()], lanes: vec![lane(60, 0), vec![]], tracks: vec![
            Trk { volume: 1.0, receives: vec![], devices: vec![0, 1], lane: 0, autos: vec![] },
            Trk { volume: 1.0, receives: vec![(0, 0, 1.0)], devices: vec![], lane: 1, autos: vec![] },
        ], ..song.clone() };
        assert!(super::share_reverb(&mut one).is_none());
    }
    use super::*;
    use crate::xm::replay::{TickCtl, Trigger};

    const RATE: f64 = 44100.0;
    const TICK: u64 = 730;

    /// A trigger of instrument 0 `sample` on `channel` at tick `at`, `n` ticks at `ratio` × native (decimation 2),
    /// first-tick volume `vol` (then 1) and pan `pan`.
    fn trig(channel: usize, sample: usize, at: u64, n: usize, ratio: f64, vol: f64, pan: f64) -> Trigger {
        let frame = at * TICK;
        let ticks = (0..n)
            .map(|i| {
                let f = frame + i as u64 * TICK;
                TickCtl { row: true, at: f as f64 / RATE, frame: f, frames: TICK as u32, freq: ratio * R / 2.0, vol, pan }
            })
            .collect();
        Trigger { channel, tick: at as usize, frame, at: frame as f64 / RATE, instrument: 0, sample, note: 62, offset: 0, ticks }
    }

    fn ends(r: &Replay) -> Vec<f64> {
        r.triggers.iter().map(|t| (t.frame + TICK * t.ticks.len() as u64) as f64).collect()
    }

    fn ids() -> Vec<Vec<Option<(usize, usize)>>> {
        vec![vec![Some((0, 0)), Some((0, 1)), Some((1, 0)), None]]
    }

    #[test]
    fn a_stereo_pair_becomes_one_centred_trigger_at_the_pairs_level() {
        // spec "Stereo pair", "Centred pair": hard left and hard right at full volume, same frame
        let mut r = Replay { triggers: vec![trig(0, 0, 0, 20, 1.0, 1.0, 0.0), trig(1, 0, 0, 20, 1.0, 1.0, 1.0)], length: 1.0 };
        let e = ends(&r);
        let l = layers(&mut r, |i| e[i], RATE);
        assert_eq!((l.keep.clone(), l.same_tick, l.echoes), (vec![0], 1, 0));
        let k = &r.triggers[0].ticks;
        assert!(k.iter().all(|k| (k.vol - 2f64.sqrt()).abs() < 1e-12 && (k.pan - 0.5).abs() < 1e-12), "{:?}", k[0]);
        // two centred copies: one at twice the volume (identical signals add)
        let mut r = Replay { triggers: vec![trig(0, 0, 0, 20, 1.0, 0.5, 0.5), trig(1, 0, 0, 20, 1.0, 0.5, 0.5)], length: 1.0 };
        let e = ends(&r);
        layers(&mut r, |i| e[i], RATE);
        assert!((r.triggers[0].ticks[0].vol - 1.0).abs() < 1e-12 && (r.triggers[0].ticks[0].pan - 0.5).abs() < 1e-12);
        // a detuned copy (Jizz's `E11` side, panned 0xF0) adds power, not amplitude: hard left + 15/16 right at full
        // volume plays as √2 (each voice's power kept), its pan the right side's share of the power
        let mut r = Replay { triggers: vec![trig(0, 0, 0, 20, 1.0, 1.0, 0.0), trig(1, 0, 0, 20, 1.004, 1.0, 0.9375)], length: 1.0 };
        let e = ends(&r);
        layers(&mut r, |i| e[i], RATE);
        let k = r.triggers[0].ticks[0];
        assert!((k.vol - 2f64.sqrt()).abs() < 1e-12 && (k.pan - 0.9375 / 2.0).abs() < 1e-12, "{k:?}");
    }

    #[test]
    fn a_quieter_repeat_while_the_first_sounds_is_an_echo_tap() {
        // spec "Echo tap": volume 64 then 32 three rows (18 ticks) later on another channel; the first is unchanged
        let mut r = Replay { triggers: vec![trig(0, 0, 0, 40, 1.0, 1.0, 0.0), trig(2, 0, 18, 40, 1.0, 0.5, 1.0), trig(3, 0, 36, 40, 1.0, 0.25, 0.0)], length: 1.0 };
        let before = r.triggers[0].clone();
        let e = ends(&r);
        let l = layers(&mut r, |i| e[i], RATE);
        assert_eq!((l.keep, l.same_tick, l.echoes), (vec![0], 0, 2));
        assert_eq!(r.triggers[0], before);
    }

    #[test]
    fn a_silent_tail_frees_the_track() {
        // spec "Silent tail": a note at volume 0 from its 8th tick lets the next note (other channel) share its track
        let mut first = trig(0, 0, 0, 20, 1.0, 0.5, 0.5);
        for k in &mut first.ticks[8..] {
            k.vol = 0.0;
        }
        let r = Replay { triggers: vec![first, trig(1, 0, 10, 20, 1.0, 0.5, 0.5)], length: 1.0 };
        let path = |end: f64| crate::cauldron::import::Path { pieces: vec![], end, backward: 0.0, segs: vec![] };
        let paths: Vec<_> = ends(&r).into_iter().map(path).collect();
        let span = |r: &Replay, p: &[crate::cauldron::import::Path], i: usize| (r.triggers[i].frame as f64, p[i].end);
        let before: Vec<_> = (0..2).map(|i| span(&r, &paths, i)).collect();
        assert_eq!(pack(&r, &ids(), |_| 1, |i| before[i]).len(), 2);
        let (r, paths) = trim_silent(r, paths);
        assert_eq!(paths[0].end, (8 * TICK) as f64);
        assert_eq!(r.triggers[0].ticks.len(), 8);
        assert_eq!(paths[1].end, (30 * TICK) as f64, "a note heard to its end stays");
        let plans = pack(&r, &ids(), |_| 1, |i| span(&r, &paths, i));
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].triggers, vec![0, 1]);
    }

    #[test]
    fn a_louder_double_is_an_echo_tap() {
        // spec "Louder double": the same note louder 10 ticks later on another channel is a tap at its gain; both
        // fading in from silence, the tap takes their loudest ticks' ratio
        let mut r = Replay { triggers: vec![trig(0, 0, 0, 20, 1.0, 0.5, 0.5), trig(1, 0, 10, 20, 1.0, 0.75, 1.0)], length: 1.0 };
        let e = ends(&r);
        let l = layers(&mut r, |i| e[i], RATE);
        assert_eq!((l.keep, l.echoes), (vec![0], 1));
        assert!((l.absorbed[0].taps[0].gain - 1.5).abs() < 1e-12 && l.absorbed[0].taps[0].pan == 1.0);
        let fade = |ch, at, top: f64| {
            let mut t = trig(ch, 0, at, 20, 1.0, top, 0.5);
            t.ticks[0].vol = 0.0;
            t
        };
        let mut r = Replay { triggers: vec![fade(0, 0, 0.4), fade(1, 5, 0.6)], length: 1.0 };
        let e = ends(&r);
        let l = layers(&mut r, |i| e[i], RATE);
        assert_eq!((l.keep, l.echoes), (vec![0], 1));
        assert!((l.absorbed[0].taps[0].gain - 1.5).abs() < 1e-12);
    }

    #[test]
    fn a_later_or_other_note_stays() {
        // spec "A louder or later note stays" (after the first ended)
        let cases = [
            trig(1, 0, 30, 20, 1.0, 0.5, 0.5), // after the first ended (20 ticks)
            trig(1, 1, 10, 20, 1.0, 0.5, 0.5), // another sample
            trig(0, 0, 10, 20, 1.0, 0.5, 0.5), // the same channel
        ];
        for c in cases {
            let mut r = Replay { triggers: vec![trig(0, 0, 0, 20, 1.0, 1.0, 0.5), c.clone()], length: 1.0 };
            let e = ends(&r);
            assert_eq!(layers(&mut r, |i| e[i], RATE).keep, vec![0, 1], "{:?}", (c.channel, c.sample, c.tick));
        }
        // past the echo window: stays even while the first still sounds
        let late = (ECHO_WINDOW_S * RATE / TICK as f64) as u64 + 2;
        let mut r = Replay { triggers: vec![trig(0, 0, 0, 400, 1.0, 1.0, 0.5), trig(1, 0, late, 20, 1.0, 0.5, 0.5)], length: 1.0 };
        let e = ends(&r);
        assert_eq!(layers(&mut r, |i| e[i], RATE).keep, vec![0, 1]);
    }

    fn spans(r: &Replay) -> impl Fn(usize) -> (f64, f64) + '_ {
        move |i| {
            let t = &r.triggers[i];
            (t.frame as f64, (t.frame + TICK * t.ticks.len() as u64) as f64)
        }
    }

    #[test]
    fn one_record_at_two_ratios_one_after_the_other_is_one_track() {
        // spec "Two channels, two ratios": native on channel 0, then an octave up on channel 1
        let r = Replay { triggers: vec![trig(0, 0, 0, 20, 1.0, 1.0, 0.5), trig(1, 1, 20, 20, 2.0, 1.0, 0.5)], length: 1.0 };
        let t = pack(&r, &ids(), |_| 2, spans(&r));
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].triggers, vec![0, 1]);
        // a tie between classes 0 and 12 goes to native
        assert_eq!(t[0].class, 0);
        // the split layout keeps two
        assert_eq!(super::super::group(&r, &ids(), |_| 2, spans(&r)).len(), 2);
    }

    #[test]
    fn overlap_and_reach_split_tracks() {
        // spec "Out of reach": 100 semitones apart, one after the other: two tracks; overlapping: two; another record
        // its own; a stored sample none
        let far = 2f64.powf(100.0 / 12.0);
        let r = Replay { triggers: vec![trig(0, 0, 0, 20, 1.0 / 64.0, 1.0, 0.5), trig(1, 1, 20, 20, far / 64.0, 1.0, 0.5)], length: 1.0 };
        assert_eq!(pack(&r, &ids(), |_| 2, spans(&r)).len(), 2);
        let r = Replay {
            triggers: vec![trig(0, 0, 0, 20, 1.0, 1.0, 0.5), trig(1, 1, 10, 20, 1.0, 1.0, 0.5), trig(2, 2, 0, 20, 1.0, 1.0, 0.5), trig(3, 3, 0, 20, 1.0, 1.0, 0.5)],
            length: 1.0,
        };
        let mut k: Vec<(usize, Vec<usize>)> = pack(&r, &ids(), |_| 2, spans(&r)).into_iter().map(|t| (t.record, t.triggers)).collect();
        k.sort();
        assert_eq!(k, [(0, vec![0]), (0, vec![1]), (1, vec![2])]);
    }

    #[test]
    fn the_class_is_the_most_played_moved_into_reach() {
        // three triggers at +12 and one at −30 (42 apart, within reach): class 12 reaches −30 (−42 ≥ −MAX_SHIFT)
        let at = |c: f64| 2f64.powf(c / 12.0);
        let tr = |n: u64, c: f64| trig(0, 0, n * 20, 20, at(c), 1.0, 0.5);
        let r = Replay { triggers: vec![tr(0, 12.0), tr(1, 12.0), tr(2, 12.0), tr(3, -30.0)], length: 1.0 };
        let t = pack(&r, &ids(), |_| 2, spans(&r));
        assert_eq!((t.len(), t[0].class), (1, 12));
        // at +40 and −50 (90 apart): the most played (+40) cannot reach −50, the class moves to −50 + MAX_SHIFT
        let r = Replay { triggers: vec![tr(0, 40.0), tr(1, 40.0), tr(2, -50.0)], length: 1.0 };
        let t = pack(&r, &ids(), |_| 2, spans(&r));
        assert_eq!((t.len(), t[0].class), (1, -50 + MAX_SHIFT as i32));
        // every trigger within ±MAX_SHIFT of the class
        let c = super::super::controls(&r, &t[0], |_| 2, |i| spans(&r)(i).1);
        assert_eq!(c.muted, 0.0, "{:?}", c.warnings);
    }

    #[test]
    fn stored_samples_pack_across_channels() {
        let r = Replay { triggers: vec![trig(0, 3, 0, 20, 1.0, 1.0, 0.5), trig(5, 3, 20, 20, 1.0, 1.0, 0.5), trig(6, 3, 30, 20, 1.0, 1.0, 0.5)], length: 1.0 };
        let p = pack_by(&r, |i| Some(r.triggers[i].sample), spans(&r));
        assert_eq!(p, [(3, vec![0, 1]), (3, vec![2])]);
    }

    #[test]
    fn the_absorbed_layers_are_recorded_per_kept_trigger() {
        // a hard pair plus two taps (3 and 6 rows of 6 ticks: 18 and 36 ticks) at half volume, right then left
        let mut r = Replay {
            triggers: vec![trig(0, 0, 0, 60, 1.0, 1.0, 0.0), trig(1, 0, 0, 60, 1.0, 1.0, 1.0), trig(2, 0, 18, 60, 1.0, 0.5, 0.94), trig(3, 0, 36, 60, 1.0, 0.5, 0.0), trig(4, 1, 0, 10, 1.0, 1.0, 0.5)],
            length: 1.0,
        };
        let e = ends(&r);
        let l = layers(&mut r, |i| e[i], RATE);
        assert_eq!(l.keep, vec![0, 4]);
        let a = &l.absorbed[0];
        assert!(a.pair && a.taps.len() == 2);
        assert!((a.taps[0].delay - 18.0 * TICK as f64 / RATE).abs() < 1e-12 && (a.taps[0].gain - 0.5).abs() < 1e-12 && (a.taps[0].pan - 0.94).abs() < 1e-12);
        assert_eq!(l.absorbed[1], Absorbed::default());
    }

    fn tap(delay: f64, pan: f64, gain: f64) -> Tap {
        Tap { delay, pan, gain }
    }

    #[test]
    fn a_layered_track_gets_its_taps_as_a_stereo_delay_and_a_reverb() {
        let pad = Absorbed { pair: true, taps: vec![tap(0.6, 0.0, 0.5), tap(0.3, 0.94, 0.25)] };
        let plain = Absorbed::default();
        // the left tap at 0.6 s, the right at 0.3 s, level the RMS of ½ and ¼
        let a = ambience(&[&pad, &pad, &plain]);
        assert!(a.reverb);
        let e = a.echo.unwrap();
        assert_eq!((e.left, e.right), (0.6, 0.3));
        assert!((e.gain - (0.3125f64 / 2.0).sqrt()).abs() < 1e-12);
        assert_eq!(a.longest_ms(), 600.0);
        // mostly plain triggers: nothing; pairs without taps: the reverb alone; one side only: both sides at its time
        assert_eq!(ambience(&[&pad, &plain, &plain]), Ambience::default());
        let pair = Absorbed { pair: true, taps: vec![] };
        assert_eq!(ambience(&[&pair, &pair]), Ambience { echo: None, reverb: true });
        let left = Absorbed { pair: false, taps: vec![tap(0.4, 0.0, 0.5)] };
        assert_eq!(ambience(&[&left]).echo, Some(Echo { left: 0.4, right: 0.4, gain: 0.5 }));
        // the most common echo wins
        let other = Absorbed { pair: true, taps: vec![tap(0.2, 0.0, 0.5), tap(0.4, 1.0, 0.5)] };
        assert_eq!(ambience(&[&other, &pad, &other]).echo.unwrap().left, 0.2);
    }

    #[test]
    fn the_delay_plays_each_tap_once_and_the_volume_keeps_the_dry_level() {
        let a = Ambience { echo: Some(Echo { left: 0.6, right: 0.3, gain: 0.5 }), reverb: true };
        let (d, vol) = a.devices(125);
        assert_eq!(d.len(), 2);
        let (k, p) = &d[0];
        assert_eq!(*k, unisynth::kind::DELAY);
        // 125 BPM: an eighth (the delay's unit) is 120 ms; 600 ms = 5 units, 300 ms = 2 units + 60 ms
        let c = |x: f32| (x * 16.0) as i32;
        let f = |x: f32| (x * 200.0) as i32;
        assert_eq!((c(p[1]), f(p[2]), c(p[3]), f(p[4])), (5, 0, 2, 60));
        assert_eq!((p[7], p[8]), (0.0, 0.0)); // no feedback, no cross
        assert!((p[9] as f64 - 1.0 / 3.0).abs() < 1e-6); // wet ½/(1 + ½): each tap at ½ of the dry
        assert_eq!(d[1].0, unisynth::kind::REVERB);
        // dry (1 − ⅓)·(1 − 0.12) made up by the track volume
        assert!((vol - 1.0 / ((2.0 / 3.0) * 0.88)).abs() < 1e-6);
        assert_eq!(Ambience::default().devices(125), (vec![], 1.0));
    }

    fn jizz() -> crate::cauldron::Call {
        crate::cauldron::load(&crate::cauldron::tests::data("patches_jizz.json")).unwrap().calls.remove(0)
    }

    #[test]
    fn the_compact_low_pass_is_one_stage_and_none_where_inaudible() {
        // Jizz record 0 (decimated by 2): its stored Nyquist 8.86 kHz natively, 17.7 kHz an octave up
        let j = jizz();
        let native = crate::cauldron::effects(&j, 0, 1.0, RATE, 125);
        let (k, n0, lat0) = (native.lowpass.unwrap().0, native.devices.len(), native.latency);
        assert_eq!(native.lp_stages, crate::cauldron::LP_STAGES);
        let mut c = native.clone();
        slim_lowpass(&mut c, 8860.0, false);
        assert_eq!((c.lowpass.map(|l| l.0), c.lp_stages, c.devices.len(), c.latency), (Some(k), 1, n0 - 1, lat0 - 1));
        assert_eq!(c.devices[..k + 1], native.devices[..k + 1]);
        // an octave up: none; a slide keeps one stage (its cut follows the slide down)
        let up = crate::cauldron::effects(&j, 0, 2.0, RATE, 125);
        let mut c = up.clone();
        slim_lowpass(&mut c, 17_720.0, false);
        assert_eq!((c.lowpass, c.lp_stages, c.devices.len(), c.latency), (None, 0, up.devices.len() - 2, up.latency - 2));
        let mut c = up.clone();
        slim_lowpass(&mut c, 17_720.0, true);
        assert_eq!(c.lp_stages, 1);
    }

    #[test]
    fn removing_a_device_shifts_the_later_automations() {
        use crate::model::{Auto, Dev};
        let d = |k: u8| Dev { kind: k, chunk: vec![] };
        let a = |device: usize| Auto { device, param: 1, points: vec![] };
        let (mut devs, mut autos) = (vec![d(64), d(65), d(68), d(67)], vec![a(0), a(1), a(2), a(3)]);
        remove_device(&mut devs, &mut autos, 1);
        assert_eq!(devs.iter().map(|d| d.kind).collect::<Vec<_>>(), [64, 68, 67]);
        assert_eq!(autos.iter().map(|a| a.device).collect::<Vec<_>>(), [0, 1, 2]);
    }

    /// Renders a phrase song (one track) to f32 frames.
    fn render(song: &crate::model::SongM) -> Vec<f32> {
        use synth_core::mix::{Env, Player, Song, DEFAULT_SUB};
        use synth_core::pool::Pool;
        use unisynth::{device::UDevice, rng::Xorshift};
        let blob = song.write().unwrap();
        let s = Song::parse(&blob).unwrap();
        let env = Env::for_song(&s, None);
        let mut mem = vec![0u8; Player::<UDevice, Xorshift>::required_pool(&s, &env, DEFAULT_SUB).unwrap()];
        let mut pool = Pool::new(&mut mem);
        let mut p = Player::<UDevice, Xorshift>::new(s, &env, &mut pool, Xorshift::new(1), DEFAULT_SUB).unwrap();
        let mut out = vec![0f32; 2 * p.length_frames() as usize];
        p.render_f32(&mut out);
        out
    }

    #[test]
    fn an_idle_clip_leaves_the_sound_unchanged_and_a_working_one_is_kept() {
        // every phrase of Stash song0 (the hot patches: comb and echo reach twice full scale) and of Jizz: a clip
        // found idle changes nothing when left out; at least one somewhere is not idle, and leaving it out changes the
        // sound
        let stash = crate::cauldron::load(&crate::cauldron::tests::data("patches_stash.json")).unwrap();
        let calls = [jizz(), stash.calls.into_iter().find(|c| c.name == "song0").unwrap()];
        let (mut idle, mut working) = (0, 0);
        for call in &calls {
            for record in 0..call.records.len() {
                let (song, _) = crate::cauldron::phrase_song(call, record, 0, RATE as i32);
                let chain = crate::cauldron::effects(call, record, 1.0, RATE, 125);
                let t = &song.tracks[0];
                let devs: Vec<_> = t.devices.iter().map(|&i| song.devices[i].clone()).collect();
                let all = clips(&chain);
                let quiet = idle_clips(&devs, &t.autos, &song.lanes[0], &all, song.tempo, song.rate, song.length);
                let before = render(&song);
                for &(i, _) in &all {
                    let (mut d, mut a) = (devs.clone(), t.autos.clone());
                    remove_device(&mut d, &mut a, i);
                    let mut s = song.clone();
                    s.devices = d;
                    s.tracks[0].devices = (0..s.devices.len()).collect();
                    s.tracks[0].autos = a;
                    let diff = render(&s).iter().zip(&before).fold(0f32, |m, (x, y)| m.max((x - y).abs()));
                    if quiet.contains(&i) {
                        idle += 1;
                        assert!(diff < 1e-3, "{} record {record}: idle clip {i} changed the sound by {diff}", call.name);
                    } else {
                        working += 1;
                        assert!(diff > 1e-3, "{} record {record}: working clip {i} changed nothing", call.name);
                    }
                }
            }
        }
        assert!(idle > 0 && working > 0, "idle {idle}, working {working}");
    }
}
