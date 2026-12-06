import sys, os, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from icon_lib import *
import numpy as np, cv2, json
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

ICONS = {}
def icon(f):
    ICONS[f.__name__] = f
    return f

def speaker(g, x=0):
    g.poly([(110 + x, 390), (270 + x, 390), (460 + x, 200), (460 + x, 800), (270 + x, 610), (110 + x, 610)])

# ---------------- medya
@icon
def rec(g): g.circ(500, 500, 300)
@icon
def dot(g): g.circ(500, 500, 230)
@icon
def pause(g): g.rect(250, 170, 430, 830, 35); g.rect(570, 170, 750, 830, 35)
@icon
def play(g): g.poly([(270, 130), (270, 870), (880, 500)])
@icon
def stop(g): g.rect(200, 200, 800, 800, 80)
@icon
def skip_start(g): g.rect(150, 170, 270, 830, 30); g.poly([(850, 170), (850, 830), (340, 500)])
@icon
def reverse(g): g.poly([(490, 200), (490, 800), (110, 500)]); g.poly([(890, 200), (890, 800), (510, 500)])
@icon
def mic(g):
    g.rect(360, 100, 640, 560, 140); g.arc(500, 470, 235, 0, 180, 80)
    g.line([(500, 705), (500, 820)], 80); g.line([(340, 850), (660, 850)], 80)
@icon
def mic_off(g):
    mic(g); g.line([(180, 120), (820, 880)], W + 110, 0); g.line([(180, 120), (820, 880)], 90)
@icon
def mic2(g): mic(g); g.rotate(35)
@icon
def vol(g):
    speaker(g, -40); g.arc(420, 500, 200, -50, 50, 80); g.arc(420, 500, 350, -50, 50, 80)
@icon
def vol_low(g): speaker(g, -40); g.arc(420, 500, 230, -50, 50, 85)
@icon
def vol_off(g):
    speaker(g, -50); g.line([(600, 380), (860, 620)], 90); g.line([(860, 380), (600, 620)], 90)
@icon
def headphones(g):
    g.arc(500, 520, 340, 180, 360, W); g.rect(120, 500, 300, 840, 70); g.rect(700, 500, 880, 840, 70)
@icon
def wave(g):
    for x, h in zip([130, 250, 370, 490, 610, 730, 850], [160, 380, 640, 300, 560, 260, 120]):
        g.rect(x - 42, 500 - h / 2, x + 42, 500 + h / 2, 42)
@icon
def silence(g):
    for x, h in zip([130, 250, 370, 490, 610, 730, 850], [300, 560, 200, 30, 30, 200, 480]):
        g.rect(x - 42, 500 - h / 2, x + 42, 500 + h / 2, 42)
@icon
def level(g):
    for x in (160, 360, 560, 760): g.rect(x - 55, 230, x + 55, 800, 40)
@icon
def denoise(g):
    g.line([(110, 500), (170, 330), (230, 670), (290, 350), (350, 650), (410, 450), (470, 500), (890, 500)], 70)
@icon
def wavy(g):
    g.line([(110 + 780 * i / 60, 500 + 230 * math.sin(i / 60 * 4 * math.pi)) for i in range(61)], 85)
@icon
def echo(g):
    g.circ(190, 500, 95)
    for r in (230, 380, 530): g.arc(190, 500, r, -42, 42, 70)
@icon
def compress(g):
    g.line([(500, 110), (500, 330)], 80); g.arrowhead(500, 480, 0, 1, 190)
    g.line([(500, 890), (500, 670)], 80); g.arrowhead(500, 520, 0, -1, 190)
    g.line([(110, 500), (890, 500)], 60)
@icon
def bolt(g): g.poly([(580, 90), (220, 560), (470, 560), (400, 910), (790, 400), (540, 400)])
@icon
def gauge(g):
    g.arc(500, 600, 380, 180, 360, W); g.line([(500, 600), (690, 400)], 80); g.circ(500, 600, 90)

# ---------------- dosya
@icon
def file_new(g):
    g.line([(230, 110), (590, 110), (780, 300), (780, 890), (230, 890)], 80, closed=True)
    g.line([(590, 120), (590, 300), (770, 300)], 70)
    g.line([(500, 520), (500, 760)], 80); g.line([(380, 640), (620, 640)], 80)
