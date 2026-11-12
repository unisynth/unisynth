"""Engine records of the Quad intros (change add-poespack-softsynth, design D3/D6): what each generated sample's
generator was given, read from the emulator at the generator's entry. Patch data only: parameters, the track's steps
and the state the call starts from (f32 values as their u32 bit patterns). No tables, code or sample data.

    h = Hooks(Theta); h.install(emu)      hooks the generator entries; h.records: module offset -> (engine, record)

`Pure` (add-poespack-softsynth task 2.3) is the later build: its voice renders into a float buffer, a comb stage runs
over the buffer, and the inline generators are described by forms like Theta's pads. Its records are keyed by the
sample's output position (the XM window starts before it: `skip` is negative) and carry `tables: 2`.
"""
import struct

from unicorn.x86_const import UC_X86_REG_EAX as UC_EAX, UC_X86_REG_EIP as UC_EIP, UC_X86_REG_ESP as UC_ESP


class Theta:
    """Addresses in Theta's unpacked image (object 1 at 0x10000)."""
    voice = 0x132fb
    out_ptr = 0x186770        # output index into the module buffer (+0x4000 header)
    out_base = 0x4000
    track = 0x186768
    track_table = 0x31a40     # per track 0x33 bytes: 17 notes, 17 gate %, 17 slide flags
    rng = 0x5a70c             # two words: high, low
    # voice parameters
    step_len, steps = 0x5a754, 0x5a75c
    integrator, clip_bias, mode = 0x5a740, 0x5a741, 0x5a742
    res, rise, slide, base = 0x5a7e4, 0x5a77c, 0x5a790, 0x5a7e0
    ratios, gains, noise = (0x5a7bc, 0x5a7c0, 0x5a7c4), (0x5a7a8, 0x5a7ac, 0x5a7b0), 0x5a7b8
    fourth_ratio, fourth_gain = 0x5a7c8, 0x5a7b4
    lfo_depth, lfo_rate = 0x5a7a0, 0x5a79c
    # state carried into a call
    state = dict(out=0x5a764, vel=0x5a76c, prev=0x5a7d4, input=0x5a7d0, cutoff=0x5a784, phase=0x5a7cc)
    # tables
    saw, square, osc, fourth, lfo = 0x5c7e8, 0x5b7e8, (0x5e7e8, 0x5f7e8, 0x607e8), 0x124ce8, 0x617e8
    # pads and chirp: hook sites -> (sample, event). The loop forms are each instrument's own design (patch data,
    # transcribed from the program's loops); the values they start from are read at the hooks.
    pad_sites = {
        0x121d9: (6, 'partial'), 0x1226e: (6, 'post'),                       # 20 saw partials, sine vibrato
        0x123a7: (8, 'partial'), 0x123f7: (8, 'phase'), 0x1249d: (8, 'post'),  # 5 square partials, noise vibrato
        0x1258c: (4, 'post'),                                                 # 15 saw harmonics, closed form
    }
    pad_forms = {
        6: dict(wave='saw', partials=20, law='accum', div=500.0, base=4.0, mul=2.0, vibrato='sine', filter=False),
        8: dict(wave='square', partials=5, law='accum', div=200.0, base=8.0, mul=1.0, vibrato='noise',
                noise_shift=8, noise_scale=20, filter=True, rise=0.0001,
                # its vibrato loop writes one entry past the vibrato table, onto the sum's frame 0: that frame starts
                # from the last vibrato value (the post filter's starting output) and holds only the last partial
                first_frame_overflow=True),
        4: dict(wave='saw', partials=15, law='closed', div=110.0, base=4.0, index_mul=2, vibrato=None, filter=True,
                rise=0.0),
    }
    pad_frames = 50001
    post = dict(mode=0x5a742, res=0x5a7e4, cut=0x5a780, gain=0x5a7a8)
    chirp_site = 0x12ff5
    chirp = dict(frames=5000, vel=0x5a76c, phase=0x5a7d0, gain=0x5a788)


def _f(e, a):
    return e.dword(a)


def _byte(e, a):
    return e.mu.mem_read(a, 1)[0]


def _wave(e, a, t):
    tab = bytes(e.mu.mem_read(a, 4096))
    if tab == bytes(e.mu.mem_read(t.saw, 4096)):
        return 'saw'
    if tab == bytes(e.mu.mem_read(t.square, 4096)):
        return 'square'
    if tab == bytes(4096):
        return 'zero'
    raise SystemExit(f'oscillator table at {a:#x} is neither saw, square nor zero')


