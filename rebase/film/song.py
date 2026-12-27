"""A song of the user's own game for a film of theirs: python rebase/film/song.py            the list
                                                        python rebase/film/song.py "100 Metre" out.wav [from] [seconds]
                                                        python rebase/film/song.py "100 Metre" --beats [about how many a minute]     also for a .wav of one's own
Reads media/WWiseDefault.pck (FORMATS.md, "Sounds"). The songs belong to their makers: YouTube and TikTok know them and may mark, mute or block a film with one. They never go to the repository.
"""
import struct, sys, wave
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
from paths import GAME

PACK = GAME / "media/WWiseDefault.pck"; MOVE = np.array([-1, -1, -1, -1, 2, 4, 6, 8])  # and the 89 steps of IMA
STEP = np.array([7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767])


def songs():
    """(artist and title, place in the package, size, rate) of every stereo recording that carries a name"""
    word = lambda b, o: struct.unpack_from("<I", b, o)[0]; out = []
    with open(PACK, "rb") as f:
        h = f.read(24); f.seek(24 + word(h, 12) + word(h, 16)); t = f.read(word(h, 20))
        for i in range(word(t, 0)):
            e = struct.unpack_from("<6I", t, 4 + 24 * i); at = e[4] * e[1]; f.seek(at); b = f.read(4096); o, form, mark = 12, None, ""
            while b[:4] == b"RIFF" and o + 8 <= len(b):
                kind, n = b[o:o + 4], word(b, o + 4)
                if kind == b"fmt ": form = struct.unpack_from("<HHI", b, o + 8)
                if kind == b"LIST" and (j := b.find(b"Mus_", o, o + 8 + n)) > 0: mark = b[j + 4:].split(b"\0")[0].decode("latin1").strip()
                if kind == b"data":
                    if mark and form[:2] == (2, 2): out.append((mark.replace("_", ": ", 1), at + o + 8, n, form[2]))
                    break
                o += 8 + n + (n & 1)
    return sorted(out)


