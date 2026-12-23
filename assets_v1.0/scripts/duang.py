# -*- coding: utf-8 -*-
"""v1.1 交付：耳朵 duang 局部检查图 + 待机 GIF（呼吸/眨眼/耳朵duang/尾巴轻摆）"""
import cv2, numpy as np, os
from PIL import Image

RIG = r'docs\assets\rig'; PAD = 48; W, H = 1152, 1048
BG = (247, 242, 233)

def load(n):
    return cv2.imread(os.path.join(RIG, n), cv2.IMREAD_UNCHANGED).astype(np.float32)

EYE = {k: load('eye-%s.png' % k) for k in ['open', 'half', 'closed']}
TAIL = load('tail.png'); SH = load('shadow.png')
EARS = [load('ear-f%d.png' % i) for i in range(1, 6)]
PIV = {'tail': (960, 548), 'breath': (690, 862), 'sway': (620, 900)}

def over(bg, fg):
    a = fg[..., 3:4] / 255.0
    return np.dstack([bg[..., :3] * (1 - a) + fg[..., :3] * a, np.clip(bg[..., 3:4] + a * 255, 0, 255)])

def aff(img, deg=0.0, sy=1.0, ax=0, ay=0):
    M = cv2.getRotationMatrix2D((ax + PAD, ay + PAD), deg, 1.0)
    if sy != 1.0:
        M[1, 1] *= sy
        M[1, 2] += (ay + PAD) * (1 - sy)
    return cv2.warpAffine(img, M, (W, H), flags=cv2.INTER_LINEAR,
                          borderMode=cv2.BORDER_CONSTANT, borderValue=(0, 0, 0, 0))

def compose(ear=0, eye='open', tail=0.0, br=0.0, sway=0.0, ground=True):
    c = np.zeros((H, W, 4), np.float32)
    if ground:
        c = over(c, SH)
    g = over(EARS[ear], EYE[eye])
    if br:
        g = aff(g, 0, 1 + br, *PIV['breath'])
    if sway:
        g = aff(g, sway, 1.0, *PIV['sway'])
    c = over(c, g)
    t = TAIL
    if tail:
        t = aff(t, tail, 1.0, *PIV['tail'])
    if br:
        t = aff(t, 0, 1 + br, *PIV['breath'])
    if sway:
        t = aff(t, sway, 1.0, *PIV['sway'])
    c = over(c, t)
    a = c[..., 3:4] / 255.0
    bgc = np.full((H, W, 3), BG, np.float32)
    return np.clip(c[..., :3] * a + bgc * (1 - a), 0, 255).astype(np.uint8)

def flatten(rgba, col):
    a = rgba[..., 3:4] / 255.0
    bg = np.full(rgba.shape[:2] + (3,), col, np.float32)
    return np.clip(rgba[..., :3] * a + bg * (1 - a), 0, 255).astype(np.uint8)

# 1) 耳根 duang 2x 检查（浅底 / 深底）
box = (330, 400, 640, 620)
rows = []
for col in [(250, 250, 250), (38, 40, 44)]:
    tiles = []
    for fi in [0, 1, 2, 3, 4]:
        c = np.zeros((H, W, 4), np.float32)
        c = over(c, EARS[fi])
        im = flatten(c, col)[box[1]:box[3], box[0]:box[2]]
        tiles.append(cv2.resize(im, None, fx=1.9, fy=1.9, interpolation=cv2.INTER_NEAREST))
    tiles = [cv2.copyMakeBorder(t, 0, 0, 0, 5, cv2.BORDER_CONSTANT, value=(255, 255, 255)) for t in tiles]
    rows.append(np.hstack(tiles))
cv2.imwrite(r'docs\preview\v11-ear-duang.png', np.vstack([rows[0], rows[1]]))

# 2) 待机 GIF
N = 42
frames = []
for i in range(N):
    t = i / N * 2 * np.pi
    br = 0.012 * (0.55 + 0.45 * np.sin(t))
    sway = 0.4 * np.sin(t + 0.6)
    tail = 1.8 * np.sin(t * 0.9)
    ear = 0
    # duang：第 14~22 帧（0.65s）
    if 14 <= i <= 22:
        ear = [1, 2, 3, 4, 0][min(4, (i - 14) // 2)]
    eye = 'open'
    if 30 <= i <= 34:
        eye = ['half', 'closed', 'closed', 'half', 'open'][i - 30]
    frames.append(compose(ear=ear, eye=eye, tail=tail, br=br, sway=sway))

crop = (110, 60, 1090, 980)
small = [Image.fromarray(cv2.cvtColor(f[crop[1]:crop[3], crop[0]:crop[2]], cv2.COLOR_BGR2RGB)) for f in frames]
small = [im.resize((int(im.width * 0.46), int(im.height * 0.46)), Image.LANCZOS) for im in small]
pal = [im.convert('P', palette=Image.ADAPTIVE, colors=200) for im in small]
pal[0].save(r'docs\preview\fox-idle-v11.gif', save_all=True, append_images=pal[1:], duration=48, loop=0, optimize=True)

picks = [0, 14, 16, 18, 20, 31]
sheet = np.hstack([frames[p][crop[1]:crop[3]:2, crop[0]:crop[2]:2] for p in picks])
cv2.imwrite(r'docs\preview\fox-idle-v11-frames.png', sheet)
print('ok')
