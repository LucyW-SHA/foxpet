# -*- coding: utf-8 -*-
"""v1.2
- tail：硬边二值 alpha + 颜色充分外扩，清理杂边/残留
- eye：遮罩收窄到眼珠本身（不碰奶油白口鼻），闭眼补丁只覆盖眼区
- shadow：柔和半透明，不再被狐狸轮廓硬切
"""
import cv2, numpy as np, json, os

SRC = r'c:\Users\16699\.trae-cn\attachments\517895b9-89c5-4774-b869-ed446216c7b6_86cf095a-043c-4a17-b744-c1937cdbeabe_image.png'
RIG = r'docs\assets\rig'
PAD = 48
img = cv2.imread(SRC, cv2.IMREAD_COLOR)
H, W = img.shape[:2]
L = cv2.cvtColor(img, cv2.COLOR_BGR2GRAY)
mn = img.min(axis=2).astype(np.int16); mx = img.max(axis=2).astype(np.int16)

whiteish = ((mn >= 232) & ((mx - mn) <= 14)).astype(np.uint8)
_, cc, _, _ = cv2.connectedComponentsWithStats(whiteish, connectivity=4)
bids = set(cc[0, :].tolist()) | set(cc[-1, :].tolist()) | set(cc[:, 0].tolist()) | set(cc[:, -1].tolist())
bids.discard(0)
bg = np.isin(cc, list(bids)).astype(np.uint8)
fox = (1 - bg).astype(np.uint8)
fox = cv2.morphologyEx(fox, cv2.MORPH_CLOSE, np.ones((5, 5), np.uint8))
nf, fcl, st, _ = cv2.connectedComponentsWithStats(fox, connectivity=8)
f2 = np.zeros_like(fox)
for i in range(1, nf):
    if st[i, cv2.CC_STAT_AREA] > 3000:
        f2[fcl == i] = 1
fox = f2
yy, xx = np.mgrid[0:H, 0:W]

def bleed(img_f, seed, iters=7):
    col = np.where(seed[..., None], img_f, 0).astype(np.float32)
    val = seed.astype(np.float32)
    for _ in range(iters):
        num = cv2.blur(col * val[..., None], (3, 3))
        den = cv2.blur(val, (3, 3))
        newc = num / np.maximum(den, 1e-6)[..., None]
        grow = (den > 0.001) & (~seed)
        col = np.where(grow[..., None], newc, col)
        val = np.where(grow, 1.0, val)
        seed = seed | grow
    return col

# ---------------- 眼睛遮罩：只取眼珠本身 ----------------
dark = (L < 90).astype(np.uint8)
dark = cv2.morphologyEx(dark, cv2.MORPH_OPEN, np.ones((3, 3), np.uint8))
n, cl, s2, c2 = cv2.connectedComponentsWithStats(dark, connectivity=8)
best, bA = None, 0
for i in range(1, n):
    cx, cy = c2[i]
    a = s2[i, cv2.CC_STAT_AREA]
    if 1200 < a < 14000 and 300 < cx < 440 and 640 < cy < 790 and a > bA:
        best, bA = i, a
alm = (cl == best)
ey, ex = np.where(alm)
print('eye', bA, 'bbox', ex.min(), ey.min(), ex.max(), ey.max())
alm = cv2.dilate(alm.astype(np.uint8), np.ones((3, 3), np.uint8)).astype(bool) & (fox == 1)
m_core = cv2.dilate(alm.astype(np.uint8), np.ones((11, 11), np.uint8)).astype(bool) & (fox == 1)
m_clear = cv2.dilate(alm.astype(np.uint8), np.ones((9, 9), np.uint8)).astype(bool)
m_eye = m_core

# 宽羽化权重：核心不透明，向外 16px 渐变，且只落在橘毛上（不染奶油白、不压黑褶）
reg = (cv2.dilate(alm.astype(np.uint8), np.ones((43, 43), np.uint8)) > 0)
cream_m = (img[..., 0].astype(np.float32) > 195) & (img[..., 1].astype(np.float32) > 185)
orange_m = (L > 118) & (~cream_m)
dist_out = cv2.distanceTransform((~m_core).astype(np.uint8), cv2.DIST_L2, 5)
ramp = np.clip(1.0 - dist_out / 16.0, 0, 1)
w_eye = np.where(m_core, 1.0, np.where(orange_m, ramp, 0.0)).astype(np.float32)
w_eye = np.maximum(cv2.GaussianBlur(w_eye, (0, 0), 2.0), m_core.astype(np.float32))
a_eye = w_eye * 255

