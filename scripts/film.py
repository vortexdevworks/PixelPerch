"""The README's short film, and the picture shown with links to the page.

    python scripts/film.py          (needs Pillow, numpy and ffmpeg; takes some minutes)
    python scripts/film.py drawn    (the same from the last drawings, in .tmp/film)

Like pictures.py: tests called `film_...` draw each moment with the app's own
code and made-up content; this moves them over a made-up wallpaper. It writes
docs/pictures/film.webp (the README) and link.png, and dist/film.mp4 to share.
"""
import functools
import glob
import math
import multiprocessing
import os
import re
import subprocess
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

from pictures import OUT, ROOT, S, TINT, floating, hanging, put, wallpaper

W, H = 900, 506  # DIP
FPS = 50  # the README's has half of them
OPEN, CLOSED = (536, 260, 28, 14), (160, 30, 15, 8)  # width, height, radius, shoulder
DOCK_UP = 8
FONT, BOLD = "segoeui.ttf", "seguisb.ttf"
SHOTS = os.path.join(ROOT, ".tmp", "film")

# When things happen (s).
START, PINS, START_OFF = 0.75, (1.45, 2.05, 2.65), 3.35
SPOT, TYPED, SPOT_OFF = 3.95, (4.4, 4.6, 4.78, 5.0), 6.05
SWITCH, SWITCH_S = 6.35, 2.52
HOME_OFF = SWITCH + SWITCH_S + 0.25
POINT, CALENDAR_AT, TYPE, SET, LEAVE = 9.85, 11.6, 12.1, 13.55, 14.45
END, STOP = 14.75, 17.4
CAPTIONS = [  # from, to, words, height (DIP)
    (SPOT + 0.35, SPOT_OFF, "Search that finds it as you type", 372),
    (SWITCH + 0.15, SWITCH + SWITCH_S - 0.2, "Alt+Tab with your live windows", 40),
    (POINT + 0.2, CALENDAR_AT, "Point at the island. It opens.", 318),
    (CALENDAR_AT + 0.1, LEAVE, "Type a reminder in your own words", 318),
]
START_K, START_AT = 0.655, (36, 40)  # Start is made for a larger screen
SPOT_K, SPOT_Y = 0.92, 62


def font(name, dip):
    return ImageFont.truetype(name, round(dip * S))


def ease(t):
    t = min(1, max(0, t))
    return t * t * (3 - 2 * t)


def fade(t, a, b, ramp=0.25):
    return ease((t - a) / ramp) * ease((b - t) / ramp)


def spring(t):
    """The island's own: 0 to 1, a little over, and back."""
    if t <= 0:
        return 0.0
    z, w = 0.82, 22.0
    d = w * math.sqrt(1 - z * z)
    return 1 - math.exp(-z * w * t) * (math.cos(d * t) + z * w / d * math.sin(d * t))


def opened(t):
    return spring(t - POINT) - spring(t - LEAVE)


# The pointer: (time, x, y) in DIP; it glides between them.
DOCK_W = 772
DOCK_X = (W - DOCK_W) / 2
PIN = lambda col, row: (START_AT[0] + (72 + 91 * col) * START_K, START_AT[1] + (228 + 90 * row) * START_K)
TAB = lambda x: ((W - OPEN[0]) / 2 + x, 21)
PATH = [
    (0.0, 470, 300), (0.2, 470, 300), (START - 0.1, DOCK_X + 30, H - 30), (START + 0.2, DOCK_X + 30, H - 30),
    (PINS[0], *PIN(1, 0)), (PINS[0] + 0.25, *PIN(1, 0)), (PINS[1], *PIN(3, 0)), (PINS[1] + 0.25, *PIN(3, 0)), (PINS[2], *PIN(4, 0)), (START_OFF, *PIN(4, 0)),
    (SPOT - 0.1, DOCK_X + 74, H - 30), (SPOT + 0.15, DOCK_X + 74, H - 30), (SPOT + 0.7, 742, 330), (HOME_OFF - 0.1, 742, 330),
    (POINT, 452, 16), (POINT + 0.5, 470, 120), (CALENDAR_AT - 0.5, 470, 120), (CALENDAR_AT - 0.1, *TAB(156)), (TYPE - 0.25, *TAB(156)), (TYPE, 395, 250), (LEAVE - 0.1, 395, 250), (END + 0.4, 640, 330), (STOP, 640, 330),
]


def pointer(t):
    for (a, ax, ay), (b, bx, by) in zip(PATH, PATH[1:]):
        if t < b:
            k = ease((t - a) / (b - a))
            return ax + (bx - ax) * k, ay + (by - ay) * k
    return PATH[-1][1:]


