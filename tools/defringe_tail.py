# -*- coding: utf-8 -*-
"""抠图去边 v18：只清「孤立浅色小团」，保留成片的奶油白尾尖。
判据：尾巴区域(x>950)内，亮度>130 的连通块面积 < 200px → 用最近的「非浅色」像素色回填。
"""
import os, numpy as np, cv2

A = 'app/src/assets'
OUT = 'work_render/fix'
os.makedirs(OUT, exist_ok=True)
CW, CH = 1152, 1048
BOX_X, LUM_MIN, MAX_AREA = 950, 130, 200


def nearest_color(rgb, mask):
    inv = (~mask).astype(np.uint8)
    _, labels = cv2.distanceTransformWithLabels(inv, cv2.DIST_L2, 5,
                                                labelType=cv2.DIST_LABEL_PIXEL)
    ys, xs = np.where(mask)
    idx = np.clip(labels.astype(np.int64) - 1, 0, len(ys) - 1)
    out = rgb.copy()
    sel = ~mask
    out[sel] = rgb[ys[idx[sel]], xs[idx[sel]]]
    return out


for n in ['fox.png', 'ear-f1.png', 'ear-f2.png', 'ear-f3.png', 'ear-f4.png', 'ear-f5.png', 'tail.png']:
    im = cv2.imread(os.path.join(A, n), cv2.IMREAD_UNCHANGED)
    if im is None:
        continue
    bgr = im[..., :3].astype(np.float32)
    a = im[..., 3]
    lum = bgr.mean(axis=2)
    zone = np.zeros((CH, CW), bool)
    zone[:, BOX_X:] = True
    pale = (a > 0) & (lum > LUM_MIN) & zone
    n_lbl, labels, stats, _ = cv2.connectedComponentsWithStats(pale.astype(np.uint8), 8)
    hit = np.zeros_like(pale)
    big = []
    for i in range(1, n_lbl):
        area = int(stats[i, cv2.CC_STAT_AREA])
        if area < MAX_AREA:
            hit |= labels == i
        else:
            big.append((area, int(stats[i, cv2.CC_STAT_LEFT]), int(stats[i, cv2.CC_STAT_TOP])))
    if hit.sum() and (~pale).sum():
        bgr[hit] = nearest_color(bgr, ~pale)[hit]
    out = np.dstack([np.clip(bgr, 0, 255), a]).astype(np.uint8)
    cv2.imwrite(os.path.join(OUT, n), out)
    print('%-12s 清孤立浅点 %4d   保留大块: %s' % (n, int(hit.sum()), sorted(big, reverse=True)[:2]))
