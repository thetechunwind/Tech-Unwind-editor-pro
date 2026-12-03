import math

def project_point(x3d, y3d, z3d, x_cam, y_cam, d_cam):
    s = d_cam / (d_cam - z3d)
    x2d = x_cam + (x3d - x_cam) * s
    y2d = y_cam + (y3d - y_cam) * s
    return x2d, y2d, s

# Let's test a 1920x1080 canvas
w, h = 1920, 1080
x_cam, y_cam = w / 2, h / 2
d_cam = 1600

# Center panel is [640, 1280], width 640
# Right flap hinges at x=1280, extends dirX=+1, width 640
hinge_x = 1280
hinge_y = (1080 - 720) / 2 # 180
panel_h = 720
dirX = 1
panel_w = 640

for deg in [180, 135, 90, 45, 0]:
    rad = math.radians(deg)
    # Check edge at u=1
    u = 1.0
    x3d = hinge_x + dirX * u * panel_w * math.cos(rad)
    z3d = u * panel_w * math.sin(rad) * 0.7 # max depth
    y3d_top = hinge_y
    y3d_bot = hinge_y + panel_h
    
    xt, yt, st = project_point(x3d, y3d_top, z3d, x_cam, y_cam, d_cam)
    xb, yb, sb = project_point(x3d, y3d_bot, z3d, x_cam, y_cam, d_cam)
    
    print(f"Angle {deg:3d}°: x3d={x3d:.1f}, z3d={z3d:.1f} -> x2d={xt:.1f}, top={yt:.1f}, bot={yb:.1f}, height={yb-yt:.1f}")