def _lfo(e, t, frames):
    """The cutoff's low-frequency table over the phrase: silent, or the sine fill with the depth and rate left in
    their globals (the sign from its first non-depth entry). The reference renderer checks every entry."""
    raw = bytes(e.mu.mem_read(t.lfo, 4 * frames))
    if raw == bytes(len(raw)):
        return None
    depth, rate = _f(e, t.lfo_depth), _f(e, t.lfo_rate)
    vals = struct.unpack(f'<{frames}f', raw)
    d = struct.unpack('<f', struct.pack('<I', depth))[0]
    sign = next((1 if v > d else -1 for v in vals if v != d), 1)
    return {'depth': depth, 'rate': rate, 'sign': sign}


def phrase_record(e, t=Theta):
    track = e.dword(t.track)
    steps, step_len = e.dword(t.steps), e.dword(t.step_len)
    fourth = _wave(e, t.fourth, t)
    if fourth != 'zero' and _f(e, t.fourth_gain) != 0:
        raise SystemExit(f'voice call with a non-silent fourth table ({fourth})')
    hi, lo = struct.unpack('<2H', e.mu.mem_read(t.rng, 4))
    return {
        'kind': 'phrase',
        'step_len': step_len, 'steps': steps,
        'mode': _byte(e, t.mode), 'integrator': _byte(e, t.integrator), 'clip_bias': _byte(e, t.clip_bias),
        'res': _f(e, t.res), 'rise': _f(e, t.rise), 'slide': _f(e, t.slide), 'base': _f(e, t.base),
        'waves': [_wave(e, a, t) for a in t.osc],
        'ratios': [_f(e, a) for a in t.ratios], 'gains': [_f(e, a) for a in t.gains], 'noise': _f(e, t.noise),
        'lfo': _lfo(e, t, steps * step_len),
        'track': list(e.mu.mem_read(t.track_table + track * 0x33, 0x33)),
        'state': {**{k: _f(e, a) for k, a in t.state.items()}, 'rng': hi << 16 | lo},
    }


def _f32(bits):
    return struct.unpack('<f', struct.pack('<I', bits))[0]


def _bits(x):
    return struct.unpack('<I', struct.pack('<f', x))[0]


def _rng(e, t):
    hi, lo = struct.unpack('<2H', e.mu.mem_read(t.rng, 4))
    return hi << 16 | lo


