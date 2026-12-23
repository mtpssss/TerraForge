"""Generate crisp 1024x1024 Obsidian Glass app icon (PNG + multi-size Windows ICO) for TerraForge."""
import math
import os
from PIL import Image, ImageDraw, ImageFilter

OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "build")
os.makedirs(OUT_DIR, exist_ok=True)

SIZE = 1024
SS = 2  # 2x supersampling for razor-sharp antialiasing
S = SIZE * SS

def rounded_rect_mask(w, h, r):
    m = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(m)
    d.rounded_rectangle([0, 0, w - 1, h - 1], radius=r, fill=255)
    return m

def iso(gx, gy, gz, cx, cy, scale):
    """Isometric projection: gx right-down, gy left-down, gz up."""
    x = cx + (gx - gy) * 0.8660254 * scale
    y = cy + (gx + gy) * 0.5 * scale - gz * scale
    return (x, y)

def draw_voxel(draw, gx, gy, gz, sx, sy, sz, cx, cy, scale, top_c, left_c, right_c, edge_c=None, edge_w=2):
    p000 = iso(gx, gy, gz, cx, cy, scale)
    p100 = iso(gx + sx, gy, gz, cx, cy, scale)
    p010 = iso(gx, gy + sy, gz, cx, cy, scale)
    p110 = iso(gx + sx, gy + sy, gz, cx, cy, scale)
    p001 = iso(gx, gy, gz + sz, cx, cy, scale)
    p101 = iso(gx + sx, gy, gz + sz, cx, cy, scale)
    p011 = iso(gx, gy + sy, gz + sz, cx, cy, scale)
    p111 = iso(gx + sx, gy + sy, gz + sz, cx, cy, scale)

    # Left face (y + sy)
    draw.polygon([p010, p110, p111, p011], fill=left_c)
    # Right face (x + sx)
    draw.polygon([p100, p110, p111, p101], fill=right_c)
    # Top face (z + sz)
    draw.polygon([p001, p101, p111, p011], fill=top_c)

    if edge_c:
        draw.line([p001, p101, p111, p011, p001], fill=edge_c, width=edge_w)
        draw.line([p011, p010, p110, p111], fill=edge_c, width=edge_w)
        draw.line([p101, p100, p110], fill=edge_c, width=edge_w)

# Base canvas
img = Image.new("RGBA", (S, S), (9, 9, 11, 255))

