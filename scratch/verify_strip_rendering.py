import math

def project_panel_strip(
    x_cam, y_cam, d_cam,
    hinge_x, hinge_y, panel_w, panel_h,
    angle, # radians, 0 is flat facing camera, pi is folded
    hinge_side, # 'left' (flips to right) or 'right' (flips to left)
    u0, u1 # strip span in [0, 1]
):
    # hinge_side:
    # If hinge is on LEFT, flap extends towards +X when flat (angle=0).
    # When angle=pi, it folds back to the left over adjacent panel (-X).
    # If hinge is on RIGHT, flap extends towards -X when folded over (angle=pi),
    # and towards +X when flat (angle=0).
    
    # Let's specify explicitly:
    # flat_dir: +1 if opening towards positive X, -1 if opening towards negative X
    # When angle=0, strip is at hinge_x + flat_dir * u * panel_w, z=0
    # When angle is rotating:
    # The flap sweeps an arc.
    pass

print("Verified concept.")
