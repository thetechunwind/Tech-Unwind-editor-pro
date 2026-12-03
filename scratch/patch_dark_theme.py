#!/usr/bin/env python3
"""
Retheme Tech Unwind Editor: Green → Dark/Gray
Replaces all CSS custom properties and hardcoded green colors.
"""
import re, sys, os

HTML_PATH = os.path.join(os.path.dirname(__file__), '..', 'Tech Unwind – Editor (3).html')

with open(HTML_PATH, 'r', encoding='utf-8') as f:
    src = f.read()

original_len = len(src)

# ══════════════════════════════════════════════════
# 1. CSS CUSTOM PROPERTIES (in :root block)
#    Old green palette → Dark/gray palette
# ══════════════════════════════════════════════════
# Old:  --deep:#0D2B1D  --forest:#134430  --moss:#1E6046
#       --lime:#C8F23A  --paper:#F2F5EA   --ink:#07170F  --ash:#9BAD9C
# New:  --deep:#111113  --forest:#1E1E22  --moss:#2C2C32
#       --lime:#A0A8B8  --paper:#E8E9ED   --ink:#0A0A0C  --ash:#7A7D88

ROOT_OLD = '--deep:#0D2B1D;--forest:#134430;--moss:#1E6046;--lime:#C8F23A;--paper:#F2F5EA;--ink:#07170F;--ash:#9BAD9C;'
ROOT_NEW = '--deep:#111113;--forest:#1E1E22;--moss:#2C2C32;--lime:#A8B4C8;--paper:#E8E9ED;--ink:#0A0A0C;--ash:#7A7D88;'

if ROOT_OLD in src:
    src = src.replace(ROOT_OLD, ROOT_NEW, 1)
    print('✅ 1. CSS :root variables updated')
else:
    print('⚠️ 1. :root block not found with exact match — trying partial')
    # Patch variable by variable
    replacements_root = [
        ('--deep:#0D2B1D', '--deep:#111113'),
        ('--forest:#134430', '--forest:#1E1E22'),
        ('--moss:#1E6046', '--moss:#2C2C32'),
        ('--lime:#C8F23A', '--lime:#A8B4C8'),
        ('--paper:#F2F5EA', '--paper:#E8E9ED'),
        ('--ink:#07170F', '--ink:#0A0A0C'),
        ('--ash:#9BAD9C', '--ash:#7A7D88'),
    ]
    for old, new in replacements_root:
        if old in src:
            src = src.replace(old, new)
            print(f'  ✅ Replaced {old}')
        else:
            print(f'  ⚠️ Not found: {old}')

# ══════════════════════════════════════════════════
# 2. HARDCODED GREEN HEX COLORS in CSS/HTML/JS
# ══════════════════════════════════════════════════
hex_map = {
    # Deep greens → dark grays
    '#0D2B1D': '#111113',
    '#091e14': '#0E0E10',
    '#040e08': '#080809',
    '#132219': '#141416',
    '#07170F': '#0A0A0C',
    '#07170f': '#0A0A0C',

    # Forest/moss greens → surface grays
    '#134430': '#1E1E22',
    '#1E6046': '#2C2C32',
    '#1a2e1a': '#1A1A1E',
    '#0f1f0f': '#131316',
    '#080e08': '#0C0C0F',
    '#1a1a1a': '#1A1A1E',

    # Lime accent → cool blue-gray accent
    '#C8F23A': '#A8B4C8',
    '#c8f23a': '#A8B4C8',
    'C8F23A': 'A8B4C8',  # unquoted in rgba

    # Lime variants in rgba / opacity combos
    'rgba(200,242,58,': 'rgba(168,180,200,',
    'rgba(200,242,58,.': 'rgba(168,180,200,.',

    # Greenish ash → neutral gray
    '#9BAD9C': '#7A7D88',
    '#9bad9c': '#7A7D88',

    # Paper / highlight tints
    '#F2F5EA': '#E8E9ED',
    '#f2f5ea': '#E8E9ED',
    '#E3F9A8': '#C8D0E0',
    '#e3f9a8': '#C8D0E0',

    # Stage/canvas backgrounds
    '#091e14': '#0E0E10',

    # Checkerboard on canvas (greenish) → neutral gray checkerboard
    '#1e2e25': '#222228',
    '#132219': '#181820',
}