def arrow():
    n = 4
    img = Image.new("RGBA", (20 * S * n, 26 * S * n))
    p = [(x * S * n + 2 * S * n, y * S * n + 2 * S * n) for x, y in [(0, 0), (0, 16.5), (3.9, 12.9), (6.4, 18.6), (9.0, 17.5), (6.5, 11.9), (11.7, 11.7)]]
    ImageDraw.Draw(img).polygon(p, fill="white", outline="black", width=S * n)
    return img.resize((20 * S, 26 * S), Image.LANCZOS)


def faded(img, k):
    if k >= 0.999:
        return img
    out = img.copy()
    out.putalpha(img.getchannel("A").point(lambda v: int(v * k)))
    return out


class Drawings:
    """What the tests drew, read when it is needed."""

    def __init__(self):
        self.files = {re.fullmatch(r"(.+)-(\d+)x(\d+)\.raw", os.path.basename(f)).groups()[0]: f for f in glob.glob(os.path.join(SHOTS, "*.raw"))}

    def __contains__(self, name):
        return name in self.files

    @functools.lru_cache(maxsize=40)
    def __getitem__(self, name):
        w, h = re.search(r"-(\d+)x(\d+)\.raw$", self.files[name]).groups()
        with open(self.files[name], "rb") as raw:
            return Image.frombytes("RGBa", (int(w), int(h)), raw.read(), "raw", "BGRa").convert("RGBA")

    @functools.lru_cache(maxsize=24)
    def scaled(self, name, k):
        img = self[name]
        return img.resize((round(img.width * k), round(img.height * k)), Image.LANCZOS)


