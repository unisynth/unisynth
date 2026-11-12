"""Unpack a Crinkler-compressed Win32 exe (change add-receptor-import): emulates its decompressor with unicorn and dumps
the image from the section start once execution reaches the unpacked code. Ours, MIT; it runs only the exe's own
header code, no API calls (Crinkler decompresses before it imports anything).

  uv run --with unicorn tools/elevated-parity/crinkler-unpack.py <in.exe> <out.bin>

The dump starts at image base + section VA (0x410000 for Crinkler 1.x) and runs to its last non-zero byte. Crinkler
keeps its context-model hash tables inside the section's virtual size (~270 MB), so the whole virtual image is mapped:
a run takes minutes under unicorn.

Crinkler's call transform (Nucleophile, Minidisk): the unpacked code starts with a stub that turns the absolute targets
of its E8 calls back into relative ones before anything runs. The dump is taken before it runs, so `detransform` does
the same to the dump (change add-tbc-4k-songs); a dump without the stub is written as it is."""
import struct
import sys

# mov edi, edx; sub ecx, ecx; mov cl, n; mov al, 0xE8; scasb; jne; mov eax, [edi]; cwde; cmp eax, [edi]; jne;
# sub eax, edi; cwde; stosd; loop
STUB = bytes.fromhex("89d729c9b1"), bytes.fromhex("b0e8ae75fb8b07983b0775f429f898abe2ee")


def detransform(img: bytes, base: int, entry: int, start: int) -> bytes:
    """Runs Crinkler's call-detransform stub at `entry` on `img` (mapped at `base`), as the code would with edx =
    `start`: for `n` E8 bytes from `start` whose dword fits a signed 16-bit value, the dword becomes
    sign16(dword - its address). Without the stub at `entry`, `img` comes back unchanged."""
    head, tail = STUB
    e = entry - base
    if img[e:e + 5] != head or img[e + 6:e + 6 + len(tail)] != tail:
        return img
    b, n, p = bytearray(img), img[e + 5], start - base
    while n:
        while b[p] != 0xE8:
            p += 1
        p += 1
        v = int.from_bytes(b[p:p + 4], "little")
        if v != (v & 0xFFFF) - ((v & 0x8000) << 1) & 0xFFFFFFFF:
            continue
        r = (v - (base + p)) & 0xFFFF
        b[p:p + 4] = ((r - ((r & 0x8000) << 1)) & 0xFFFFFFFF).to_bytes(4, "little")
        p += 4
        n -= 1
    return bytes(b)


def main(src, out):
    from unicorn import UC_ARCH_X86, UC_HOOK_CODE, UC_MODE_32, Uc, UcError
    from unicorn.x86_const import UC_X86_REG_EDX, UC_X86_REG_EIP, UC_X86_REG_ESP
    d = open(src, "rb").read()
    pe = struct.unpack_from("<I", d, 0x3C)[0]
    ep, = struct.unpack_from("<I", d, pe + 0x28)
    ib, = struct.unpack_from("<I", d, pe + 0x34)
    so = pe + 0x18 + struct.unpack_from("<H", d, pe + 0x14)[0]
    _, vs, va, _, ra = struct.unpack_from("<8sIIII", d, so)
    size = (va + vs + 0xFFFF) & ~0xFFFF
    mu = Uc(UC_ARCH_X86, UC_MODE_32)
    mu.mem_map(ib, size)
    mu.mem_write(ib, d)  # Crinkler runs its header in place ...
    mu.mem_write(ib + va, d[ra & ~0x1FF:])  # ... and maps the file again at the section (raw pointer rounds down)
    mu.mem_map(0x7F000000, 0x100000)
    mu.reg_write(UC_X86_REG_ESP, 0x7F0FF000)
    hit = []
    unpacked = ib + va + 0x10000  # the decompressed code starts at image base + 0x20000


    def hook(uc, addr, _size, _):
        if addr >= unpacked and not hit:
            hit.append(addr)
            uc.emu_stop()


    mu.hook_add(UC_HOOK_CODE, hook)
    try:
        mu.emu_start(ib + ep, 0, count=2_000_000_000)
    except UcError as e:
        sys.exit(f"crinkler-unpack: {e} at {mu.reg_read(UC_X86_REG_EIP):#x}")
    if not hit:
        sys.exit("crinkler-unpack: never reached the unpacked code")
    img = detransform(bytes(mu.mem_read(ib + va, 0x400000)).rstrip(b"\0"), ib + va, hit[0], mu.reg_read(UC_X86_REG_EDX))
    open(out, "wb").write(img)
    print(f"{out}: entry {hit[0]:#x}, base {ib + va:#x}, {len(img)} bytes")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
