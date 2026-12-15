import sys

import numpy as np
import tifffile
from PIL import Image

# Writes a small synthetic RAW file (DNG) for automated tests of the Stil-App.
#   python3 testbild_als_dng.py OUT.DNG [SOURCE_PICTURE]
# Without a source picture it paints colour bars, a grey ramp and a soft
# landscape-like gradient, enough to see that a look changes the picture.
out = sys.argv[1]
W, H = 3008, 2000
if len(sys.argv) > 2:
    a = np.asarray(Image.open(sys.argv[2]).convert('RGB').resize((W, H))).astype(np.float32) / 255.0
else:
    y, x = np.mgrid[0:H, 0:W].astype(np.float32)
    a = np.zeros((H, W, 3), np.float32)
    sky = np.clip(1.0 - y / (H * 0.6), 0, 1)
    a[..., 0] = 0.35 + 0.25 * sky
    a[..., 1] = 0.50 + 0.25 * sky
    a[..., 2] = 0.55 + 0.40 * sky
    ground = y > H * 0.6
    a[ground] = np.stack([0.30 + 0.2 * x / W, 0.45 - 0.1 * x / W, 0.15 + 0 * x], -1)[ground]
    bars = [(1, 0, 0), (1, 1, 0), (0, 1, 0), (0, 1, 1), (0, 0, 1), (1, 0, 1), (1, 1, 1), (0.8, 0.6, 0.5)]
    bw = W // len(bars)
    for i, c in enumerate(bars):
        a[int(H * 0.78):int(H * 0.9), i * bw:(i + 1) * bw] = c
    a[int(H * 0.9):, :] = (x[int(H * 0.9):, :] / W)[..., None]
lin = np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)
# camera-ish white balance: red and blue channels weaker than green
lin[..., 0] *= 0.5
lin[..., 2] *= 0.65
h, w, _ = lin.shape
cfa = np.zeros((h, w), np.float32)
cfa[0::2, 0::2] = lin[0::2, 0::2, 0]
cfa[0::2, 1::2] = lin[0::2, 1::2, 1]
cfa[1::2, 0::2] = lin[1::2, 0::2, 1]
cfa[1::2, 1::2] = lin[1::2, 1::2, 2]
raw = (cfa * (4095 - 64) * 0.5 + 64).clip(0, 4095).astype(np.uint16)
R = lambda vals: [x for v in vals for x in (int(round(v * 10000)), 10000)]
tags = [
    (50706, 'B', 4, (1, 4, 0, 0), False),
    (50707, 'B', 4, (1, 1, 0, 0), False),
    (50708, 's', 0, 'Testkamera K20', False),
    (33421, 'H', 2, (2, 2), False),
    (33422, 'B', 4, (0, 1, 1, 2), False),
    (50710, 'B', 3, (0, 1, 2), False),
    (50714, 'H', 1, 64, False),
    (50717, 'H', 1, 4095, False),
    (50721, '2i', 9, R([0.9, -0.3, -0.1, -0.4, 1.2, 0.2, -0.1, 0.2, 0.7]), False),
    (50728, '2I', 3, R([0.5, 1.0, 0.65]), False),
    (50778, 'H', 1, 21, False),
]
tifffile.imwrite(out, raw, photometric=32803, compression=None, subfiletype=0,
                 extratags=tags, metadata=None, software=False)
print('ok', out, raw.shape)