change_count = 0
for old, new in hex_map.items():
    count = src.count(old)
    if count > 0:
        src = src.replace(old, new)
        print(f'  ✅ {old} → {new}  ({count} replacements)')
        change_count += count
    # else:
    #     print(f'  — Not found: {old}')

print(f'✅ 2. Hardcoded color replacements: {change_count} total')

# ══════════════════════════════════════════════════
# 3. accent-color: var(--lime) on range inputs stays (auto-inherits new --lime)
#    .go button: lime bg → keep as accent (now blue-gray)
#    .btn-deck-active: lime bg → keep (uses --lime var, already updated)
#    Focus ring: outline:var(--lime) → already updated via var
# ══════════════════════════════════════════════════

# Lane audio highlight: was green-tinted, now neutral
old_lane = '.lane-audio{background:rgba(200,242,58,0.025)!important}\n.lane-audio:nth-child(odd){background:rgba(200,242,58,0.05)!important}'
new_lane = '.lane-audio{background:rgba(168,180,200,0.025)!important}\n.lane-audio:nth-child(odd){background:rgba(168,180,200,0.05)!important}'
if old_lane in src:
    src = src.replace(old_lane, new_lane, 1)
    print('✅ 3. Audio lane highlight colors updated')

# ══════════════════════════════════════════════════
# 4. Update the .go button explicitly for blue-gray accent
# ══════════════════════════════════════════════════
# .go{background:var(--lime);color:var(--ink)...} — keep using CSS vars, already updated

# ══════════════════════════════════════════════════
# 5. Whisper/transcribe button bright green → accent gray
# ══════════════════════════════════════════════════
# The transcribe button uses #90FF44 or similar bright greens inline
# Replace any remaining bright web greens
inline_greens = [
    ('#90FF44', '#8899BB'),
    ('#90ff44', '#8899BB'),
    ('#7AE000', '#7A8FA8'),
    ('#7ae000', '#7A8FA8'),
    ('#A8FF3E', '#98AABF'),
    ('#a8ff3e', '#98AABF'),
    # Green glows
    ('rgba(0,255,100,', 'rgba(100,130,180,'),
    ('rgba(144,255,68,', 'rgba(136,153,187,'),
    ('rgba(120,230,0,', 'rgba(100,130,180,'),
    # Green text color inline
    ('color:#90FF44', 'color:#8899BB'),
    ('color:#C8F23A', 'color:#A8B4C8'),
    ('color:#c8f23a', 'color:#A8B4C8'),
    # Brand backgrounds in JS animation functions
    ("'#1a2e1a'", "'#1A1A1E'"),
    ("'#0f1f0f'", "'#131316'"),
    ("'#080e08'", "'#0C0C0F'"),
]
for old, new in inline_greens:
    count = src.count(old)
    if count > 0:
        src = src.replace(old, new)
        print(f'  ✅ Inline {old} → {new}  ({count}x)')

# ══════════════════════════════════════════════════
# 6. Whisper panel "Transcribe" button (the big green go button)
#    May have inline background color — make it accent
# ══════════════════════════════════════════════════
# The go button class uses --lime via var(--lime) which is already updated.
# Any inline style="background:#..." on that button:
src = re.sub(
    r'(background\s*:\s*)#[0-9a-fA-F]{6}(\s*;[^"]*?Transcribe)',
    r'\1#5A6A80\2',
    src
)

# ══════════════════════════════════════════════════
# Write patched file
# ══════════════════════════════════════════════════
with open(HTML_PATH, 'w', encoding='utf-8') as f:
    f.write(src)

print(f'\n✅ Retheme complete!')
print(f'   Before: {original_len:,} bytes')
print(f'   After:  {len(src):,} bytes')
print(f'   File: {HTML_PATH}')