@icon
def folder(g):
    g.rect(110, 190, 430, 380, 50); g.rect(110, 290, 890, 810, 70)
@icon
def folder_open(g):
    g.line([(130, 800), (130, 200), (400, 200), (490, 310), (790, 310), (790, 470)], 80)
    g.poly([(250, 480), (910, 480), (780, 810), (110, 810)])
@icon
def save(g):
    g.line([(140, 140), (730, 140), (860, 270), (860, 860), (140, 860)], 80, closed=True)
    g.rect(320, 140, 630, 390); g.rect(280, 560, 720, 860, 20)
@icon
def save_as(g):
    save(g); g.circ(760, 760, 235, 0); g.circ(760, 760, 180)
    g.line([(760, 670), (760, 850)], 60, 0); g.line([(670, 760), (850, 760)], 60, 0)
@icon
def export(g):
    g.line([(130, 560), (130, 870), (870, 870), (870, 560)], 85)
    g.line([(500, 700), (500, 260)], 85); g.arrowhead(500, 90, 0, -1, 230, 0.85)
@icon
def import_(g):
    g.line([(130, 560), (130, 870), (870, 870), (870, 560)], 85)
    g.line([(500, 120), (500, 560)], 85); g.arrowhead(500, 740, 0, 1, 230, 0.85)
@icon
def trash(g):
    g.line([(170, 270), (830, 270)], 85); g.line([(380, 270), (380, 130), (620, 130), (620, 270)], 75)
    g.line([(260, 360), (740, 360), (700, 870), (300, 870)], 80, closed=True)
    g.line([(430, 480), (430, 750)], 65); g.line([(570, 480), (570, 750)], 65)

# ---------------- timeline araçları
def film_body(g):
    g.rect(110, 190, 890, 810, 70)
    g.rect(320, 290, 680, 710, 0, 0)
    for y in (255, 455, 655):
        g.rect(160, y, 240, y + 90, 0, 0); g.rect(760, y, 840, y + 90, 0, 0)
@icon
def clip(g): film_body(g)
@icon
def clip_add(g):
    film_body(g); g.circ(770, 770, 235, 0); g.circ(770, 770, 180)
    g.line([(770, 680), (770, 860)], 60, 0); g.line([(680, 770), (860, 770)], 60, 0)
@icon
def music(g):
    g.circ(320, 730, 160); g.line([(450, 730), (450, 190)], 85)
    g.poly([(450, 160), (850, 270), (850, 450), (450, 340)])
@icon
def text(g):
    g.rect(130, 150, 870, 320, 30); g.rect(420, 150, 580, 860, 30)
@icon
def font(g):
    g.line([(100, 860), (330, 140), (560, 860)], 90); g.line([(190, 640), (470, 640)], 80)
    g.ring(720, 690, 130, 70); g.line([(850, 570), (850, 860)], 70)
@icon
def subtitle(g):
    g.rect(110, 160, 890, 700, 110); g.poly([(260, 660), (260, 880), (500, 660)])
    g.line([(280, 350), (720, 350)], 65, 0); g.line([(280, 500), (590, 500)], 65, 0)
@icon
def shape(g):
    g.orect(110, 110, 570, 570, 40, 80); g.circ(640, 640, 300, 0); g.circ(640, 640, 235)
@icon
def transition(g):
    g.orect(100, 180, 620, 700, 50, 80); g.rect(360, 290, 910, 840, 60, 0); g.rect(410, 340, 890, 820, 40)
@icon
def split(g):
    g.line([(500, 100), (500, 900)], 85)
    for s in (-1, 1):
        g.line([(500 + s * 100, 500), (500 + s * 300, 500)], 85)
        g.arrowhead(500 + s * 430, 500, s, 0, 200, 0.85)
@icon
def detach(g):
    g.orect(90, 260, 400, 560, 40, 65)
    g.line([(420, 410), (520, 410)], 70); g.arrowhead(590, 410, 1, 0, 150, 0.9)
    g.circ(540, 730, 100); g.line([(640, 730), (640, 450)], 70)
    g.poly([(640, 430), (880, 500), (880, 620), (640, 550)])
@icon
def scissors(g):
    g.line([(230, 110), (650, 690)], 85); g.line([(770, 110), (350, 690)], 85)
    g.ring(300, 790, 110, 65); g.ring(700, 790, 110, 65)
