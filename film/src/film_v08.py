# Stacked v0.8.0-beta.1 feature showcase film.
# Pure visual + synthesized SFX / silent — ZERO captions, ZERO voiceover.
# Run:
#   python film/src/film_v08.py still out.png 960 2 1.8 4.8 8.0 11.2 14.0 16.8
#   python film/src/film_v08.py render film/out 3
import os
import sys
import json
import math
import time
import subprocess

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stage import *

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
V08_LAY = os.path.join(ROOT, 'layers', 'v08')
VIO_LAY = os.path.join(ROOT, 'layers', 'violet')
J8 = json.load(open(os.path.join(V08_LAY, 'layers.json'), encoding='utf8'))
TH8 = {k: v for k, v in J8['palette'].items()}
TH8['top'][3], TH8['bottom'][3] = 0.76, 0.84

VIO = (0.545, 0.482, 1.0)
CORAL = (1.0, 0.490, 0.361)
MINT = (0.184, 0.816, 0.690)
WHITE = (0.975, 0.972, 1.0)
TILE = [(0.55, 0.50, 1.0), (0.96, 0.95, 1.0), (0.90, 0.87, 1.0), (0.64, 0.42, 1.0)]
DUR = 18.0


def l8(s, mv, name, x, y, w=None, h=None, alpha=1.0, scale=1.0):
    v = J8[name]
    vw, vh = v['at'][2], v['at'][3]
    dw = w if w is not None else vw
    dh = h if h is not None else vh
    f = os.path.join(V08_LAY, v['file'])
    m = mv if scale == 1.0 else mv @ around(x + dw / 2, y + dh / 2, S(scale))
    s.pic(m, f, (x, y, dw, dh), alpha, bias=-0.35)


def glass_card(s, mv, name, cx, cy, max_w, max_h, th, alpha=1.0, scale=1.0, lift=0.0):
    v = J8[name]
    vw, vh = v['at'][2], v['at'][3]
    fit = min(max_w / vw, max_h / vh)
    dw, dh = vw * fit, vh * fit
    x, y = cx - dw / 2, cy - dh / 2 + lift
    r = max(16.0, min(28.0, float(v.get('radius', 22.0)) * fit))
    mm = mv if scale == 1.0 else mv @ around(cx, cy + lift, S(scale))
    s.glass(mm, [(x, y, dw, dh)], [r], th, alpha=alpha, lens=14)
    l8(s, mm, name, x, y, dw, dh, alpha=alpha)
    return (x, y, dw, dh)