# 眼睑毛色：把眼睛上方的真实毛流用泊松无缝克隆进眼窝，边界色调自动贴合
hgt = ey.max() - ey.min() + 8
up = int(max(60, hgt + 20))
src_shift = np.roll(img, up, axis=0)                      # 上方毛流下移
eyedst = cv2.inpaint(img, m_core.astype(np.uint8) * 255, 10, cv2.INPAINT_TELEA)
center = (int((ex.min() + ex.max()) / 2), int((ey.min() + ey.max()) / 2))
cloned = cv2.seamlessClone(src_shift, eyedst, (m_core.astype(np.uint8) * 255), center, cv2.NORMAL_CLONE)
lid = img.astype(np.float32).copy()
lid[m_core] = cloned[m_core].astype(np.float32)
lid = np.clip(lid, 0, 255)
eye_fill = img.copy()
eye_fill[m_clear] = np.clip(lid[m_clear], 0, 255).astype(np.uint8)

# ---------------- 尾巴掩膜 ----------------
dark_t = (L < 105).astype(np.uint8)
grow = ((fox == 1) & (cv2.dilate(dark_t, np.ones((3, 3), np.uint8)) == 0)).astype(np.uint8)
ff = grow.copy(); m0 = np.zeros((H + 2, W + 2), np.uint8)
cv2.floodFill(ff, m0, (970, 460), 2, flags=4)
tl = (ff == 2)
ys_l, _ = np.where(tl)
tu = (fox == 1) & (yy < int(ys_l.min())) & (xx > 935)
m_tail = tl | tu
m_tail = cv2.morphologyEx(m_tail.astype(np.uint8), cv2.MORPH_CLOSE, np.ones((7, 7), np.uint8)).astype(bool)
d_out = cv2.dilate(m_tail.astype(np.uint8), np.ones((5, 5), np.uint8))
d_bg = cv2.dilate(bg, np.ones((5, 5), np.uint8))
m_tail = m_tail | ((dark_t == 1) & (d_out > 0) & (d_bg > 0) & (xx > 930)).astype(bool)
_, tc, tst, _ = cv2.connectedComponentsWithStats(m_tail.astype(np.uint8), connectivity=8)
keep = np.argmax(tst[1:, cv2.CC_STAT_AREA]) + 1
m_tail = (tc == keep)
# 清掉小毛刺孤点
mo = cv2.morphologyEx(m_tail.astype(np.uint8), cv2.MORPH_OPEN, np.ones((3, 3), np.uint8))
m_tail = m_tail & cv2.dilate(mo, np.ones((3, 3), np.uint8)).astype(bool)
print('tail', int(m_tail.sum()))

seed_t = cv2.erode(m_tail.astype(np.uint8), np.ones((9, 9), np.uint8)).astype(bool)
tail_rgb = bleed(img.astype(np.float32), seed_t, 12)
a_tail = m_tail.astype(np.float32) * 255      # 硬边，交给渲染器抗锯齿

# ---------------- 底图 ----------------
grow2 = ((fox == 1) & (cv2.dilate(dark_t, np.ones((3, 3), np.uint8)) == 0)).astype(np.uint8)
ff2 = grow2.copy(); m2 = np.zeros((H + 2, W + 2), np.uint8)
cv2.floodFill(ff2, m2, (700, 560), 2, flags=4)

body_area = (fox == 1) & (~m_tail)
P = m_tail & (cv2.dilate(body_area.astype(np.uint8), np.ones((41, 41), np.uint8)) > 0)
P = cv2.morphologyEx(P.astype(np.uint8), cv2.MORPH_CLOSE, np.ones((5, 5), np.uint8)).astype(bool)

inp_src = img.copy(); inp_src[m_tail] = 0
inp_mask = cv2.dilate(m_tail.astype(np.uint8), np.ones((3, 3), np.uint8)) * 255
fill_tail = cv2.inpaint(inp_src, inp_mask, 16, cv2.INPAINT_TELEA)

fox_mask = body_area | P
fox_rgb = img.astype(np.float32).copy()
fox_rgb[P] = fill_tail[P]
fox_rgb[m_eye] = eye_fill[m_eye]
inner_f = cv2.erode(fox_mask.astype(np.uint8), np.ones((7, 7), np.uint8)).astype(bool)
fox_rgb = bleed(fox_rgb, inner_f, 8)
fox_rgb[~fox_mask] = 0
a_fox = np.clip(cv2.GaussianBlur(fox_mask.astype(np.float32), (0, 0), 0.5) * 255, 0, 255)