@icon
def pencil(g):
    g.poly([(620, 150), (850, 380), (390, 840), (160, 610)]); g.poly([(160, 640), (360, 840), (95, 905)])
    g.line([(540, 230), (770, 460)], 40, 0)
@icon
def brush(g):
    g.poly([(780, 100), (910, 230), (560, 600), (430, 470)]); g.poly([(430, 500), (560, 630), (330, 690)])
    g.line([(100, 860), (230, 760), (350, 880), (480, 790), (600, 870)], 70)
@icon
def eye(g):
    g.poly(lens(500, 500, 400, 250)); g.poly(lens(500, 500, 320, 170), 0); g.circ(500, 500, 120)
@icon
def pin(g):
    g.circ(500, 380, 270); g.poly([(260, 520), (740, 520), (500, 900)]); g.circ(500, 380, 100, 0)
@icon
def tracks(g):
    g.rect(110, 170, 580, 310, 60); g.rect(330, 430, 890, 570, 60); g.rect(110, 690, 700, 830, 60)
@icon
def layers(g):
    g.poly([(500, 110), (890, 290), (500, 470), (110, 290)])
    g.line([(110, 500), (500, 680), (890, 500)], 80); g.line([(110, 700), (500, 880), (890, 700)], 80)
@icon
def proxy(g):
    g.orect(110, 160, 890, 840, 60, 75); g.rect(110, 500, 520, 840, 60); g.rect(110, 160, 890, 840, 60, 0)
    g.orect(110, 160, 890, 840, 60, 75); g.rect(110, 500, 500, 840, 30)
@icon
def image(g):
    g.orect(110, 150, 890, 850, 70, 75); g.poly([(190, 770), (400, 440), (560, 650), (660, 530), (810, 770)])
    g.circ(680, 340, 75)
@icon
def rect_o(g): g.orect(120, 210, 880, 790, 50, 90)
@icon
def circle_o(g): g.ring(500, 500, 380, 90)
@icon
def diag(g): g.line([(170, 830), (830, 170)], 100)
@icon
def clapper(g):
    g.rect(110, 400, 890, 870, 50); g.poly([(110, 330), (140, 160), (890, 260), (850, 420)])
    for x in (300, 500, 700): g.line([(x, 190 + (x - 300) * 0.1), (x - 50, 420)], 55, 0)
@icon
def cam(g):
    g.rect(100, 260, 650, 740, 90); g.poly([(690, 430), (900, 290), (900, 710), (690, 570)])
@icon
def monitor(g):
    g.orect(100, 140, 900, 700, 70, 80); g.line([(500, 720), (500, 830)], 80); g.line([(310, 860), (690, 860)], 80)
@icon
def camera(g):
    g.rect(100, 260, 900, 820, 90); g.poly([(320, 270), (390, 150), (610, 150), (680, 270)])
    g.circ(500, 540, 215, 0); g.circ(500, 540, 150)
@icon
def shot(g):
    for sx in (0, 1):
        for sy in (0, 1):
            x0, y0 = (130, 130) if not sx and not sy else (870 if sx else 130, 870 if sy else 130)
            dx, dy = (1 if not sx else -1), (1 if not sy else -1)
            g.line([(x0, y0 + dy * 250), (x0, y0), (x0 + dx * 250, y0)], 90)
    g.circ(500, 500, 140)
@icon
def webcam(g):
    g.ring(500, 410, 320, 85); g.circ(500, 410, 120); g.line([(500, 740), (500, 840)], 80); g.line([(320, 870), (680, 870)], 80)
@icon
def region(g):
    for (x0, y1, x1, y2) in [(130, 130, 390, 130), (610, 130, 870, 130), (130, 870, 390, 870), (610, 870, 870, 870)]:
        g.line([(x0, y1), (x1, y2)], 85)
    for (x0, y1, x1, y2) in [(130, 130, 130, 390), (870, 130, 870, 390), (130, 610, 130, 870), (870, 610, 870, 870)]:
        g.line([(x0, y1), (x1, y2)], 85)
    g.circ(500, 500, 70)
@icon
def fullscreen(g):
    for (x, y, dx, dy) in [(120, 120, 1, 1), (880, 120, -1, 1), (120, 880, 1, -1), (880, 880, -1, -1)]:
        g.line([(x, y + dy * 280), (x, y), (x + dx * 280, y)], 90)
