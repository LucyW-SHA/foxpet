# -*- coding: utf-8 -*-
"""v1.3 自检：半闭/闭眼补丁在三底 2.2x 放大（看有无色差线/补丁边/残影）"""
import cv2, numpy as np, os
RIG = r'docs\assets\rig'; PAD = 48; W, H = 1152, 1048
def load(n): return cv2.imread(os.path.join(RIG, n), cv2.IMREAD_UNCHANGED).astype(np.float32)
def over(bg, fg):
    a = fg[..., 3:4] / 255.0
    return np.dstack([bg[..., :3] * (1 - a) + fg[..., :3] * a, np.clip(bg[..., 3:4] + a * 255, 0, 255)])
FOX = load('fox.png'); TAIL = load('tail.png'); SH = load('shadow.png')
EYES = {k: load('eye-%s.png' % k) for k in ['open', 'half', 'closed']}
def stack(k):
    c = np.zeros((H, W, 4), np.float32)
    for l in [SH, FOX, EYES[k], TAIL]:
        c = over(c, l)
    return c
def chk(n, s=10):
    im = np.zeros((n[0], n[1], 3), np.uint8)
    for i in range(0, n[0], s):
        for j in range(0, n[1], s):
            im[i:i+s, j:j+s] = 200 if ((i//s + j//s) % 2 == 0) else 240
    return im
box = (305, 655, 435, 800)
rows = []
for st in ['half', 'closed']:
    tiles = []
    c = stack(st)
    for col in [(250, 250, 250), None, (36, 38, 42)]:
        tr = c[box[1]:box[3], box[0]:box[2]]
        if col is None:
            a = tr[..., 3:4] / 255.0
            im = (tr[..., :3] * a + chk((box[3]-box[1], box[2]-box[0])) * (1 - a)).astype(np.uint8)
        else:
            bg = np.full((box[3]-box[1], box[2]-box[0], 3), col, np.float32)
            a = tr[..., 3:4] / 255.0
            im = np.clip(tr[..., :3] * a + bg * (1 - a), 0, 255).astype(np.uint8)
        tiles.append(cv2.resize(im, None, fx=2.3, fy=2.3, interpolation=cv2.INTER_NEAREST))
    tiles = [cv2.copyMakeBorder(t, 0, 0, 0, 7, cv2.BORDER_CONSTANT, value=(255, 255, 255)) for t in tiles]
    rows.append(np.hstack(tiles))
sep = np.full((10, rows[0].shape[1], 3), 255, np.uint8)
cv2.imwrite(r'docs\preview\v13-eye-patch-bg.png', np.vstack([rows[0], sep, rows[1]]))
print('ok')
