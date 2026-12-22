# -*- coding: utf-8 -*-
"""耳朵 duang：基于已修补底图离线生成 5 帧关键帧（软权重场 + 微小挤压/微倾，无硬切口）"""
import cv2, numpy as np, os

RIG = r'docs\assets\rig'
PAD = 48
W, H = 1152, 1048
fox = cv2.imread(os.path.join(RIG, 'fox.png'), cv2.IMREAD_UNCHANGED).astype(np.float32)
base = fox[PAD:PAD + 1048 - 2 * PAD, PAD:PAD + 1152 - 2 * PAD] if False else None

src = cv2.imread(r'c:\Users\16699\.trae-cn\attachments\517895b9-89c5-4774-b869-ed446216c7b6_86cf095a-043c-4a17-b744-c1937cdbeabe_image.png')
h0, w0 = src.shape[:2]

# 耳朵几何（原图坐标）
yy, xx = np.mgrid[0:h0, 0:w0]
pts = np.array([[235, 424], [300, 470], [380, 492], [470, 506], [578, 520]], np.float32)
C1 = np.interp(np.clip(xx, 235, 578), pts[:, 0], pts[:, 1])
near = ((yy < C1) & (xx > 232) & (xx < 582)).astype(np.float32)
far = ((yy < 486) & (xx > 112) & (xx < 236)).astype(np.float32)

def weight(m, sigma=24):
    w = cv2.GaussianBlur(m, (0, 0), sigma)
    return np.clip(w, 0, 1)

Wn = np.zeros((H, W), np.float32)
Wf = np.zeros((H, W), np.float32)
Wn[PAD:PAD + h0, PAD:PAD + w0] = weight(near, 26)
Wf[PAD:PAD + h0, PAD:PAD + w0] = weight(far, 20)
PIV_N = (410.0, 500.0)
PIV_F = (176.0, 482.0)

YYc, XXc = np.mgrid[0:H, 0:W]
XXc = XXc.astype(np.float32); YYc = YYc.astype(np.float32)

def warp(theta_n, s_n, theta_f, s_f):
    mx = XXc.copy()
    my = YYc.copy()
    for piv, Wm, th, s in [(PIV_N, Wn, theta_n, s_n), (PIV_F, Wf, theta_f, s_f)]:
        if abs(th) < 1e-6 and abs(s) < 1e-6:
            continue
        px, py = piv[0] + PAD, piv[1] + PAD
        a = np.deg2rad(th) * Wm          # 每像素等效转角（软权重）
        sc = 1.0 - s * Wm                # 每像素等效缩放
        dx = (mx - px) / np.maximum(sc, 0.7)
        dy = (my - py) / np.maximum(sc, 0.7)
        ca, sa = np.cos(-a), np.sin(-a)
        mx = px + dx * ca - dy * sa
        my = py + dx * sa + dy * ca
    return cv2.remap(fox, mx, my, interpolation=cv2.INTER_LINEAR,
                     borderMode=cv2.BORDER_CONSTANT, borderValue=(0, 0, 0, 0))

FRAMES = [
    ('ear-f1', 0.0, 0.0, 0.0, 0.0),
    ('ear-f2', -3.2, 0.050, -2.4, 0.042),   # 下压 / 横向略鼓
    ('ear-f3', 2.6, -0.026, 1.9, -0.020),   # 回弹过冲，耳尖上扬
    ('ear-f4', -1.2, 0.012, -0.9, 0.010),   # 余震
    ('ear-f5', 0.0, 0.0, 0.0, 0.0),         # 回正
]
for name, tn, sn, tf, sf in FRAMES:
    im = warp(tn, sn, tf, sf)
    cv2.imwrite(os.path.join(RIG, name + '.png'), np.clip(im, 0, 255).astype(np.uint8))
    print(name, 'ok')