@icon
def size_s(g): g.orect(110, 110, 890, 890, 60, 55); g.rect(400, 400, 600, 600, 20)
@icon
def size_m(g): g.orect(110, 110, 890, 890, 60, 55); g.rect(300, 300, 700, 700, 30)
@icon
def search(g): g.ring(420, 420, 310, 90); g.line([(650, 650), (870, 870)], 115)
@icon
def zoom_in(g):
    search(g); g.line([(420, 270), (420, 570)], 70); g.line([(270, 420), (570, 420)], 70)
@icon
def target(g):
    g.ring(500, 500, 310, 80); g.circ(500, 500, 100)
    for (a, b, c, d) in [(500, 70, 500, 230), (500, 770, 500, 930), (70, 500, 230, 500), (770, 500, 930, 500)]:
        g.line([(a, b), (c, d)], 80)
@icon
def sparkle(g):
    g.star(420, 580, 360, 80, 4); g.star(790, 220, 170, 40, 4)
@icon
def wand(g):
    g.line([(150, 870), (600, 420)], 120); g.star(690, 310, 260, 60, 4)
@icon
def cursor(g): g.poly([(230, 100), (230, 810), (410, 640), (540, 910), (670, 850), (540, 590), (790, 570)])
@icon
def drop(g): g.circ(500, 620, 270); g.poly([(500, 90), (265, 500), (735, 500)])
@icon
def keyboard(g):
    g.orect(90, 230, 910, 770, 70, 75)
    for i in range(5): g.rect(210 + i * 120, 340, 280 + i * 120, 410)
    for i in range(3): g.rect(210 + i * 120, 480, 280 + i * 120, 550)
    g.rect(330, 620, 670, 680)
@icon
def broadcast(g):
    g.circ(500, 500, 95)
    for r in (230, 380):
        g.arc(500, 500, r, -45, 45, 70); g.arc(500, 500, r, 135, 225, 70)
@icon
def home(g):
    g.line([(100, 510), (500, 150), (900, 510)], 90)
    g.line([(210, 430), (210, 860), (790, 860), (790, 430)], 80); g.rect(430, 590, 570, 860)
@icon
def palette(g):
    g.circ(500, 500, 400)
    for x, y in [(310, 380), (500, 280), (690, 380), (300, 600)]: g.circ(x, y, 65, 0)
    g.circ(690, 740, 130, 0)
@icon
def sliders(g):
    for y, x in ((250, 330), (500, 660), (750, 430)):
        g.line([(110, y), (890, y)], 65); g.circ(x, y, 150, 0); g.circ(x, y, 95)
@icon
def faders(g):
    for x, y in ((250, 330), (500, 650), (750, 430)):
        g.line([(x, 110), (x, 890)], 65); g.circ(x, y, 150, 0); g.circ(x, y, 95)
@icon
def rgb(g):
    for x, y in ((500, 330), (330, 620), (670, 620)): g.ring(x, y, 250, 65)
@icon
def curve(g):
    g.line([(130, 130), (130, 870), (890, 870)], 80)
    g.line([(250, 730), (400, 650), (540, 430), (700, 350), (860, 170)], 80)
@icon
def cube(g):
    g.line(regular(500, 500, 400, 6), 75, closed=True)
    g.line([(155, 300), (500, 500), (845, 300)], 65); g.line([(500, 500), (500, 900)], 65)
@icon
def snow(g):
    for a in (0, 60, 120):
        g.line([(500 + 400 * math.cos(rad(a)), 500 + 400 * math.sin(rad(a))),
                (500 - 400 * math.cos(rad(a)), 500 - 400 * math.sin(rad(a)))], 80)
@icon
def sun(g):
    g.circ(500, 500, 190)
    for k in range(8):
        a = rad(k * 45)
        g.line([(500 + 290 * math.cos(a), 500 + 290 * math.sin(a)), (500 + 410 * math.cos(a), 500 + 410 * math.sin(a))], 80)
@icon
def moon(g): g.circ(480, 500, 380); g.circ(650, 380, 330, 0)
@icon
def rainbow(g):
    for r in (390, 270, 150): g.arc(500, 730, r, 180, 360, 75)
