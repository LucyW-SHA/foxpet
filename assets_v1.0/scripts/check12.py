# -*- coding: utf-8 -*-
"""v1.2 自检图：尾尖/尾根/闭眼下部 三底 2x；眼睛三态白毛一致性"""
import cv2, numpy as np, os

RIG = r'docs\assets\rig'; PAD = 48; W, H = 1152, 1048
def load(n): return cv2.imread(os.path.join(RIG, n), cv2.IMREAD_UNCHANGED).astype(np.float32)
def over(bg, fg):
    a = fg[..., 3:4] / 255.0
    return np.dstack([bg[..., :3] * (1 - a) + fg[..., :3] * a, np.clip(bg[..., 3:4] + a * 255, 0, 255)])
def flat(rgba, col):
    a = rgba[..., 3:4] / 255.0
    bg = np.full(rgba.shape[:2] + (3,), col, np.float32)
    return np.clip(rgba[..., :3] * a + bg * (1 - a), 0, 255).astype(np.uint8)

FOX = load('fox.png'); TAIL = load('tail.png'); SH = load('shadow.png')
EYES = {k: load('eye-%s.png' % k) for k in ['open', 'half', 'closed']}

def stack(eye='open'):
    c = np.zeros((H, W, 4), np.float32)
    c = over(c, SH); c = over(c, FOX); c = over(c, EYES[eye]); c = over(c, TAIL)
    return c

def chk(n, s=12):
    im = np.zeros((n[0], n[1], 3), np.uint8)
    for i in range(0, n[0], s):
        for j in range(0, n[1], s):
            im[i:i + s, j:j + s] = 205 if ((i // s + j // s) % 2 == 0) else 240
    return im

boxes = {'tailtip': (935, 250, 1055, 400), 'tailroot': (885, 460, 1050, 650), 'face': (280, 640, 460, 830)}
for key, b in boxes.items():
    hh, ww = b[3] - b[1], b[2] - b[0]
    tiles = []
    for col in [(250, 250, 250), None, (36, 38, 42)]:
        c = stack()
        tr = c[b[1]:b[3], b[0]:b[2]]
        if col is None:
            a = tr[..., 3:4] / 255.0
            im = (tr[..., :3] * a + chk((hh, ww)) * (1 - a)).astype(np.uint8)
        else:
            im = flat(c, col)[b[1]:b[3], b[0]:b[2]]
        tiles.append(cv2.resize(im, None, fx=2.2, fy=2.2, interpolation=cv2.INTER_NEAREST))
    tiles = [cv2.copyMakeBorder(t, 0, 0, 0, 7, cv2.BORDER_CONSTANT, value=(255, 255, 255)) for t in tiles]
    cv2.imwrite(r'docs\preview\v12-%s-bg.png' % key, np.hstack(tiles))

# 三态白毛一致性（同一裁切，浅底 2.4x）
b = (300, 650, 440, 800)
tiles = []
for k in ['open', 'half', 'closed']:
    c = stack(k)
    tiles.append(cv2.resize(flat(c, (250, 250, 250))[b[1]:b[3], b[0]:b[2]], None, fx=2.4, fy=2.4, interpolation=cv2.INTER_NEAREST))
tiles = [cv2.copyMakeBorder(t, 0, 0, 0, 7, cv2.BORDER_CONSTANT, value=(255, 255, 255)) for t in tiles]
cv2.imwrite(r'docs\preview\v12-eye-three.png', np.hstack(tiles))

# 白毛区差异量化：三态在奶油白区域的像素差
mask_cream = np.zeros((H, W), bool)
cr = stack('open')[..., :3]
mmm = ((cr[..., 2] > 200) & (cr[..., 1] > 195) & (cr[..., 0] > 150))
for k in ['half', 'closed']:
    d = np.abs(stack(k)[..., :3] - cr).mean(axis=2)
    print('%s 与睁眼在白毛区差异: 均值 %.3f 超20像素 %d' % (k, d[mmm].mean(), int((d[mmm] > 20).sum())))
print('ok')