def pointer(s, mv, x, y, k=1.2, press=0.0, alpha=1.0):
    f = 'pointer8'
    if f not in s.tx:
        q = 16
        P = [(0, 0), (0, 17.2), (4.2, 13.4), (7.0, 19.9), (10.0, 18.6), (7.3, 12.3), (12.6, 12.0)]
        W = 30 * q
        im = Image.new('L', (W, W))
        d = ImageDraw.Draw(im)
        pts = [((a + 4) * q, (c + 4) * q) for a, c in P]
        d.polygon(pts, fill=255)
        im = im.filter(ImageFilter.GaussianBlur(q * 0.75)).point(lambda v: clamp((v - 108) * 9, 0, 255))
        big = im.filter(ImageFilter.MaxFilter(17)).filter(ImageFilter.GaussianBlur(3))
        sh = im.filter(ImageFilter.GaussianBlur(q * 1.5))
        a = np.zeros((W, W, 4), 'f4')
        sh = np.roll(np.asarray(sh) / 255.0, (int(1.6 * q), int(0.5 * q)), (0, 1))
        B = np.asarray(big) / 255.0
        I = np.asarray(im) / 255.0
        a[..., 3] = 1 - (1 - sh * 0.45) * (1 - B)
        c = np.where(a[..., 3:] > 0, (I[..., None] * 1.0 + (1 - I[..., None]) * 0.10 * np.minimum(B[..., None], 1)), 0)
        a[..., :3] = c
        s.load(f, Image.fromarray((np.clip(a, 0, 1) * 255).astype('u1')).resize((W // 2, W // 2), Image.LANCZOS))
    z = k * (1 - 0.14 * press)
    s.pic(mv, f, (x - 4 * z, y - 4 * z, 30 * z, 30 * z), alpha)


def draw_mark(s, m, t, t0, title='Stacked', sub='v0.8.0-beta.1  ·  github.com/stackShamim/smooth'):
    k1, _ = spring(14, 0.65, 0, 0, 1, max(0.0, t - t0))
    nm, _ = spring(11, 0.92, 0, 0, 1, max(0.0, t - t0 - 0.25))
    w = s.word(title, 152)[1]
    full = 176 + 40 + w
    cx_ = lerp(960, 960 - full / 2 + 88, nm)
    cy_ = lerp(540, 480, nm)
    a, g = 81.0, 14.0
    for i, (ix, iy) in enumerate(((0, 0), (1, 0), (0, 1), (1, 1))):
        sz = lerp(176, a, clamp(k1 * 1.15))
        x = cx_ + (ix - 0.5) * (a + g) * clamp(k1, 0, 1.2)
        y = cy_ + (iy - 0.5) * (a + g) * clamp(k1, 0, 1.2)
        b_ = (x - sz / 2, y - sz / 2, sz, sz)
        s.glass(m, [b_], [lerp(88, a * 0.38, clamp(k1 * 1.15))], dict(top=(0, 0, 0, 0), bottom=(0, 0, 0, 0), rim=(1, 1, 1, 0.42)), lens=0, bez=14, shade=0.9, fill=(*TILE[i], 1.0), alpha=clamp((t - t0) / 0.2))
    if t > t0 + 0.22:
        u = clamp((t - t0 - 0.22) / 0.42)
        e = 1 - (1 - u) ** 3.2
        s.say(m, title, cx_ + 88 + 40, cy_ + 52, 152, WHITE, alpha=min(1, u * 2.6), blur=3.0 * (1 - e))
    if sub and t > t0 + 0.52:
        u = clamp((t - t0 - 0.52) / 0.45)
        e = 1 - (1 - u) ** 3.0
        s.say(m, sub, 960, 622 + 16 * (1 - e), 40, (0.80, 0.76, 1.0), alpha=min(1, u * 2.2), blur=2.5 * (1 - e), anchor='m')


def draw_bar_strip(s, m, th, y=1029.0, alpha=1.0):
    names = [k for k in J8 if k.startswith('bar/')]
    if not names:
        return
    for k in names:
        v = J8[k]
        x, yy, w, h = v['at']
        r = float(v.get('radius', h / 2))
        s.glass(m, [(x, y + (yy - 1029.0), w, h)], [r], th, alpha=alpha, lens=12)
        l8(s, m, k, x, y + (yy - 1029.0), w, h, alpha=alpha)


def scene_intro(s, t):
    # 0.0 - 3.2s: Stacked mark opens and glides into the live bar
    c = Cam(960, 540, lerp(1.06, 1.0, ramp(t, 0.0, 3.2, ease_out)))
    m = c.m
    s.wall(m, (-2000, -1500, 6000, 4500), 'violet', 1.2 + t * 0.25, dim=0.78)
    s.frost(18 * c.z)
    bar_in = ramp(t, 1.5, 2.3, ease_out)
    if bar_in > 0:
        s.light(m, 960, 1049, 420, VIO, 0.32 * bar_in)
        draw_bar_strip(s, m, TH8, y=lerp(1120, 1029, bar_in), alpha=bar_in)
    draw_mark(s, m, t, 0.15, 'Stacked', 'v0.8.0-beta.1')
    # Subtle pointer arrival heading toward meters
    if t > 2.2:
        u = ramp(t, 2.2, 3.1, smooth)
        pointer(s, m, lerp(1100, 404, u), lerp(680, 1030, u), 1.25, alpha=ramp(t, 2.2, 2.5))


def scene_meters(s, t):
    # 3.2 - 6.4s: Summary -> pointer click -> stillness -> Details portrait panels
    u = clamp((t - 3.2) / 3.2)
    c = Cam(lerp(900, 960, u), lerp(600, 520, u), lerp(0.98, 1.03, u))
    m = c.m
    s.wall(m, (-2000, -1500, 6000, 4500), 'violet', 2.4 + t * 0.18, dim=0.76)
    s.frost(20 * c.z)
    draw_bar_strip(s, m, TH8, y=1029, alpha=1.0)

    # Trigger click at t=4.25s, stillness until 4.60s, expand into Details
    sw = ramp(t, 4.60, 5.15, ease_out)
    if sw < 0.99:
        glass_card(s, m, 'widget-cpu', 960, 560, 480, 680, TH8, alpha=1.0 - sw, scale=lerp(0.94, 1.04, sw), lift=lerp(24, -18, sw))
    if sw > 0.01:
        s1 = ramp(t, 4.60, 5.10, ease_out)
        s2 = ramp(t, 4.74, 5.24, ease_out)
        s3 = ramp(t, 4.86, 5.36, ease_out)
        glass_card(s, m, 'cpu-detail', 440, 520, 460, 790, TH8, alpha=s1, scale=lerp(0.92, 1.0, s1), lift=lerp(36, 0, s1))
        glass_card(s, m, 'mem-detail', 960, 520, 460, 790, TH8, alpha=s2, scale=lerp(0.92, 1.0, s2), lift=lerp(36, 0, s2))
        glass_card(s, m, 'gpu-detail', 1480, 520, 460, 790, TH8, alpha=s3, scale=lerp(0.92, 1.0, s3), lift=lerp(36, 0, s3))

    if 3.3 < t < 4.9:
        px = lerp(404, 1110, ramp(t, 3.3, 4.15, smooth))
        py = lerp(1030, 340, ramp(t, 3.3, 4.15, smooth))
        press = ramp(t, 4.20, 4.26) * (1 - ramp(t, 4.30, 4.40))
        pointer(s, m, px, py, 1.25, press=press, alpha=1.0 - ramp(t, 4.55, 4.85))


def scene_dashboard(s, t):
    # 6.4 - 9.6s: Full 5-panel Hardware Dashboard Bento grid
    u = clamp((t - 6.4) / 3.2)
    c = Cam(lerp(980, 940, u), lerp(540, 505, u), lerp(0.94, 1.02, u))
    m = c.m
    s.wall(m, (-2000, -1500, 6000, 4500), 'violet', 4.1 + t * 0.22, dim=0.80)
    s.frost(22 * c.z)
    draw_bar_strip(s, m, TH8, y=1029, alpha=0.85)
    s.light(m, 960, 500, 700, VIO, 0.20)

    e = lambda d: ramp(t, 6.45 + d, 6.95 + d, ease_out)
    glass_card(s, m, 'dash-cpu', 625, 315, 1080, 460, TH8, alpha=e(0.0), scale=lerp(0.94, 1.0, e(0.0)), lift=lerp(28, 0, e(0.0)))
    glass_card(s, m, 'dash-gpu', 1505, 315, 620, 460, TH8, alpha=e(0.08), scale=lerp(0.94, 1.0, e(0.08)), lift=lerp(28, 0, e(0.08)))
    glass_card(s, m, 'dash-mem', 365, 760, 560, 390, TH8, alpha=e(0.14), scale=lerp(0.94, 1.0, e(0.14)), lift=lerp(28, 0, e(0.14)))
    glass_card(s, m, 'dash-disk', 960, 760, 560, 390, TH8, alpha=e(0.20), scale=lerp(0.94, 1.0, e(0.20)), lift=lerp(28, 0, e(0.20)))
    glass_card(s, m, 'dash-net', 1555, 760, 560, 390, TH8, alpha=e(0.26), scale=lerp(0.94, 1.0, e(0.26)), lift=lerp(28, 0, e(0.26)))


def scene_alarms_ai(s, t):
    # 9.6 - 12.6s: Coral theme — Alarms, Shutdown Timer, AI Limits
    u = clamp((t - 9.6) / 3.0)
    c = Cam(lerp(1000, 940, u), 520, lerp(0.98, 1.02, u))
    m = c.m
    th = dict(TH8, rim=(1.0, 0.85, 0.78, 0.30))
    s.wall(m, (-2000, -1500, 6000, 4500), 'coral', 8.2 + t * 0.2, dim=0.78)
    s.frost(20 * c.z)
    draw_bar_strip(s, m, th, y=1029, alpha=1.0)
    s.light(m, 960, 500, 600, CORAL, 0.20)

    e = lambda d: ramp(t, 9.65 + d, 10.15 + d, ease_out)
    glass_card(s, m, 'widget-alarms', 410, 500, 490, 650, th, alpha=e(0.0), scale=lerp(0.93, 1.0, e(0.0)), lift=lerp(28, 0, e(0.0)))
    glass_card(s, m, 'widget-shutdown', 960, 500, 490, 650, th, alpha=e(0.10), scale=lerp(0.93, 1.0, e(0.10)), lift=lerp(28, 0, e(0.10)))
    glass_card(s, m, 'widget-ai', 1510, 500, 520, 680, th, alpha=e(0.20), scale=lerp(0.93, 1.0, e(0.20)), lift=lerp(28, 0, e(0.20)))


def scene_cli_notif(s, t):
    # 12.6 - 15.4s: Mint theme — stackedctl CLI + live unified notifications & timer pill
    u = clamp((t - 12.6) / 2.8)
    c = Cam(lerp(980, 960, u), 530, lerp(0.98, 1.02, u))
    m = c.m
    th = dict(TH8, rim=(0.75, 1.0, 0.92, 0.30))
    s.wall(m, (-2000, -1500, 6000, 4500), 'mint', 12.6 + t * 0.2, dim=0.78)
    s.frost(20 * c.z)
    draw_bar_strip(s, m, th, y=1029, alpha=1.0)
    s.light(m, 960, 520, 640, MINT, 0.18)

    # Staged terminal steps k=1..4 on the left
    k = min(4, max(1, int((t - 12.6) / 0.55) + 1))
    tw, th_ = 980, 615
    tx, ty = 120, 215
    e1 = ramp(t, 12.6, 13.05, ease_out)
    s.glass(m, [(tx, ty, tw, th_)], [22], th, alpha=e1, lens=14)
    s.pic(m, os.path.join(ROOT, 'win', f'71_{k}.png'), (tx, ty, tw, th_), e1, clip=(tx, ty, tw, th_), clipr=22)

    # Causal live UI reactions on the right
    e2 = ramp(t, 12.95, 13.40, ease_out)
    e3 = ramp(t, 13.50, 13.95, ease_out)
    e4 = ramp(t, 14.05, 14.50, ease_out)
    glass_card(s, m, 'pill-timer:599.0', 1470, 300, 560, 120, th, alpha=e2, scale=lerp(0.90, 1.0, e2), lift=lerp(-18, 0, e2))
    glass_card(s, m, 'pill-toast', 1470, 455, 620, 150, th, alpha=e3, scale=lerp(0.90, 1.0, e3), lift=lerp(-18, 0, e3))
    glass_card(s, m, 'note', 1470, 650, 560, 220, th, alpha=e4, scale=lerp(0.90, 1.0, e4), lift=lerp(-18, 0, e4))


def scene_outro(s, t):
    # 15.4 - 18.0s: Stacked v0.8.0-beta.1 finale
    c = Cam(960, 540, lerp(1.04, 1.0, ramp(t, 15.4, 18.0, ease_out)))
    m = c.m
    s.wall(m, (-2000, -1500, 6000, 4500), 'violet', 16.0 + t * 0.15, dim=0.76)
    s.frost(18 * c.z)
    s.light(m, 960, 500, 520, VIO, 0.36)
    draw_mark(s, m, t, 15.5, 'Stacked', 'v0.8.0-beta.1  ·  github.com/stackShamim/smooth')


WIPES = [
    (3.05, scene_intro, scene_meters, (404, 1020), VIO, 0.55),
    (6.25, scene_meters, scene_dashboard, (960, 520), VIO, 0.55),
    (9.45, scene_dashboard, scene_alarms_ai, (1500, 700), CORAL, 0.60),
    (12.45, scene_alarms_ai, scene_cli_notif, (420, 520), MINT, 0.60),
    (15.25, scene_cli_notif, scene_outro, (960, 540), VIO, 0.60),
]


def scene(t):
    if t < 3.2:
        return scene_intro
    if t < 6.4:
        return scene_meters
    if t < 9.6:
        return scene_dashboard
    if t < 12.6:
        return scene_alarms_ai
    if t < 15.4:
        return scene_cli_notif
    return scene_outro


def paint(s, t):
    for t0, A, B, (x, y), col, d in WIPES:
        if t0 <= t < t0 + d:
            u = (t - t0) / d
            r = 2350 * (1 - (1 - u) ** 2.6)
            s.begin(s.A)
            A(s, t)
            s.begin(s.B)
            B(s, t)
            s.wipe(s.A, s.B, s.C, x, y, r, 1.05 * (1 - u) ** 0.7, col, (1 - u) ** 1.2)
            return s.C
    s.begin(s.A)
    scene(t)(s, t)
    return s.A


def frame(s, n, fps=60, sub=8, shutter=0.55, nv12=True):
    for i in range(sub):
        s.expose(paint(s, (n + (i + 0.5) / sub * shutter) / fps), sub, i == 0)
    return s.develop(n, bloom=0.38, vig=0.34, nv12=nv12)


if __name__ == '__main__':
    mode = sys.argv[1] if len(sys.argv) > 1 else 'still'
    if mode == 'still':
        out, w, cols = sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
        ts = [float(a) for a in sys.argv[5:]]
        s = Stage(w, w * 9 // 16)
        ims = [Image.fromarray(frame(s, round(t * 60), sub=4, nv12=False)) for t in ts]
        rows = (len(ims) + cols - 1) // cols
        sheet = Image.new('RGB', (cols * (w + 6) - 6, rows * (w * 9 // 16 + 6) - 6), (40, 40, 48))
        for i, im in enumerate(ims):
            sheet.paste(im, (i % cols * (w + 6), i // cols * (w * 9 // 16 + 6)))
        sheet.save(out)
        print('STILL_SAVED:', out)
    elif mode == 'render':
        outdir = sys.argv[2]
        total = round(DUR * 60)
        s = Stage(3840, 2160)
        tg = ['-colorspace', 'bt709', '-color_primaries', 'bt709', '-color_trc', 'bt709', '-color_range', 'tv']
        x = lambda crf, lv: ['-c:v', 'libx264', '-preset', 'medium', '-crf', str(crf), '-profile:v', 'high', '-level', lv, '-pix_fmt', 'yuv420p', '-threads', '6', *tg]
        p = subprocess.Popen(
            [
                'ffmpeg', '-y', '-v', 'error', '-f', 'rawvideo', '-pix_fmt', 'nv12', '-s', '3840x2160', '-r', '60', *tg, '-i', '-',
                '-filter_complex', '[0:v]split[a][b];[b]scale=1920:1080:flags=lanczos+accurate_rnd[c]',
                '-map', '[a]', *x(17, '5.2'), f'{outdir}/v08_4k_raw.mp4',
                '-map', '[c]', *x(15, '4.2'), f'{outdir}/v08_hd_raw.mp4',
            ],
            stdin=subprocess.PIPE,
        )
        t0 = time.time()
        for n in range(total):
            p.stdin.write(frame(s, n, sub=8, nv12=True))
            if n % 120 == 0:
                print(f'{n}/{total}  {(n + 1) / (time.time() - t0):.1f}/s', flush=True)
        p.stdin.close()
        rc = p.wait()
        print(f'V08_RENDER_DONE in {time.time() - t0:.0f}s (rc={rc})')
        sys.exit(rc)