@icon
def contrast(g): g.ring(500, 500, 390, 80); g.pie(500, 500, 300, -90, 90)
@icon
def bw(g):
    g.orect(110, 110, 890, 890, 60, 60); g.rect(110, 110, 500, 500); g.rect(500, 500, 890, 890)
@icon
def bulb(g):
    g.circ(500, 380, 290); g.rect(380, 640, 620, 720, 30); g.rect(400, 770, 600, 850, 40)
@icon
def tag(g): g.poly([(120, 250), (640, 250), (900, 500), (640, 750), (120, 750)]); g.circ(280, 500, 75, 0)
@icon
def hash_(g):
    g.line([(390, 120), (330, 880)], 75); g.line([(670, 120), (610, 880)], 75)
    g.line([(110, 360), (890, 360)], 75); g.line([(110, 650), (890, 650)], 75)
@icon
def user(g): g.circ(500, 300, 200); g.ell(150, 560, 850, 1160); g.rect(0, 880, 1000, 1000, 0, 0)
@icon
def youtube(g): g.rect(80, 220, 920, 780, 200); g.poly([(410, 340), (410, 660), (680, 500)], 0)
@icon
def code(g):
    g.line([(330, 230), (110, 500), (330, 770)], 85); g.line([(670, 230), (890, 500), (670, 770)], 85)
    g.line([(570, 150), (430, 850)], 75)
@icon
def book(g):
    g.poly([(100, 230), (470, 290), (470, 870), (100, 810)]); g.poly([(900, 230), (530, 290), (530, 870), (900, 810)])
@icon
def list_(g):
    for y in (250, 500, 750): g.circ(150, y, 60); g.line([(290, y), (880, y)], 70)
@icon
def star5(g): g.star(500, 540, 430, 180, 5)
@icon
def gear(g):
    g.circ(500, 500, 300)
    for k in range(8):
        a = k * 45
        c, s = math.cos(rad(a)), math.sin(rad(a))
        px, py = -s, c
        g.poly([(500 + c * 250 + px * 80, 500 + s * 250 + py * 80), (500 + c * 400 + px * 80, 500 + s * 400 + py * 80),
                (500 + c * 400 - px * 80, 500 + s * 400 - py * 80), (500 + c * 250 - px * 80, 500 + s * 250 - py * 80)])
    g.circ(500, 500, 120, 0)
@icon
def help_(g):
    g.ring(500, 500, 390, 80); g.arc(500, 400, 115, 180, 450, 80); g.line([(500, 515), (500, 590)], 80); g.circ(500, 735, 55)
@icon
def info(g):
    g.ring(500, 500, 390, 80); g.circ(500, 300, 58); g.line([(500, 440), (500, 730)], 85)
@icon
def warn(g):
    g.line([(500, 130), (900, 830), (100, 830)], 85, closed=True); g.line([(500, 390), (500, 600)], 85); g.circ(500, 725, 58)
@icon
def check(g): g.line([(140, 540), (400, 790), (870, 230)], 115)
@icon
def check_circle(g): g.circ(500, 500, 400); g.line([(270, 510), (440, 680), (740, 340)], 95, 0)
@icon
def cross(g): g.line([(180, 180), (820, 820)], 105); g.line([(820, 180), (180, 820)], 105)
@icon
def plus(g): g.line([(500, 130), (500, 870)], 105); g.line([(130, 500), (870, 500)], 105)
@icon
def minus(g): g.line([(130, 500), (870, 500)], 105)
@icon
def hourglass(g):
    g.line([(200, 130), (800, 130)], 80); g.line([(200, 870), (800, 870)], 80)
    g.poly([(250, 150), (750, 150), (520, 500), (750, 850), (250, 850), (480, 500)])
    g.poly([(390, 250), (610, 250), (500, 420)], 0)
@icon
def clock(g):
    g.ring(500, 500, 390, 80); g.line([(500, 500), (500, 260)], 80); g.line([(500, 500), (670, 600)], 80)
@icon
def timer(g):
    g.ring(500, 570, 320, 80); g.rect(410, 90, 590, 180, 30); g.line([(500, 180), (500, 250)], 70)
    g.line([(500, 570), (620, 430)], 80); g.line([(780, 330), (850, 260)], 75)
@icon
def refresh(g):
    g.arc_arrow(500, 500, 300, 200, 340, 85, 190); g.arc_arrow(500, 500, 300, 20, 160, 85, 190)