def to_rgba(rgb, a):
    r = np.clip(np.asarray(rgb, np.float32), 0, 255).astype(np.uint8)
    al = np.clip(a, 0, 255).astype(np.uint8)
    out = np.dstack([r, al]); out[al < 3] = 0
    return cv2.copyMakeBorder(out, PAD, PAD, PAD, PAD, cv2.BORDER_CONSTANT, value=(0, 0, 0, 0))

cv2.imwrite(os.path.join(RIG, 'fox.png'), to_rgba(fox_rgb, a_fox))
cv2.imwrite(os.path.join(RIG, 'tail.png'), to_rgba(tail_rgb, a_tail))

# ---------------- 眼睛三态 ----------------
def bez(p0, p1, p2, n=80):
    t = np.linspace(0, 1, n)[:, None]
    return ((1 - t) ** 2 * np.array(p0) + 2 * (1 - t) * t * np.array(p1) + t ** 2 * np.array(p2)).astype(np.int32)

INK = (10, 22, 40)
def arc(cv, x_a, x_b, cy, dip, th=10):
    pts = bez((x_a, cy), ((x_a + x_b) / 2, cy + dip), (x_b, cy))
    cv2.polylines(cv, [pts], False, INK, th, cv2.LINE_AA)
    cv2.circle(cv, tuple(pts[0]), th // 2, INK, -1, cv2.LINE_AA)
    cv2.circle(cv, tuple(pts[-1]), th // 2, INK, -1, cv2.LINE_AA)

ex0, ex1, ey0, ey1 = ex.min(), ex.max(), ey.min(), ey.max()
lid_rgb = np.clip(lid, 0, 255).astype(np.float32)
open_rgb = img.astype(np.float32).copy()
half_rgb = img.astype(np.float32).copy()
cut = int(ey0 + (ey1 - ey0) * 0.38)
half_rgb[yy < cut] = lid_rgb[yy < cut]
arc(half_rgb, ex0 + 6, ex1 - 6, cut, (ey1 - ey0) * 0.07, 9)
closed_rgb = lid_rgb.copy()
arc(closed_rgb, ex0 + 7, ex1 - 7, int(ey0 + (ey1 - ey0) * 0.46), (ey1 - ey0) * 0.13, 10)

for nm, rg in [('open', open_rgb), ('half', half_rgb), ('closed', closed_rgb)]:
    cv2.imwrite(os.path.join(RIG, 'eye-%s.png' % nm),
                to_rgba(np.where((w_eye > 0.02)[..., None], rg, 0), a_eye))

# ---------------- 阴影：柔和、不被轮廓硬切 ----------------
ybot = int(np.percentile(np.where(fox == 1)[0], 99.6))
sc = np.zeros((H, W), np.float32)
cv2.ellipse(sc, (585, ybot - 2), (360, 30), 0, 0, 360, 1.0, -1)
sc = cv2.GaussianBlur(sc, (0, 0), 26)
sc = np.clip(sc, 0, 1) * 0.34
s_rgb = np.zeros((H, W, 3), np.float32); s_rgb[:] = (46, 48, 52)
cv2.imwrite(os.path.join(RIG, 'shadow.png'), to_rgba(s_rgb, sc * 255))

json.dump({'eye': {'bbox': [int(ex0), int(ey0), int(ex1 - ex0), int(ey1 - ey0)]},
           'pivot': {'tail': [960, 548], 'breath': [690, 862], 'sway': [620, 900]}},
          open(os.path.join(RIG, 'rig.json'), 'w'), indent=1)

# 自检
c = np.zeros((H, W, 4), np.float32)
for lay, a in [(fox_rgb, a_fox), (tail_rgb, a_tail)]:
    al = (a / 255)[..., None]
    c = np.dstack([c[..., :3] * (1 - al) + lay * al, np.clip(c[..., 3:4] + al * 255, 0, 255)])
al = c[..., 3:4] / 255.0
rest = np.clip(c[..., :3] * al + 255 * (1 - al), 0, 255)
d = np.abs(rest - img.astype(np.float32)).mean(axis=2)
print('recon %.3f (仅底图+尾巴，未含眼层)' % d[fox == 1].mean())
print('done')
