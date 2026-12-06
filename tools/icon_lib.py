"""Aptoza ikon yazı tipi için çizim yardımcıları.

Tasarım uzayı 1000x1000 birim (y aşağı). Her ikon bir canvas'a çizilir,
yüksek çözünürlüklü bitmap olarak konturlara çevrilip TrueType glifine dönüştürülür.
"""
import math
from PIL import Image, ImageDraw

K = 2                 # birim başına piksel (örnekleme)
S = 1000 * K
W = 88                # standart çizgi kalınlığı


def rad(d):
    return math.radians(d)


class G:
    def __init__(self):
        self.im = Image.new("L", (S, S), 0)
        self.d = ImageDraw.Draw(self.im)

    # ---- temel şekiller
    def poly(self, pts, v=255):
        self.d.polygon([(x * K, y * K) for x, y in pts], fill=v)

    def rect(self, x0, y0, x1, y1, r=0, v=255):
        if r > 0:
            self.d.rounded_rectangle([x0 * K, y0 * K, x1 * K, y1 * K], radius=r * K, fill=v)
        else:
            self.d.rectangle([x0 * K, y0 * K, x1 * K, y1 * K], fill=v)

    def circ(self, cx, cy, r, v=255):
        self.d.ellipse([(cx - r) * K, (cy - r) * K, (cx + r) * K, (cy + r) * K], fill=v)

    def ell(self, x0, y0, x1, y1, v=255):
        self.d.ellipse([x0 * K, y0 * K, x1 * K, y1 * K], fill=v)

    def pie(self, cx, cy, r, a0, a1, v=255):
        self.d.pieslice([(cx - r) * K, (cy - r) * K, (cx + r) * K, (cy + r) * K], a0, a1, fill=v)

    def line(self, pts, w=W, v=255, closed=False):
        p = list(pts)
        if closed:
            p = p + [p[0]]
        px = [(x * K, y * K) for x, y in p]
        self.d.line(px, fill=v, width=int(w * K), joint="curve")
        r = w * K / 2
        for x, y in px:
            self.d.ellipse([x - r, y - r, x + r, y + r], fill=v)

    def arc(self, cx, cy, r, a0, a1, w=W, v=255, n=None):
        n = n or max(12, int(abs(a1 - a0) / 4))
        pts = [(cx + r * math.cos(rad(a0 + (a1 - a0) * i / n)),
                cy + r * math.sin(rad(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]
        self.line(pts, w, v)
        return pts

    def orect(self, x0, y0, x1, y1, r=0, w=W, v=255):
        self.rect(x0, y0, x1, y1, r, v)
        self.rect(x0 + w, y0 + w, x1 - w, y1 - w, max(r - w, 0), 0 if v else 255)

    def ring(self, cx, cy, r, w=W, v=255):
        self.circ(cx, cy, r, v)
        self.circ(cx, cy, r - w, 0 if v else 255)

    def arrowhead(self, x, y, dx, dy, size=170, spread=0.62, v=255):
        n = math.hypot(dx, dy)
        dx, dy = dx / n, dy / n
        px, py = -dy, dx
        bx, by = x - dx * size, y - dy * size
        self.poly([(x, y), (bx + px * size * spread, by + py * size * spread),
                   (bx - px * size * spread, by - py * size * spread)], v)

    def arc_arrow(self, cx, cy, r, a0, a1, w=W, head=170):
        pts = self.arc(cx, cy, r, a0, a1, w)
        x, y = pts[-1]
        px, py = pts[-4]
        self.arrowhead(x + (x - px) * 0.0, y, x - px, y - py, size=head)

    def star(self, cx, cy, R, r, n=4, rot=-90, v=255):
        pts = []
        for i in range(n * 2):
            a = rad(rot + i * 180 / n)
            rr = R if i % 2 == 0 else r
            pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
        self.poly(pts, v)

    # ---- dönüşümler
    def rot90(self):
        self.im = self.im.rotate(90)
        self.d = ImageDraw.Draw(self.im)

    def flip_x(self):
        self.im = self.im.transpose(Image.FLIP_LEFT_RIGHT)
        self.d = ImageDraw.Draw(self.im)

    def rotate(self, deg):
        self.im = self.im.rotate(deg, resample=Image.BICUBIC, center=(S / 2, S / 2))
        self.im = self.im.point(lambda p: 255 if p > 127 else 0)
        self.d = ImageDraw.Draw(self.im)


def regular(cx, cy, r, n, rot=-90):
    return [(cx + r * math.cos(rad(rot + 360 * i / n)), cy + r * math.sin(rad(rot + 360 * i / n)))
            for i in range(n)]


def lens(cx, cy, hw, hh, n=48):
    top, bot = [], []
    for i in range(n + 1):
        t = -1 + 2 * i / n
        x = cx + hw * t
        h = hh * (1 - t * t) ** 0.75
        top.append((x, cy - h))
        bot.append((x, cy + h))
    return top + bot[::-1]
