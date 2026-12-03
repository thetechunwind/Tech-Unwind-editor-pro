import math

def get_trifold_angles(p):
    # p in [0, 1]
    # Panel 0: Center (stationary)
    # Panel 1: Right flap unfolds first (p from 0.05 to 0.52)
    # Panel 2: Left flap unfolds second (p from 0.45 to 0.92)
    def smooth(t):
        t = max(0.0, min(1.0, t))
        return 1.0 - math.pow(1.0 - t, 3) # easeOutCubic
    
    # Flap 1 (right) starts folded over (180 deg) and opens to 0 deg
    p1 = smooth((p - 0.08) / 0.44)
    # Damped spring settle when reaching 1
    if p1 >= 0.9:
        sp = (p1 - 0.9) / 0.1
        bounce = math.sin(sp * math.pi * 3) * math.exp(-sp * 4) * 0.04
        p1 = min(1.0, p1 + bounce)
    ang1 = (1.0 - p1) * math.pi

    # Flap 2 (left) starts folded over (180 deg) and opens to 0 deg
    p2 = smooth((p - 0.48) / 0.44)
    if p2 >= 0.9:
        sp = (p2 - 0.9) / 0.1
        bounce = math.sin(sp * math.pi * 3) * math.exp(-sp * 4) * 0.04
        p2 = min(1.0, p2 + bounce)
    ang2 = (1.0 - p2) * math.pi

    return ang1, ang2

for t in [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]:
    a1, a2 = get_trifold_angles(t)
    print(f"t={t:.2f} -> right flap: {math.degrees(a1):.1f}°, left flap: {math.degrees(a2):.1f}°")