class Film:
    def __init__(self):
        self.made = Drawings()
        self.back = wallpaper(W * S, H * S)
        glass = self.back.filter(ImageFilter.GaussianBlur(30 * S))
        self.glass = Image.blend(glass, Image.new("RGB", glass.size, TINT[:3]), TINT[3] / 255)
        self.arrow = arrow()
        self.texts = {c[2]: self.words(c[2], font(BOLD, 25)) for c in CAPTIONS}
        self.beside = self.start_words()
        self.last = self.end_card()

    def words(self, text, f):
        img = Image.new("RGBA", (W * S, 60 * S))
        at = (img.width // 2, img.height // 2)
        ImageDraw.Draw(img).text(at, text, font=f, fill=(0, 0, 0, 150), anchor="mm")
        img = img.filter(ImageFilter.GaussianBlur(5 * S))
        ImageDraw.Draw(img).text(at, text, font=f, fill="white", anchor="mm")
        return img

    def start_words(self):
        """What stands beside Start."""
        img = Image.new("RGBA", (W * S, H * S))
        lines = [("Its own Start", font(BOLD, 36), 186), ("Your pins, your music,", font(FONT, 21), 232), ("your files, your day.", font(FONT, 21), 260)]
        x = 600 * S
        for shade in (True, False):
            d = ImageDraw.Draw(img)
            for text, f, y in lines:
                d.text((x, y * S), text, font=f, fill=(0, 0, 0, 150) if shade else "white", anchor="lm")
            if shade:
                img = img.filter(ImageFilter.GaussianBlur(5 * S))
        return img

    def end_card(self):
        logo = Image.open(os.path.join(ROOT, "package", "content", "Assets", "logo.png")).convert("RGBA").resize((84 * S, 84 * S), Image.LANCZOS)
        layer = Image.new("RGBA", (W * S, H * S))
        layer.paste(logo, ((layer.width - logo.width) // 2, 96 * S), logo)
        layer.alpha_composite(self.words("PixelPerch", font(BOLD, 50)), (0, 194 * S))
        layer.alpha_composite(self.words("Free and open source. 3 MB, written in Rust.", font(FONT, 23)), (0, 250 * S))
        return layer

    def on_glass(self, img, shape, at):
        n = 8  # a shadow is soft: it is made small
        small = Image.new("L", (img.width // n, img.height // n))
        small.paste(shape.resize((max(1, shape.width // n), max(1, shape.height // n))), (at[0] // n, at[1] // n + S))
        shadow = small.filter(ImageFilter.GaussianBlur(14 * S / n)).point(lambda v: int(v * 0.35)).resize(img.size, Image.BICUBIC)
        img.paste((0, 0, 0), mask=shadow)
        mask = Image.new("L", img.size)
        mask.paste(shape, at)
        img.paste(self.glass, mask=mask)

    def pieces(self, img, name, k, at, came, from_):
        """Start or Search: pieces of glass that spring from `from_` (DIP) to
        their place; `came` is how far they are, 0 to 1 and a little over."""
        if came <= 0.02:
            return
        strong = min(1.0, came * 1.4)
        size = k * (0.86 + 0.14 * came)
        # At rest and on the way in only a few sizes: they are kept.
        size = round(size * 400) / 400
        drawn, shape = self.made.scaled(name, size), self.made.scaled(name + "-shape", size).getchannel("A")
        full = self.made[name]
        cx, cy = at[0] * S + full.width * k / 2, at[1] * S + full.height * k / 2
        cx += (from_[0] * S - cx) * 0.16 * (1 - min(1, came))
        cy += (from_[1] * S - cy) * 0.16 * (1 - min(1, came))
        corner = (round(cx - drawn.width / 2), round(cy - drawn.height / 2))
        if strong < 0.999:
            shape, drawn = shape.point(lambda v: int(v * strong)), faded(drawn, strong)
        self.on_glass(img, shape, corner)
        img.paste(drawn, corner, drawn)

    def start(self, img, t):
        came = spring((t - START) * 0.9) - ease((t - START_OFF) / 0.13)
        if t < START or came <= 0:
            return
        lit = sum(t >= p - 0.12 for p in PINS)
        half = lit and t < PINS[lit - 1] - 0.02
        self.pieces(img, f"film-start-{2 * lit + (0 if half else 1):03}", START_K, START_AT, came, (DOCK_X + 30, H - 30))
        beside = faded(self.beside, fade(t, START + 0.25, START_OFF, 0.25))
        img.paste(beside, (0, 0), beside)

    def spot(self, img, t):
        came = spring((t - SPOT) * 0.9) - ease((t - SPOT_OFF) / 0.13)
        if t < SPOT or came <= 0:
            return
        name = f"film-spot-{sum(t >= a for a in TYPED):03}"
        x = (W - self.made[name].width / S * SPOT_K) / 2
        self.pieces(img, name, SPOT_K, (x, SPOT_Y), came, (DOCK_X + 74, H - 30))

    def switch(self, img, t):
        """Alt+Tab over everything, darkened; at the end its window is there."""
        dark = ease((t - SWITCH) / 0.11) * (1 - ease((t - SWITCH - SWITCH_S + 0.16) / 0.12))
        if dark > 0.01:
            img.paste(Image.blend(img, Image.new("RGB", img.size), 0.56 * dark))
        if not SWITCH <= t < HOME_OFF:
            return
        last = max(int(n[-3:]) for n in self.made.files if n.startswith("film-switch-"))
        drawn = self.made[f"film-switch-{min(last, int((t - SWITCH) * 50 + 0.01)):03}"]
        drawn = faded(drawn, 1 - ease((t - SWITCH - SWITCH_S) / 0.25))
        img.paste(drawn, (0, 0), drawn)

    def content(self, t):
        """What the open island shows, and how strongly (0 to 1)."""
        shown = ease((t - POINT - 0.09) / 0.16) * (1 - ease((t - LEAVE) / 0.09))
        if t < CALENDAR_AT:
            return f"film-music-{int(t * 25) % 35:03}", shown
        typed = 22 if t >= SET else min(21, max(0, int((t - TYPE) / (SET - 0.25 - TYPE) * 21)))
        return f"film-calendar-{typed:03}", shown * ease((t - CALENDAR_AT) / 0.16)

    def island(self, img, t):
        k = opened(t)
        w, h, r, s = (round((a + (b - a) * k) * S) for a, b in zip(CLOSED, OPEN))
        shape = hanging(w, h, r, s)
        x = (img.width - shape.width) // 2
        self.on_glass(img, shape, (x, 0))
        layer = Image.new("RGBA", shape.size)
        rest = (1 - ease((t - POINT) / 0.09)) if t < LEAVE else ease((t - LEAVE - 0.09) / 0.16)
        for name, k in [("closed", rest), self.content(t)]:
            if k > 0.01 and name in self.made:
                picture = self.made[name]
                layer.paste(faded(picture, k), ((layer.width - picture.width) // 2, 0))
        layer.putalpha(Image.fromarray(np.minimum(np.asarray(layer.getchannel("A")), np.asarray(shape))))
        img.paste(layer, (x, 0), layer)

    def dock(self, img):
        drawn = self.made["film-dock-000"]
        at = ((img.width - drawn.width) // 2, img.height - DOCK_UP * S - drawn.height)
        self.on_glass(img, floating(drawn.width, drawn.height, 14 * S), at)
        img.paste(drawn, at, drawn)

    def frame(self, t):
        img = self.back.copy()
        self.dock(img)
        self.island(img, t)
        self.start(img, t)
        self.spot(img, t)
        self.switch(img, t)
        for a, b, text, y in CAPTIONS:
            k = fade(t, a, b)
            if k > 0.01:
                words = faded(self.texts[text], k)
                img.paste(words, (0, y * S), words)
        k = fade(t, END, STOP - 0.05, 0.3)
        if k > 0.01:
            last = faded(self.last, k)
            img.paste(last, (0, 0), last)
        x, y = pointer(t)
        # The keyboard changes windows, not the mouse.
        seen = 1 - fade(t, SWITCH - 0.1, HOME_OFF, 0.15)
        if seen > 0.01:
            a = faded(self.arrow, seen)
            img.paste(a, (round((x - 2) * S), round((y - 2) * S)), a)
        return img


def link_picture(made):
    """1280x640, as GitHub asks for."""
    img = wallpaper(1280, 640)
    smaller = lambda i, k: i.resize((round(i.width * k), round(i.height * k)), Image.LANCZOS)
    d = made["tab-music"]
    shape = smaller(hanging(d.width, d.height, 28 * S, 14 * S), 0.62)
    put(img, smaller(d, 0.62), shape, ((1280 - shape.width) // 2, 0))
    d = smaller(made["dock"], 0.8)
    put(img, d, floating(d.width, d.height, 22), ((1280 - d.width) // 2, 640 - d.height - 18))
    for text, f, y in [("PixelPerch", ImageFont.truetype(BOLD, 76), 404), ("Island, dock, Start, Search and Alt+Tab for Windows", ImageFont.truetype(FONT, 33), 474)]:
        soft = Image.new("RGBA", img.size)
        ImageDraw.Draw(soft).text((640, y), text, font=f, fill=(0, 0, 0, 170), anchor="mm")
        soft = soft.filter(ImageFilter.GaussianBlur(10))
        ImageDraw.Draw(soft).text((640, y), text, font=f, fill="white", anchor="mm")
        img.paste(soft, (0, 0), soft)
    img.save(os.path.join(OUT, "link.png"), optimize=True)


def encode(fps, *how):
    size = f"{W * S}x{H * S}"
    return subprocess.Popen(["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", size, "-r", str(fps), "-i", "-", *how], stdin=subprocess.PIPE)


@functools.lru_cache(maxsize=1)
def film():
    return Film()


def one(i):
    return film().frame(i / FPS).tobytes()


def draw():
    os.makedirs(SHOTS, exist_ok=True)
    for f in glob.glob(os.path.join(SHOTS, "*.raw")):
        os.remove(f)
    # Not together: some of the pictures are in other languages, and the
    # language is one for all tests that run.
    for tests in [["film_calendar", "film_music", "film_dock", "film_start", "film_alt_tab"], ["picture_music", "picture_dock", "picture_closed", "picture_alt_tab"]]:
        subprocess.run(["cargo", "test", "--quiet", "--", *tests, "--include-ignored", "--test-threads=1"], cwd=ROOT, env={**os.environ, "NP_SHOTS": SHOTS}, check=True)


def main():
    if len(sys.argv) == 1:
        draw()
    link_picture(Drawings())
    if len(sys.argv) == 3:  # python scripts/film.py at 3.2: one moment, to look at
        return film().frame(float(sys.argv[2])).save(os.path.join(SHOTS, "moment.png"))
    os.makedirs(os.path.join(ROOT, "dist"), exist_ok=True)
    mp4 = encode(FPS, "-vf", "scale=1800:-2", "-c:v", "libx264", "-crf", "17", "-preset", "slow", "-pix_fmt", "yuv420p", "-movflags", "+faststart", os.path.join(ROOT, "dist", "film.mp4"))
    webp = encode(FPS // 2, "-vf", f"scale={W}:-1:flags=lanczos", "-c:v", "libwebp_anim", "-quality", "82", "-compression_level", "6", "-loop", "0", os.path.join(OUT, "film.webp"))
    with multiprocessing.Pool(6) as pool:
        for i, raw in enumerate(pool.imap(one, range(round(STOP * FPS)), chunksize=8)):
            mp4.stdin.write(raw)
            if i % 2 == 0:
                webp.stdin.write(raw)
    for to in (mp4, webp):
        to.stdin.close()
        if to.wait() != 0:
            raise SystemExit("ffmpeg failed")


if __name__ == "__main__":
    main()
