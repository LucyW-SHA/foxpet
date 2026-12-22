# -*- coding: utf-8 -*-
"""生成 README 主图：深色桌面背景 + 狐狸合成 + 水印"""
import numpy as np, cv2
from PIL import Image, ImageDraw, ImageFont

A = 'app/src/assets'
CW, CH = 1152, 1048


def L(n):
    return cv2.imread(f'{A}/{n}', cv2.IMREAD_UNCHANGED).astype(np.float32)


def comp():
    o = np.zeros((CH, CW, 3), np.float32)
    for n in ('shadow.png', 'fox.png', 'tail.png', 'eye-open.png'):
        X = L(n)
        al = np.clip(X[..., 3:4], 0, 255) / 255.0
        o = X[..., :3] * al + o * (1 - al)
    return o


W, H = 1600, 1000
bg = np.zeros((H, W, 3), np.float32)
top = np.array([26, 22, 30], np.float32)      # BGR 深蓝紫
bot = np.array([10, 8, 10], np.float32)
for y in range(H):
    bg[y, :] = top + (bot - top) * (y / H)
yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
r = np.sqrt(((xx - W * 0.68) / W) ** 2 + ((yy - H * 0.55) / H) ** 2)
glow = np.clip(1 - r * 2.2, 0, 1)[..., None] ** 2 * np.array([40, 26, 14], np.float32)
bg = np.clip(bg + glow, 0, 255)

fox = comp()


def paste(dst, src, x, y):
    h, w = src.shape[:2]
    x0, y0 = max(0, x), max(0, y)
    x1, y1 = min(dst.shape[1], x + w), min(dst.shape[0], y + h)
    if x1 <= x0 or y1 <= y0:
        return
    sub = src[y0 - y:y1 - y, x0 - x:x1 - x]
    m = (sub.max(axis=2) > 6)[..., None].astype(np.float32)
    dst[y0:y1, x0:x1] = sub * m + dst[y0:y1, x0:x1] * (1 - m)


scale = 0.86
fox = cv2.resize(fox, (int(CW * scale), int(CH * scale)), interpolation=cv2.INTER_AREA)
fh, fw = fox.shape[:2]
paste(bg, fox, W - fw - 110, H - fh + 40)

img = Image.fromarray(cv2.cvtColor(np.clip(bg, 0, 255).astype(np.uint8), cv2.COLOR_BGR2RGB))
d = ImageDraw.Draw(img, 'RGBA')
big = ImageFont.truetype(r'C:\Windows\Fonts\msyhbd.ttc', 62)
mid = ImageFont.truetype(r'C:\Windows\Fonts\msyh.ttc', 30)
sm = ImageFont.truetype(r'C:\Windows\Fonts\msyh.ttc', 22)
d.text((90, 150), '赤狐桌宠', font=big, fill=(255, 236, 214, 255))
d.text((92, 240), '一只住在桌面上的赤狐 · 透明无边框 · 零联网', font=mid, fill=(214, 198, 182, 235))
d.text((92, 292), 'Windows 10 / 11 · 安装包 6MB 级 · 空闲 CPU < 1%', font=sm, fill=(160, 150, 142, 220))
# 水印
d.text((92, H - 96), '© Lucy · 赤狐桌宠 v1.1', font=sm, fill=(190, 178, 168, 150))
d.text((W - 330, H - 96), 'design by Lucy', font=sm, fill=(190, 178, 168, 120))
img.save('docs/preview/hero.png')
print('saved docs/preview/hero.png', img.size)
