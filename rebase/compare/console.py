"""The console picture in the running game: the last step of the picture from the mod "PostProcess Enable", put in by the bridge only for the time of a photo.
It reads files from the game's folder and changes nothing there."""
import struct

from bridge import Problem
from paths import EXE, GAME

MOD = GAME / "PostProcess_Enable_v1.5/media/SfxMisc.fchunk"
MOOD = """local n = DSF.mood()
local function find(t, k, g) if type(t) ~= 'table' or g > 6 then return end if t[k] ~= nil then return t[k] end for _, v in pairs(t) do local r = find(v, k, g + 1) if r ~= nil then return r end end end
local o = '' for _, k in ipairs{'ppeFilmGrain', 'ppeFilmGrainThreshold', 'ppeEdgeVignette', 'ppeEdgeVignetteBorder', 'idColourGrading'} do o = o .. tostring(find(DSF.moods[n], k, 0)) .. ' ' end return o"""
GRAIN = (.371, .613)                       # where the grain starts (the game picks it at random in every frame); the same place in both programs
TABLES = 0xDE5EF0 - 0xDC9000 + 10253312    # list of the colour tables in Driver.exe


def shaders(b, vs=False):
    """All ps_3_0 (or vs_3_0) shaders of a file, in order"""
    out, o = [], 0
    while (o := b.find(b"\x00\x03\xfe\xff" if vs else b"\x00\x03\xff\xff", o)) >= 0:
        p = o + 4
        while p + 4 <= len(b):
            t = struct.unpack_from("<I", b, p)[0]
            if t == 0xFFFF: out.append(b[o:p + 4]); break
            if t & 0xFFFF == 0xFFFE: n = t >> 16 & 0x7FFF
            elif t & 0x80000000: break
            else: n = t >> 24 & 15
            p += 4 + 4 * n
        o += 4
    return out


def fnv(b):
    h = 2166136261
    for c in b: h = (h ^ c) * 16777619 & 0xFFFFFFFF
    return h


def job(lua):
    """The message for the bridge: numbers of the present mood, colour table and grain from the game's file, shaders from the mod"""
    if not MOD.exists(): raise Problem("The console picture needs the mod PostProcess_Enable_v1.5 in the game's folder.")
    ours, mod = (GAME / "media/SfxMisc.fchunk").read_bytes(), MOD.read_bytes()
    a, b = shaders(ours), shaders(mod); mine, theirs = ([x for x in dict.fromkeys(p) if x not in set(q)] for p, q in ((a, b), (b, a)))  # one pixel shader differs
    if len(mine) != 1 or len(theirs) != 1: raise Problem("SfxMisc.fchunk of the game is not clean, or this is another version of the mod.")
    mine_v, theirs_v = (shaders(p[p.index(x):p.index(x) + 8192], True)[0] for p, x in ((ours, mine[0]), (mod, theirs[0])))  # its vertex shader follows it
    grain, threshold, frame, border, number = (float(x) for x in lua(MOOD).split())
    dds = lambda id: ours.index(b"DDS ", ours.index(id)) + 128
    table = dds(EXE.read_bytes()[TABLES + int(number) * 8:][:8]); noise = dds(bytes([0, 0x13, 0x12, 3, 0x6E, 0xD5, 0x22, 0x2B]))
    return struct.pack("<2I6fI", fnv(mine[0]), fnv(mine_v), grain, threshold, frame, max(border, 1), *GRAIN, len(theirs[0])) + ours[table:table + 16384] + ours[noise:noise + 8192] + theirs[0] + theirs_v