def harmonic_fit(table, n, k):
    """A single cycle of `n` entries as its mean and its `k` strongest harmonics (DFT), f32 bit patterns; entries
    `n` and `n + 1` (read only when the phase lands exactly on the wrap) kept as they are. The engine rebuilds entry i as
    floor(dc + Σ amp·cos(2π·h·i/n + phase) + 0.5)."""
    import cmath, math
    x = table[:n]
    X = [sum(x[i] * cmath.exp(-2j * math.pi * h * i / n) for i in range(n)) / n for h in range(n // 2)]
    top = sorted(sorted(range(1, n // 2), key=lambda h: -abs(X[h]))[:k])
    return {'length': n, 'dc': _bits(X[0].real),
            'harmonics': [[h, _bits(2 * abs(X[h])), _bits(cmath.phase(X[h]))] for h in top],
            'tail': table[n:n + 2]}


class Hooks:
    """Engine records by module offset, captured at the generators' entries."""

    def __init__(self, t=Theta):
        self.t, self.records = t, {}

    def match(self, at):
        """The call whose output starts nearest to module offset `at` within the class's window `at - start` (Theta:
        0..63, the XM window starts inside the call; Pure: -255..255, it starts before the output); None if none."""
        lo, hi = getattr(self.t, 'window', (0, 64))
        g = [s for s in self.records if lo <= at - s < hi]
        return min(g, key=lambda s: abs(at - s)) if g else None

    def install(self, emu):
        t = self.t
        if hasattr(t, 'install'):
            t.install(self, emu)
            return

        def voice(em):
            at = em.dword(t.out_ptr) - t.out_base
            self.records[at] = ('phrase-voice', phrase_record(em, t))
        emu.on(t.voice, voice)

        def pad_event(ins, what):
            def hook(em):
                at = em.dword(t.out_ptr) - t.out_base
                if at not in self.records:
                    form = dict(t.pad_forms[ins])
                    if form['law'] == 'accum':
                        form.update(div=_bits(form['div']), base=_bits(form['base']), mul=_bits(form['mul']))
                    else:
                        form.update(div=_bits(form['div']), base=_bits(form['base']))
                    self.records[at] = ('additive-pad', {'kind': 'pad', 'frames': t.pad_frames, **form,
                                                         'gain': em.dword(t.post['gain']), 'list': []})
                r = self.records[at][1]
                if what == 'partial':
                    k = em.dword(t.steps)
                    assert k == len(r['list']) + 1, f'pad {ins}: partial {k} out of order'
                    if r['vibrato'] == 'sine':
                        r['depth'] = em.dword(t.lfo_depth)
                        r['list'].append({'rate': em.dword(t.lfo_rate), 'phase': em.dword(t.state['phase'])})
                    else:
                        r['vib_res'], r['vib_cut'] = em.dword(t.post['res']), em.dword(t.post['cut'])
                        r['list'].append({'rng': _rng(em, t), 'out': em.dword(t.state['out']),
                                          'vel': em.dword(t.state['vel'])})
                elif what == 'phase':
                    r['list'][-1]['phase'] = em.dword(t.state['phase'])
                else:
                    r['post'] = {'mode': _byte(em, t.post['mode']), 'clip_bias': _byte(em, t.clip_bias),
                                 'res': em.dword(t.post['res']), 'cut': em.dword(t.post['cut']),
                                 'out': em.dword(t.state['out']), 'vel': em.dword(t.state['vel']),
                                 'prev': em.dword(t.state['prev'])}
            return hook
        for addr, (ins, what) in getattr(t, 'pad_sites', {}).items():
            emu.on(addr, pad_event(ins, what))

        def chirp(em):
            at = em.dword(t.out_ptr) - t.out_base
            c = t.chirp
            self.records[at] = ('sine-chirp', {'kind': 'chirp', 'frames': c['frames'], 'vel': em.dword(c['vel']),
                                               'phase': em.dword(c['phase']), 'gain': em.dword(c['gain'])})
        if hasattr(t, 'chirp_site'):
            emu.on(t.chirp_site, chirp)


def _tf(x):
    """Store to f32, truncating toward zero (the intro runs the FPU in chop mode)."""
    f = struct.unpack('<f', struct.pack('<f', x))[0] if abs(x) < 3.4e38 else x
    if abs(f) > abs(x):
        f = struct.unpack('<f', struct.pack('<I', struct.unpack('<I', struct.pack('<f', f))[0] - 1))[0]
    return f


class Pure:
    """Addresses in Pure's unpacked image (object 1 at 0x10000). The voice (0x13599) renders a whole phrase into the
    float buffer at 0x1c9888; the comb stage (random delays 0x13abe, one fixed delay 0x13c53) then runs over that
    buffer in place and writes the sample. The voice ends in a comb round of its own (its output goes to a stale
    position and is overwritten), then the caller runs the sample's comb round: `comb.pre` holds the first round's
    delays. Inline generators in the main routine (0x110de) fill the same buffer."""
    window = (-256, 256)
    voice = 0x13599
    voice_ret = 0x13746          # return address of the voice's own comb round
    out_site = 0x11098           # end of the output-position routine: eax = position in the module buffer
    out_base = 0x4000
    comb_sites = {0x13abe: 'random', 0x13c53: 'fixed'}
    delay_site = 0x13b51         # the random comb stored a pass's delay: eax
    noise_site = 0x111c5         # the first draw of the noise table: the LCG state it starts from
    # voice parameters
    track, track_table = 0x350288, 0x26b10   # 0x33 bytes a track: 17 notes, 17 gate %, 17 slide flags
    rng = 0x9983c
    step_len, steps = 0x99858, 0x99860
    mode, bias, max_cutoff = 0x99849, 0x99848, 0x9984a
    integrator, res, rise, slide, base = 0x998b0, 0x998f0, 0x9988c, 0x9989c, 0x998ec
    ratios, gains, noise = (0x998cc, 0x998d0, 0x998d4), (0x998b8, 0x998bc, 0x998c0), 0x998c8
    fourth_ratio, fourth_gain = 0x998d8, 0x998c4
    lfo_table, lfo_depth, lfo_rate = 0xa4908, 0x998a8, 0x998a4
    osc = (0xa0908, 0xa1908, 0xa2908)
    tables = dict(sine=0x99908, cos=0x9a908, square=0x9b908, saw=0x9c908)
    data_table = 0x9f908         # the embedded waveform (int32 entries), see `stacks['g1']`
    fit_harmonics = 8            # harmonics kept by `harmonic_fit` (27.7 dB SNR on the cycle's 1008 entries)
    state = dict(out=0x99874, vel=0x9987c, prev=0x998e8, input=0x998e4, cutoff=0x99894, phase=0x998dc)
    comb = dict(passes=0x99868, div=0x9986c, gain=0x998f4)
    # inline generators: hook site (once a partial / once a generator) -> name
    sites = {0x113aa: 'g1', 0x11559: 'g2', 0x116ae: 'g3', 0x11876: 'g4', 0x11abd: 'g5', 0x11dfb: 'sine-mix',
             0x12e3c: 'noise-burst', 0x1304f: 'chirp'}
    # The loop forms are each generator's own design (patch data transcribed from the program's loops; f32 constants
    # are written as numbers here and stored as u32 bit patterns, f64 constants stay numbers). The values the loops
    # start from are read at the hook sites.
    #   filtered stack: per partial n a filter (mode 0) over `tab[phase] * gain` (the phase carried across partials or
    #   reset), the phase step `sine[(pos // (pos_div * n)) & 1023] / vib_div + (n / vib_n + 1) * vib_mul`, the phase
    #   wrapped by `wrap_sub` above `wrap_limit`; the filter output is added to the buffer at `pos`.
    stacks = {
        'g1': dict(form='filtered', tab='data', partials=[1, 3, 5, 7, 9], cutoff=1.3, res=1.2, gain=0.34, phase='carry',
                   pos_div=5, vib_div=8000.0, vib_n=503.0, vib_mul=1.0, wrap_limit=1008.0, wrap_sub=-1008.0),
        'g2': dict(form='filtered', tab='saw', partials=list(range(1, 11)), cutoff=4.0, res=1.6, gain=0.0, phase='reset',
                   ramp=1.2e-05, ramp_to=0.2, pos_div=5, vib_div=5320.0, vib_n=433.0, vib_mul=12.0,
                   wrap_limit=10230.0, wrap_sub=-10230.0),
        'g3': dict(form='filtered', tab='saw', partials=list(range(1, 11)), cutoff=4.0, res=1.6, gain=0.2, phase='carry',
                   pos_div=5, vib_div=3000.0, vib_n=600.0, vib_mul=6.0, wrap_limit=10240.0, wrap_sub=-10240.0),
        'g4': dict(form='filtered', tab='saw', partials=list(range(1, 26)), cutoff=5.0, res=1.04, gain=0.2, phase='carry',
                   pos_div=10, vib_div=4000.0, vib_n=500.0, vib_mul=3.0, wrap_limit=10230.0, wrap_sub=-10230.0),
        #   LFO stack: per partial n a sine table of `fill` entries (depth `depth`, rate `n * rate_mul`) is filled with
        #   the phase restarting at 0; the phase left by the fill carries on as the partial's phase, and steps by
        #   `((1 + lfo[pos]) / lfo_div + add) * (n / div + 1)`; `tab[phase] * gain` is added to the buffer, no filter.
        'g5': dict(form='lfo', tab='saw', partials=list(range(1, 21)), fill=300000, depth=20.0, rate_mul=0.1, gain=0.3,
                   div=500.0, lfo_div=1000.0, add=4.0),
    }
    stack_frames = 50001          # every stack runs the buffer positions 0..50000
    stack_f32 = ('cutoff', 'res', 'gain', 'vib_div', 'vib_n', 'vib_mul', 'wrap_limit', 'wrap_sub', 'depth', 'div',
                 'lfo_div', 'add')
    #   sine mix: five reads of the sine table at 1, 1.02, 0.98, 4 and 7 times one phase (gains 1, 0.2, 0.33, 0.45,
    #   0.6), the phase stepping by 32, through a filter (mode 0) whose cutoff rises by 0.0005 a frame up to 8; the
    #   buffer takes half the filter output.
    sine_mix = dict(frames=30000, cutoff=1.2, res=1.3)
    #   noise burst: four runs of the noise table through a differentiating filter (mode 2), the gain falling by
    #   0.996 a frame from each run's start value, the filter carrying over; runs end at positions 500, 1000, 1500
    #   and 2000 (the end position is also the next run's first position).
    noise_burst = dict(res=1.1, segments=[(6.0, 6.0, 500), (10.0, 6.2, 1000), (14.0, 6.4, 1500), (18.0, 6.6, 2000)])
    #   chirp: 3000 frames of a cosine whose phase step is 1/v with v rising by 0.0003 a frame, and a gain falling by
    #   0.0004 a frame while positive.
    chirp = dict(frames=3000, vel_step=0.0003, gain_step=-0.0004)

    @staticmethod
    def install(h, emu):
        PureHooks(h, emu)


def _mem(e, a, n):
    return bytes(e.mu.mem_read(a, n))


def _f32s(e, a, n):
    return list(struct.unpack(f'<{n}f', _mem(e, a, 4 * n)))


def _bits32(x):
    return struct.unpack('<I', struct.pack('<f', x))[0]


def _pure_wave(e, a, t):
    tab = _mem(e, a, 4096)
    for name, at in t.tables.items():
        if tab == _mem(e, at, 4096):
            return name
    raise SystemExit(f'oscillator table at {a:#x} is none of the sine, cosine, square, saw tables')


def _pure_lfo(e, t, n):
    """The cutoff's low-frequency table over the phrase: silent (None), or `lfo[i] = tab[int(ph) & 1023] / 128 *
    (sign * depth) + depth` with `ph += rate` from `phase0`, found by trying the tables, signs and start phases and
    checking all `n` entries bit for bit."""
    raw = _mem(e, t.lfo_table, 4 * n)
    if raw == bytes(len(raw)):
        return None
    vals = struct.unpack(f'<{n}f', raw)
    depth, rate = e.dword(t.lfo_depth), e.dword(t.lfo_rate)
    d, r = struct.unpack('<f', struct.pack('<I', depth))[0], struct.unpack('<f', struct.pack('<I', rate))[0]
    for name, at in t.tables.items():
        tab = _f32s(e, at, 1024)
        for sign in (1, -1):
            for p0 in (0.0, 1024.0):
                ph, ok = p0, True
                for v in vals:
                    if _tf(tab[int(ph) & 0x3ff] * 0.0078125 * (d * sign) + d) != v:
                        ok = False
                        break
                    ph = _tf(r + ph)
                if ok:
                    return {'tab': name, 'depth': depth, 'rate': rate, 'sign': sign, 'phase0': _bits32(p0)}
    raise SystemExit('LFO table matches no sine/cosine/square/saw form')


def pure_voice_record(e, t=Pure):
    track = e.dword(t.track)
    steps, step_len = e.dword(t.steps), e.dword(t.step_len)
    if e.dword(t.fourth_gain) != 0:
        raise SystemExit('voice call with a non-silent fourth table')
    hi, lo = struct.unpack('<2H', e.mu.mem_read(t.rng, 4))
    return {
        'kind': 'phrase', 'tables': 2, 'filter_set': 2,
        'frames': steps * step_len + 1, 'step_len': step_len, 'steps': steps,
        'mode': _byte(e, t.mode), 'max_cutoff': _byte(e, t.max_cutoff), 'integrator_div': _f(e, t.integrator),
        'res': _f(e, t.res), 'rise': _f(e, t.rise), 'slide': _f(e, t.slide), 'base': _f(e, t.base),
        'waves': [_pure_wave(e, a, t) for a in t.osc],
        'ratios': [_f(e, a) for a in t.ratios], 'gains': [_f(e, a) for a in t.gains], 'noise': _f(e, t.noise),
        'lfo': _pure_lfo(e, t, steps * step_len),
        'track': list(e.mu.mem_read(t.track_table + track * 0x33, 0x33)),
        'state': {**{k: _f(e, a) for k, a in t.state.items()}, 'rng': hi << 16 | lo},
    }


class PureHooks:
    """Collects Pure's records: the generator that fills the buffer (the voice, or an inline generator at its hook
    site), then the position the output routine returns (the record's key), then the comb passes."""

    def __init__(self, h, emu):
        self.h, self.t = h, Pure
        self.cur = None            # the pending generator: (engine, record), set before the output position is known
        self.stacks = {}           # name -> hits so far (first hit sets the start phase)
        self.pre = None            # the voice's own comb round, waiting for its sample's position
        self.comb = None           # the list the random comb's delays go to
        self.last = None           # the record finalized at the last output position
        self.key = None            # and its key
        self.seed = None
        t = self.t
        emu.on(t.voice, self.voice)
        for a in t.comb_sites:
            emu.on(a, self.comb_entry)
        emu.on(t.delay_site, lambda em: self.comb.append(em.reg(UC_EAX)))
        emu.on(t.out_site, self.out)
        emu.on(t.noise_site, self.noise)
        for a, name in t.sites.items():
            emu.on(a, lambda em, name=name: self.site(em, name))

    def voice(self, em):
        self.cur = ('phrase-voice', pure_voice_record(em))

    def noise(self, em):
        if self.seed is None:       # the table's first draw: the LCG state the program was seeded with
            self.seed = _rng(em, self.t)

    def comb_entry(self, em):
        t, c = self.t, self.t.comb
        kind = t.comb_sites[em.reg(UC_EIP)]
        ret = em.dword(em.reg(UC_ESP))
        n, div, gain = em.dword(c['passes']), em.dword(c['div']), em.dword(c['gain'])
        length = em.dword(t.step_len) * em.dword(t.steps)
        if ret == t.voice_ret:
            self.comb = self.pre = {'gain': gain, 'length': length, 'n': n, 'passes': []}
            self.comb = self.pre['passes']
            return
        r = self.last
        assert r is not None, 'a comb round before any sample'
        comb = {'kind': kind, 'gain': gain, 'length': length, 'bias': _byte(em, t.bias), 'passes': []}
        if self.pre is not None:
            p, self.pre = self.pre, None
            assert (p['gain'], p['length'], p['n']) == (gain, length, n), 'the voice round differs from the sample round'
            comb['pre'] = p['passes']
        if kind == 'fixed':
            comb['passes'] = [div] * n
        else:
            self.comb = comb['passes']
        r['comb'] = comb
        assert r['frames'] == length + 1, f'comb length {length} on a {r["frames"]}-frame record'

    def out(self, em):
        pos = em.reg(UC_EAX) - self.t.out_base
        self.key = pos
        if self.cur is None:
            return
        engine, rec = self.cur
        self.cur = None
        self.h.records[pos] = (engine, rec)
        self.last = rec

    def site(self, em, name):
        t = self.t
        if name == 'chirp':
            c = t.chirp
            self.h.records[self.key] = ('sine-chirp', {
                'kind': 'chirp', 'tables': 2, 'frames': c['frames'], 'vel': em.dword(t.state['vel']),
                'vel_step': c['vel_step'], 'gain': em.dword(0x99880), 'gain_step': c['gain_step'],
                'phase': em.dword(t.state['input'])})
            return
        if name == 'sine-mix':
            c = t.sine_mix
            assert em.dword(t.step_len) * em.dword(t.steps) == c['frames'], 'sine mix length'
            self.cur = ('sine-mix', {'kind': 'sine-mix', 'tables': 2, 'frames': c['frames'] + 1,
                                     'cutoff': _bits32(c['cutoff']), 'res': _bits32(c['res']),
                                     'state': {k: em.dword(t.state[k]) for k in ('out', 'vel', 'phase')}})
            return
        if name == 'noise-burst':
            c = t.noise_burst
            assert self.seed is not None
            self.cur = ('noise-burst', {
                'kind': 'noise-burst', 'tables': 2, 'frames': em.dword(t.step_len) * em.dword(t.steps) + 1,
                'noise_seed': self.seed,
                'res': _bits32(c['res']), 'vel': em.dword(t.state['vel']),
                'segments': [[_bits32(g), _bits32(k), e] for g, k, e in c['segments']],
                'state': {'prev': em.dword(t.state['prev'])}})
            return
        form = dict(t.stacks[name])
        n = self.stacks[name] = self.stacks.get(name, 0) + 1
        assert n <= len(form['partials']), f'{name}: partial {n} beyond the form'
        if n > 1:
            return
        form['wrap_limit_value'] = form.get('wrap_limit', 0)
        for k in t.stack_f32:
            if k in form:
                form[k] = _bits32(form[k])
        form['name'] = name
        form['frames'] = t.stack_frames
        if form['form'] == 'filtered':
            form['phase0'] = em.dword(t.state['phase'])
        if name == 'g1':
            # the program's embedded single cycle, approximated by a few harmonics (user decision, add-poespack-softsynth
            # D9): the record carries the formula, never the table
            table = [struct.unpack('<i', _mem(em, t.data_table + 4 * i, 4))[0] for i in range(1024)]
            form['tab'] = harmonic_fit(table, int(form['wrap_limit_value']), t.fit_harmonics)
        form.pop('wrap_limit_value', None)
        if self.cur is None:
            self.cur = ('partial-stack', {'kind': 'partials', 'tables': 2, 'frames': t.stack_frames, 'stacks': []})
        self.cur[1]['stacks'].append(form)