def read(name):
    """The song whose name has these words in it: samples (n, 2) from -1 to 1, rate"""
    found = [s for s in songs() if name.lower() in s[0].lower()]
    if len(found) != 1: raise SystemExit(f"{len(found)} songs fit {name}")
    _, at, size, rate = found[0]
    with open(PACK, "rb") as f: f.seek(at); b = np.frombuffer(f.read(size // 72 * 72), np.uint8).reshape(-1, 36)
    x = b[:, :2].copy().view("<i2")[:, 0].astype(np.int32); i = np.minimum(b[:, 2].astype(np.int32), 88); out = np.empty((len(b), 64), np.int16); out[:, 0] = x  # every block of 36 bytes begins anew: all at once
    for j in range(63): n = b[:, 4 + j // 2] >> 4 * (j & 1) & 15; s = STEP[i]; d = (s >> 3) + (n & 1) * (s >> 2) + (n >> 1 & 1) * (s >> 1) + (n >> 2 & 1) * s; x = np.clip(np.where(n & 8, x - d, x + d), -32768, 32767); i = np.clip(i + MOVE[n & 7], 0, 88); out[:, j + 1] = x
    return out.reshape(-1, 2, 64).transpose(0, 2, 1).reshape(-1, 2).astype(np.float32) / 32768, rate


def beats(x, rate, about=None):
    """The likely tempos (beats a minute, how sure 0-1); an even grid (a minute, second of its first beat, how strong the music is on it); the beats followed one by one, for people who do not play evenly (seconds, how strong).
    From jumps of loudness in three bands; following: dynamic programming"""
    m = x.mean(1); h, w = 256, 1024; fps = rate / h; f = np.log1p(20 * np.abs(np.fft.rfft(np.lib.stride_tricks.sliding_window_view(m, w)[::h] * np.hanning(w), axis=1)))
    def jumps(low, high): a = int(low / rate * w); o = np.maximum(np.diff(f[:, a:max(int(high / rate * w), a + 1)], axis=0, prepend=f[:1, a:max(int(high / rate * w), a + 1)]), 0).sum(1); return np.maximum(o - np.convolve(o, np.ones(60) / 60, "same"), 0) / (o.std() + 1e-9)
    on = jumps(30, 150) + .6 * jumps(150, 2500) + .8 * jumps(5000, 16000); q = np.fft.rfft(on - on.mean(), 2 * len(on)); same = np.fft.irfft(np.abs(q) ** 2)[:len(on)]; same /= same[0]
    lags = np.arange(int(fps * 60 / 200), int(fps * 60 / 60)); tops = [l for l in lags[1:-1] if same[l] >= max(same[l - 1], same[l + 1])]; tempos = [(60 * fps / l, same[l]) for l in sorted(tops, key=lambda l: -same[l])[:5]]
    step = fps * 60 / (about or tempos[0][0]); d = np.arange(int(step * .6), int(step * 1.6)); price = -400 * np.log(d / step) ** 2; best, back = on.copy(), np.full(len(on), -1)
    for i in range(d[-1], len(on)):
        s = best[i - d] + price; j = s.argmax()
        if s[j] > 0: best[i] += s[j]; back[i] = i - d[j]
    last = len(on) - int(2 * step); row = [last + int(best[last:].argmax())]
    while back[row[-1]] >= 0: row.append(back[row[-1]])
    soft = np.convolve(on, np.ones(5) / 5, "same"); every = np.arange(len(on)); rough = about or tempos[0][0]; row = np.array(row[::-1]); most = (0, 0, 0)
    for wide, fine, near in ((1.5, .02, None), (.03, .002, .02)):  # the tempo and the first beat, first roughly
        for b in np.arange(-wide, wide, fine) + (most[1] or rough):
            g = fps * 60 / b; first = np.arange(0, g, 1.5) if near is None else most[2] * fps + np.arange(-near, near, .002) * fps; k = np.arange(1, int(len(on) / g) - 2) * g; k = np.interp(first[:, None] + k, every, soft).mean(1); i = k.argmax()
            if k[i] > most[0]: most = (k[i], b, first[i] / fps)
    return tempos, (most[1], most[2] + w / 2 / rate, most[0]), (row * h + w / 2) / rate, soft[row].mean()


def save(file, samples, rate):
    with wave.open(str(file), "wb") as w: w.setnchannels(2); w.setsampwidth(2); w.setframerate(rate); w.writeframes((np.clip(samples, -1, 1) * 32767).astype("<i2").tobytes())


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a: [print(f"{s[2] // 72 * 64 // s[3] // 60}:{s[2] // 72 * 64 // s[3] % 60:02} {s[0]}") for s in songs()]
    elif a[1:2] == ["--beats"]:
        if a[0].endswith(".wav"):
            with wave.open(a[0]) as w: rate = w.getframerate(); assert w.getsampwidth() == 2, "16 bits, please: ffmpeg -i song -c:a pcm_s16le song.wav"; x = np.frombuffer(w.readframes(w.getnframes()), "<i2").reshape(-1, w.getnchannels()) / 32768
        else: x, rate = read(a[0])
        tempos, (even, first, on_grid), at, on_row = beats(x, rate, float(a[2]) if len(a) > 2 else None); print("tempos that fit (a minute, how sure):", ", ".join(f"{b:.1f} ({k:.2f})" for b, k in tempos))
        print(f"even grid: {even:.3f} a minute from {first:.3f} s, strength {on_grid:.2f}; followed: {len(at)} beats, {60 / np.median(np.diff(at)):.2f} a minute, strength {on_row:.2f}")
        print("A machine plays: give the plan BPM and START from the grid" if on_grid > .6 * on_row else "People play it, the grid runs away from them: give the plan BEATS", "(strengths compared). Every 8 beats: second, loudness")
        for i in range(0, len(at), 32): print("  " + "   ".join(f"{at[j]:7.3f} {20 * np.log10(np.sqrt((x[int(at[j] * rate):int(at[min(j + 8, len(at) - 1)] * rate)] ** 2).mean()) + 1e-6) if j < len(at) - 1 else -99:4.0f} dB" for j in range(i, min(i + 32, len(at)), 8)))
        print("BEATS =", "[" + ", ".join(f"{t:.3f}" for t in at) + "]")
    else: x, rate = read(a[0]); first = int(float(a[2]) * rate) if len(a) > 2 else 0; x = x[first:first + int(float(a[3]) * rate) if len(a) > 3 else None]; save(a[1], x, rate); print(f"{len(x) / rate:.1f} s, {a[1]}")
