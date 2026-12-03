def fit_image(img_w, img_h, canvas_w, canvas_h, margin_scale=0.82):
    ar_img = img_w / img_h
    max_w = canvas_w * margin_scale
    max_h = canvas_h * margin_scale
    
    if max_w / max_h > ar_img:
        final_h = max_h
        final_w = final_h * ar_img
    else:
        final_w = max_w
        final_h = final_w / ar_img
        
    final_x = (canvas_w - final_w) / 2
    final_y = (canvas_h - final_h) / 2
    return final_x, final_y, final_w, final_h

cases = [
    ("Landscape img on 16:9 canvas", 1920, 1080, 1920, 1080),
    ("Portrait img on 16:9 canvas", 1080, 1920, 1920, 1080),
    ("Square img on 16:9 canvas", 1000, 1000, 1920, 1080),
    ("Landscape img on 9:16 portrait canvas", 1920, 1080, 1080, 1920),
    ("Portrait img on 9:16 portrait canvas", 1080, 1920, 1080, 1920),
]

for label, iw, ih, cw, ch in cases:
    x, y, w, h = fit_image(iw, ih, cw, ch)
    print(f"{label}: canvas={cw}x{ch}, img={iw}x{ih} -> rect={w:.1f}x{h:.1f} at ({x:.1f}, {y:.1f}), AR match: {abs((w/h) - (iw/ih)) < 1e-6}")
