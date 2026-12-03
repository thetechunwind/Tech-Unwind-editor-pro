#!/usr/bin/env python3
"""
Revert ONLY the accent/text colors back to original lime-green.
Keep the dark gray backgrounds intact.
"""
import os

HTML_PATH = os.path.join(os.path.dirname(__file__), '..', 'Tech Unwind – Editor (3).html')

with open(HTML_PATH, 'r', encoding='utf-8') as f:
    src = f.read()

# ── Revert accent colors only (backgrounds stay dark/gray) ──────────────
# --lime was changed from #C8F23A → #A8B4C8  → revert
# --ash  was changed from #9BAD9C → #7A7D88  → revert (it's muted label text)
# --paper was changed from #F2F5EA → #E8E9ED → revert (main white text)
# rgba(168,180,200, was changed from rgba(200,242,58, → revert
# #C8D0E0 was changed from #E3F9A8 → revert (mint highlight)

revert_map = [
    # CSS variable values in :root
    ('--lime:#A8B4C8',     '--lime:#C8F23A'),
    ('--ash:#7A7D88',      '--ash:#9BAD9C'),
    ('--paper:#E8E9ED',    '--paper:#F2F5EA'),

    # All the lime hex occurrences (buttons, borders, focus rings, text)
    ('#A8B4C8',            '#C8F23A'),

    # rgba accent (button backgrounds, hover states, badges, borders)
    ('rgba(168,180,200,',  'rgba(200,242,58,'),

    # Mint/highlight color (#E3F9A8 was changed to #C8D0E0)
    ('#C8D0E0',            '#E3F9A8'),

    # Paper/white text (#F2F5EA was changed to #E8E9ED)
    ('#E8E9ED',            '#F2F5EA'),

    # C.LIME constant in JS globals
    ("LIME:'#A8B4C8'",     "LIME:'#C8F23A'"),

    # k-anim timeline chip: revert to lime gradient (animation clips)
    ('.k-anim{background:linear-gradient(#5B6DA0,#3D4F7A)}',
     '.k-anim{background:linear-gradient(#C8F23A,#9bbd28)}'),

    # k-audio timeline chip: revert to lime-tinted
    ('.k-audio{background:linear-gradient(#8A7A5A,#5A4A3A)}',
     '.k-audio{background:linear-gradient(#E3F9A8,#9bbd28)}'),

    # Lane audio row highlight (was rgba(168,...) → already caught above)
]

total = 0
for old, new in revert_map:
    count = src.count(old)
    if count:
        src = src.replace(old, new)
        print(f'  ✅  x{count}  {old[:55]}')
        total += count
    else:
        print(f'  —  not found: {old[:55]}')

with open(HTML_PATH, 'w', encoding='utf-8') as f:
    f.write(src)

print(f'\n✅ Reverted {total} accent/text color changes.')
print('   Backgrounds remain dark gray, accents restored to lime green.')