@icon
def convert(g):
    g.line([(120, 340), (700, 340)], 85); g.arrowhead(900, 340, 1, 0, 230, 0.9)
    g.line([(880, 660), (300, 660)], 85); g.arrowhead(100, 660, -1, 0, 230, 0.9)
@icon
def merge(g):
    g.line([(150, 140), (500, 480)], 85); g.line([(850, 140), (500, 480)], 85); g.line([(500, 480), (500, 700)], 85)
    g.arrowhead(500, 900, 0, 1, 230, 0.85)
@icon
def undo(g):
    g.line([(320, 150), (130, 340), (320, 530)], 95)
    g.line([(150, 340), (580, 340)], 95); g.arc(580, 560, 220, -90, 90, 95); g.line([(580, 780), (300, 780)], 95)
@icon
def redo(g): undo(g); g.flip_x()
@icon
def reset(g): g.arc_arrow(500, 500, 320, -40, -300, 90, 200)
@icon
def arrow_up(g): g.line([(500, 880), (500, 140)], 100); g.line([(210, 430), (500, 140), (790, 430)], 100)
@icon
def arrow_down(g): g.line([(500, 120), (500, 860)], 100); g.line([(210, 570), (500, 860), (790, 570)], 100)
@icon
def arrow_left(g): g.line([(880, 500), (140, 500)], 100); g.line([(430, 210), (140, 500), (430, 790)], 100)
@icon
def arrow_right(g): g.line([(120, 500), (860, 500)], 100); g.line([(570, 210), (860, 500), (570, 790)], 100)
@icon
def chevron_down(g): g.line([(200, 360), (500, 660), (800, 360)], 110)
@icon
def chevron_right(g): g.line([(360, 200), (660, 500), (360, 800)], 110)
@icon
def align_left(g):
    for y, w in ((220, 740), (410, 470), (600, 740), (790, 470)): g.rect(130, y - 40, 130 + w, y + 40, 40)
@icon
def align_center(g):
    for y, w in ((220, 740), (410, 470), (600, 740), (790, 470)): g.rect(500 - w / 2, y - 40, 500 + w / 2, y + 40, 40)
@icon
def align_right(g):
    for y, w in ((220, 740), (410, 470), (600, 740), (790, 470)): g.rect(870 - w, y - 40, 870, y + 40, 40)
@icon
def align_top(g): g.rect(110, 110, 890, 190, 40); g.rect(260, 260, 400, 870, 40); g.rect(600, 260, 740, 640, 40)
@icon
def align_mid(g): g.rect(110, 460, 890, 540, 40); g.rect(260, 150, 400, 850, 40); g.rect(600, 290, 740, 710, 40)
@icon
def align_bot(g): g.rect(110, 810, 890, 890, 40); g.rect(260, 130, 400, 740, 40); g.rect(600, 360, 740, 740, 40)
def corner(g, x, y):
    g.orect(110, 110, 890, 890, 60, 60); g.circ(x, y, 105)
@icon
def corner_tl(g): corner(g, 300, 300)
@icon
def corner_tr(g): corner(g, 700, 300)
@icon
def corner_bl(g): corner(g, 300, 700)
@icon
def corner_br(g): corner(g, 700, 700)
@icon
def corner_c(g): corner(g, 500, 500)
@icon
def resize(g):
    g.line([(560, 140), (860, 140), (860, 440)], 85); g.line([(140, 560), (140, 860), (440, 860)], 85)
    g.line([(260, 740), (740, 260)], 85)

# ---------------- geçiş efektleri
def frame(g): g.orect(110, 190, 890, 810, 60, 60)
@icon
def fade(g):
    for i, h in enumerate((700, 560, 420, 280, 140)): g.rect(130 + i * 160, 500 - h / 2, 130 + i * 160 + 110, 500 + h / 2, 30)
@icon
def dissolve(g):
    for x, y, r in [(200, 220, 70), (440, 180, 55), (700, 240, 80), (300, 440, 90), (560, 470, 60), (790, 500, 70),
                    (180, 740, 60), (420, 760, 85), (680, 770, 60)]: g.circ(x, y, r)
def wipe(g, box):
    frame(g); g.rect(*box)
