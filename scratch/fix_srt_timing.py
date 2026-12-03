#!/usr/bin/env python3
"""
Fix SRT import timing bug in Tech Unwind – Editor (3).html
Problem: addClip() calls freeStart() which repositions clips and destroys SRT timecodes.
Fix: Replace addClip() call in importSrtToTimeline() with a direct PRJ.clips.push()
     that bypasses freeStart() entirely.
"""
import re, sys, os

HTML_FILE = os.path.join(os.path.dirname(__file__), '..', 'Tech Unwind \u2013 Editor (3).html')
HTML_FILE = os.path.normpath(HTML_FILE)

with open(HTML_FILE, 'r', encoding='utf-8') as f:
    html = f.read()

# ── Find the bad block inside importSrtToTimeline ──────────────────────────
# We'll replace the entire for-loop body that contains the addClip() call.

OLD_BLOCK = '''    var c = addClip({
      kind: 'text',
      name: 'Caption ' + (i + 1) + ' (' + wc + 'w)',
      track: 1, // Layer 2 (Captions)
      start: item.start,
      dur: item.dur,
      tf: { y: 8 },
      txt: {
        text: text,
        style: 'caption',
        size: opts.size || 11,
        color: '#F2F5EA',
        hl: '#C8F23A',
        align: 'center',
        inA: 'build',
        outA: 'fade',
        step: step,
        delay: 0.05,
        upper: (opts.upper !== undefined ? opts.upper : true)
      }
    });
    addedClips.push(c);'''

NEW_BLOCK = '''    // Build clip directly — do NOT call addClip() because it calls freeStart()
    // which repositions clips and destroys SRT timecodes.
    var c = {
      id: PRJ.nid++,
      kind: 'text',
      name: 'Caption ' + (i + 1) + ' (' + wc + 'w)',
      track: 1,
      start: item.start,
      dur: item.dur,
      tf: { x: 0, y: 8, s: 1, r: 0, o: 1 },
      kf: {},
      ease: 'smooth',
      trim: 0,
      txt: {
        text: text,
        style: 'caption',
        size: opts.size || 11,
        color: '#F2F5EA',
        hl: '#C8F23A',
        align: 'center',
        inA: 'build',
        outA: 'fade',
        step: step,
        delay: 0.05,
        upper: (opts.upper !== undefined ? opts.upper : true)
      }
    };
    PRJ.clips.push(c);
    addedClips.push(c);'''

if OLD_BLOCK not in html:
    print("ERROR: Could not find the target block to replace. File may have changed.")
    print("\nSearching for partial match...")
    if 'addClip({' in html and 'importSrtToTimeline' in html:
        print("Found addClip({ and importSrtToTimeline — checking context...")
        idx = html.find('importSrtToTimeline')
        snippet = html[idx:idx+2000]
        addclip_idx = snippet.find('addClip({')
        if addclip_idx != -1:
            print(f"addClip( found at offset {addclip_idx} inside function:")
            print(repr(snippet[max(0,addclip_idx-50):addclip_idx+300]))
    sys.exit(1)

patched = html.replace(OLD_BLOCK, NEW_BLOCK, 1)
assert patched != html, "Replace did nothing!"

with open(HTML_FILE, 'w', encoding='utf-8') as f:
    f.write(patched)

print("✅ Patched importSrtToTimeline() — now uses PRJ.clips.push() bypassing freeStart()")
print(f"   File: {HTML_FILE}")