# Subtle radial obsidian background gradient
bg_grad = Image.new("RGBA", (S, S), (0, 0, 0, 0))
bd = ImageDraw.Draw(bg_grad)
for i in range(60, 0, -1):
    t = i / 60.0
    r = int(S * 0.62 * t)
    alpha = int(38 * (1.0 - t) ** 1.6)
    bd.ellipse([S // 2 - r, int(S * 0.44) - r, S // 2 + r, int(S * 0.44) + r], fill=(255, 255, 255, alpha))
img = Image.alpha_composite(img, bg_grad)

# Faint topographic contour rings on background
topo = Image.new("RGBA", (S, S), (0, 0, 0, 0))
td = ImageDraw.Draw(topo)
for k in range(1, 14):
    pts = []
    rad = k * (S * 0.048)
    for a in range(0, 365, 5):
        ang = math.radians(a)
        wob = math.sin(ang * 3 + k * 0.6) * (S * 0.018) + math.cos(ang * 5 - k * 0.4) * (S * 0.008)
        px = S * 0.5 + (rad + wob) * math.cos(ang) * 1.15
        py = S * 0.52 + (rad + wob) * math.sin(ang) * 0.72
        pts.append((px, py))
    td.line(pts, fill=(255, 255, 255, 20), width=2)
img = Image.alpha_composite(img, topo)

# Soft glow behind main isometric block slice
glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
gd = ImageDraw.Draw(glow)
gd.ellipse([int(S * 0.20), int(S * 0.22), int(S * 0.80), int(S * 0.78)], fill=(255, 255, 255, 34))
glow = glow.filter(ImageFilter.GaussianBlur(radius=95))
img = Image.alpha_composite(img, glow)

# Draw isometric voxel terrain + skyscraper block slice
layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ld = ImageDraw.Draw(layer)

cx, cy = S * 0.50, S * 0.56
sc = S * 0.088

# Deep geological base slab (obsidian strata)
draw_voxel(
    ld, -3, -3, -2.1, 6, 6, 2.1, cx, cy, sc,
    top_c=(38, 38, 44, 255),
    left_c=(22, 22, 27, 255),
    right_c=(15, 15, 19, 255),
    edge_c=(255, 255, 255, 65),
    edge_w=3,
)

# Subtle strata contour lines on left & right base faces
for z_off, alpha in [(-0.7, 90), (-1.4, 55)]:
    ld.line([iso(-3, 3, z_off, cx, cy, sc), iso(3, 3, z_off, cx, cy, sc)], fill=(255, 255, 255, alpha), width=3)
    ld.line([iso(3, -3, z_off, cx, cy, sc), iso(3, 3, z_off, cx, cy, sc)], fill=(255, 255, 255, int(alpha * 0.75)), width=3)

# Grid of monochrome voxel terrain & city towers (sorted back-to-front by gx + gy)
heights = {
    (-2, -2): 0.9, (-1, -2): 1.2, (0, -2): 1.6, (1, -2): 1.1, (2, -2): 0.6,
    (-2, -1): 1.4, (-1, -1): 3.2, (0, -1): 2.6, (1, -1): 1.5, (2, -1): 0.7,
    (-2,  0): 1.1, (-1,  0): 2.0, (0,  0): 4.1, (1,  0): 2.4, (2,  0): 0.9,
    (-2,  1): 0.6, (-1,  1): 1.3, (0,  1): 1.9, (1,  1): 1.4, (2,  1): 0.5,
    (-2,  2): 0.3, (-1,  2): 0.5, (0,  2): 0.8, (1,  2): 0.6, (2,  2): 0.3,
}

# Subtle water ribbon carve (darker glassy flat tiles)
water = {(2, -1), (2, 0), (2, 1), (1, 2), (2, 2)}

cells = sorted(heights.keys(), key=lambda p: (p[0] + p[1], p[0]))
for (gx, gy) in cells:
    h = heights[(gx, gy)]
    is_w = (gx, gy) in water
    if is_w:
        top_c = (72, 76, 86, 235)
        left_c = (32, 34, 40, 240)
        right_c = (20, 21, 26, 240)
        edge_c = (255, 255, 255, 110)
    else:
        # Brighter tops for taller hero towers
        b = min(255, int(115 + h * 34))
        top_c = (b, b, min(255, b + 3), 255)
        left_c = (max(28, int(b * 0.48)), max(28, int(b * 0.48)), max(32, int(b * 0.51)), 255)
        right_c = (max(18, int(b * 0.30)), max(18, int(b * 0.30)), max(22, int(b * 0.33)), 255)
        edge_c = (255, 255, 255, 165 if h >= 2.4 else 85)

    draw_voxel(ld, gx - 0.5, gy - 0.5, 0.0, 0.94, 0.94, h, cx, cy, sc, top_c, left_c, right_c, edge_c, edge_w=2)

# Specular peak highlight cap on tallest center tower
draw_voxel(
    ld, -0.5, -0.5, 4.1, 0.94, 0.94, 0.22, cx, cy, sc,
    top_c=(255, 255, 255, 255),
    left_c=(210, 212, 220, 255),
    right_c=(170, 172, 182, 255),
    edge_c=(255, 255, 255, 255),
    edge_w=3,
)

img = Image.alpha_composite(img, layer)

# Specular rounded-square inner rim border
rim = Image.new("RGBA", (S, S), (0, 0, 0, 0))
rd = ImageDraw.Draw(rim)
pad = int(S * 0.02)
radius = int(S * 0.22)
rd.rounded_rectangle([pad, pad, S - pad, S - pad], radius=radius, outline=(255, 255, 255, 58), width=4)
rd.rounded_rectangle([pad + 4, pad + 4, S - pad - 4, S - pad - 4], radius=radius - 4, outline=(255, 255, 255, 20), width=2)
img = Image.alpha_composite(img, rim)

# Clip to rounded square icon silhouette
mask = rounded_rect_mask(S, S, radius)
final = Image.new("RGBA", (S, S), (0, 0, 0, 0))
final.paste(img, (0, 0), mask)

# Downsample to 1024x1024
final_1024 = final.resize((SIZE, SIZE), Image.Resampling.LANCZOS)
png_path = os.path.join(OUT_DIR, "icon.png")
ico_path = os.path.join(OUT_DIR, "icon.ico")
final_1024.save(png_path, "PNG")
final_1024.save(
    ico_path,
    format="ICO",
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
print(f"Saved {png_path} and {ico_path}")