@icon
def wipe_l(g): wipe(g, (110, 190, 450, 810))
@icon
def wipe_r(g): wipe(g, (550, 190, 890, 810))
@icon
def wipe_u(g): wipe(g, (110, 560, 890, 810))
@icon
def wipe_d(g): wipe(g, (110, 190, 890, 440))
@icon
def pixels(g):
    for i in range(3):
        for j in range(3):
            if (i + j) % 2 == 0: g.rect(130 + i * 260, 130 + j * 260, 130 + i * 260 + 230, 130 + j * 260 + 230)
@icon
def spiral(g):
    pts = [(500 + (30 + 370 * t) * math.cos(t * 5 * math.pi), 500 + (30 + 370 * t) * math.sin(t * 5 * math.pi)) for t in [i / 90 for i in range(91)]]
    g.line(pts, 75)
@icon
def slice_h(g):
    for i, (a, b) in enumerate(((110, 700), (300, 890), (110, 700), (300, 890))): g.rect(a, 150 + i * 190, b, 150 + i * 190 + 140, 30)
@icon
def bars_h(g):
    for i in range(4): g.rect(110, 150 + i * 195, 890, 150 + i * 195 + 130, 30)
@icon
def bars_v(g):
    for i in range(4): g.rect(150 + i * 195, 110, 150 + i * 195 + 130, 890, 30)
@icon
def flash(g): g.star(500, 500, 430, 190, 8, -90)
@icon
def circle_crop(g): frame(g); g.circ(500, 500, 190)
@icon
def rect_crop(g): frame(g); g.rect(330, 340, 670, 660, 20)
@icon
def circle_open(g): g.ring(500, 500, 390, 70); g.circ(500, 500, 130)
@icon
def circle_close(g): g.circ(500, 500, 390); g.circ(500, 500, 140, 0)
@icon
def vert_open(g):
    g.line([(500, 130), (500, 870)], 75); g.line([(340, 300), (140, 500), (340, 700)], 85); g.line([(660, 300), (860, 500), (660, 700)], 85)
@icon
def vert_close(g):
    g.line([(500, 130), (500, 870)], 75); g.line([(140, 300), (340, 500), (140, 700)], 85); g.line([(860, 300), (660, 500), (860, 700)], 85)
@icon
def horz_open(g): vert_open(g); g.rot90()
@icon
def horz_close(g): vert_close(g); g.rot90()
@icon
def diag_tl(g): frame(g); g.poly([(110, 190), (560, 190), (110, 640)])
@icon
def diag_tr(g): frame(g); g.poly([(890, 190), (440, 190), (890, 640)])
@icon
def diag_bl(g): frame(g); g.poly([(110, 810), (560, 810), (110, 360)])
@icon
def diag_br(g): frame(g); g.poly([(890, 810), (440, 810), (890, 360)])
@icon
def blur(g): g.ring(500, 500, 400, 40); g.ring(500, 500, 270, 60); g.circ(500, 500, 130)
@icon
def squeeze_h(g):
    frame(g); g.line([(240, 400), (380, 500), (240, 600)], 70); g.line([(760, 400), (620, 500), (760, 600)], 70)
@icon
def squeeze_v(g): squeeze_h(g); g.rot90()
@icon
def perspective(g):
    g.orect(110, 110, 890, 890, 20, 60); g.orect(330, 330, 670, 670, 10, 55)
    for (a, b, c, d) in ((130, 130, 340, 340), (870, 130, 660, 340), (130, 870, 340, 660), (870, 870, 660, 660)):
        g.line([(a, b), (c, d)], 50)

# ---------------- PDF / anlatım modülü
@icon
def pdf(g):
    g.line([(230, 110), (590, 110), (780, 300), (780, 890), (230, 890)], 80, closed=True)
    g.line([(590, 120), (590, 300), (770, 300)], 70)
    for y in (480, 620, 760): g.line([(370, y), (640, y)], 65)
@icon
def hand(g):
    g.rect(270, 430, 730, 880, 110)
    for x, top in ((270, 220), (400, 130), (530, 150), (660, 250)): g.rect(x, top, x + 100, 560, 50)
    g.rect(110, 470, 330, 640, 80); g.rotate(0)
@icon
def laser(g):
    g.circ(500, 500, 130)
    for k in range(8):
        a = rad(k * 45 + 22)
        g.line([(500 + 250 * math.cos(a), 500 + 250 * math.sin(a)), (500 + 400 * math.cos(a), 500 + 400 * math.sin(a))], 70)
