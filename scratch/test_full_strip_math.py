import math

def test_panel_strips():
    w, h = 1920, 1080
    xc, yc = w / 2, h / 2
    dcam = 1500
    hx = 1280
    hy = 180
    pw = 640
    ph = 720
    hingeDir = 1 # opens to right
    N = 24
    
    for deg in [180, 150, 120, 90, 60, 30, 0]:
        ang = math.radians(deg)
        strips = []
        for i in range(N):
            u0 = i / N
            u1 = (i + 1) / N
            
            # calculate u0
            x3d_0 = hx + hingeDir * u0 * pw * math.cos(ang)
            z3d_0 = u0 * pw * math.sin(ang) * 0.5
            s0 = dcam / (dcam - z3d_0)
            x2d_0 = xc + (x3d_0 - xc) * s0
            y_top_0 = yc + (hy - yc) * s0
            y_bot_0 = yc + (hy + ph - yc) * s0
            
            # calculate u1
            x3d_1 = hx + hingeDir * u1 * pw * math.cos(ang)
            z3d_1 = u1 * pw * math.sin(ang) * 0.5
            s1 = dcam / (dcam - z3d_1)
            x2d_1 = xc + (x3d_1 - xc) * s1
            y_top_1 = yc + (hy - yc) * s1
            y_bot_1 = yc + (hy + ph - yc) * s1
            
            xmin = min(x2d_0, x2d_1)
            xmax = max(x2d_0, x2d_1)
            ws = xmax - xmin
            yt = (y_top_0 + y_top_1) / 2
            yb = (y_bot_0 + y_bot_1) / 2
            hs = yb - yt
            strips.append((xmin, xmax, ws, yt, yb, hs))
            
        total_w = sum(s[2] for s in strips)
        min_x = min(s[0] for s in strips)
        max_x = max(s[1] for s in strips)
        span = max_x - min_x
        print(f"Deg {deg:3d}°: span={span:6.1f}px, sum_w={total_w:6.1f}px, x_range=[{min_x:6.1f}, {max_x:6.1f}], height_at_tip={strips[-1][5]:5.1f}px")

test_panel_strips()