@icon
def highlighter(g):
    g.poly([(600, 110), (880, 390), (560, 710), (280, 430)]); g.poly([(280, 460), (530, 710), (350, 790), (180, 620)])
    g.line([(120, 890), (560, 890)], 90)
@icon
def spotlight(g):
    g.ring(500, 500, 380, 75); g.circ(500, 500, 150)
    for x, y in ((130, 130), (770, 130), (130, 770), (770, 770)): g.rect(x, y, x + 100, y + 100, 25)
@icon
def board(g):
    g.orect(110, 130, 890, 720, 50, 80); g.line([(230, 880), (770, 880)], 85)
    g.line([(270, 420), (420, 330), (520, 470), (700, 350)], 65)
@icon
def grid(g):
    for x in (130, 540):
        for y in (130, 540): g.rect(x, y, x + 330, y + 330, 50)
@icon
def fit_w(g):
    g.orect(110, 150, 890, 850, 50, 70); g.line([(270, 500), (730, 500)], 70)
    g.arrowhead(220, 500, -1, 0, 150, 0.9); g.arrowhead(780, 500, 1, 0, 150, 0.9)
@icon
def fit_page(g):
    for (x, y, dx, dy) in [(120, 120, 1, 1), (880, 120, -1, 1), (120, 880, 1, -1), (880, 880, -1, -1)]:
        g.line([(x, y + dy * 250), (x, y), (x + dx * 250, y)], 85)
    g.rect(340, 270, 660, 730, 30)
@icon
def present(g):
    g.orect(100, 140, 900, 700, 60, 80); g.poly([(420, 290), (420, 550), (650, 420)])
    g.line([(500, 720), (500, 830)], 80); g.line([(310, 860), (690, 860)], 80)
@icon
def eraser(g):
    g.poly([(120, 580), (500, 200), (870, 570), (490, 950)]); g.line([(300, 760), (690, 370)], 50, 0)
    g.line([(560, 880), (900, 880)], 70)

# ------------------------------------------------------------------ yazı tipi üretimi
CP0 = 0xF0000
names = list(ICONS)
cmap = {}
glyphs = {".notdef": TTGlyphPen(None).glyph()}
adv = {".notdef": (1000, 0)}
order = [".notdef"]
for i, n in enumerate(names):
    g = G(); ICONS[n](g)
    im = np.array(g.im)
    cs, hier = cv2.findContours(im, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
    pen = TTGlyphPen(None)
    for ci, c in enumerate(cs):
        if cv2.contourArea(c) < 40:
            continue
        ap = cv2.approxPolyDP(c, 1.1, True)[:, 0, :].astype(float)
        pts = [(round(x / K + 0.25), round(850 - (y / K + 0.25))) for x, y in ap]
        # yinelenenleri at
        clean = [p for j, p in enumerate(pts) if j == 0 or p != pts[j - 1]]
        if len(clean) < 3:
            continue
        area = sum(clean[j][0] * clean[(j + 1) % len(clean)][1] - clean[(j + 1) % len(clean)][0] * clean[j][1] for j in range(len(clean)))
        is_hole = hier[0][ci][3] != -1
        want_cw = not is_hole           # dış kontur saat yönü (y yukarı)
        if (area < 0) != want_cw:
            clean = clean[::-1]
        pen.moveTo(clean[0])
        for p in clean[1:]:
            pen.lineTo(p)
        pen.closePath()
    name = "i_" + n.rstrip("_")
    glyphs[name] = pen.glyph(); adv[name] = (1000, 0); order.append(name)
    cmap[CP0 + i] = name

fb = FontBuilder(1000, isTTF=True)
fb.setupGlyphOrder(order)
fb.setupCharacterMap(cmap)
fb.setupGlyf(glyphs)
fb.setupHorizontalMetrics({k: (1000, 0) for k in order})
fb.setupHorizontalHeader(ascent=880, descent=-200)
fb.setupNameTable({"familyName": "Aptoza Icons", "styleName": "Regular"})
fb.setupOS2(sTypoAscender=880, sTypoDescender=-200, usWinAscent=880, usWinDescent=200)
fb.setupPost()
out = sys.argv[1]
fb.save(out)
json.dump({n: CP0 + i for i, n in enumerate(names)}, open(sys.argv[2], "w"), indent=1)
print(len(names), "ikon")
