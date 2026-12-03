sampleSrt = """1
00:00:00,000 --> 00:00:01,320
NVIDIA's board announced

2
00:00:01,320 --> 00:00:02,680
Thursday that CEO

3
00:00:02,680 --> 00:00:04,020
Jensen Huang is stepping down.
"""

import re

def parse_srt(srt_content):
    blocks = re.split(r'\n\s*\n', srt_content.strip())
    entries = []
    for b in blocks:
        lines = [l.strip() for l in b.splitlines() if l.strip()]
        if not lines: continue
        time_idx = -1
        for idx, l in enumerate(lines):
            if '-->' in l:
                time_idx = idx
                break
        if time_idx == -1: continue
        parts = lines[time_idx].split('-->')
        if len(parts) < 2: continue
        
        def to_sec(s):
            m = re.search(r'(\d+):(\d+):(\d+)[,\.](\d+)', s)
            if not m: return 0.0
            return int(m.group(1))*3600 + int(m.group(2))*60 + int(m.group(3)) + int(m.group(4).ljust(3, '0')[:3])/1000.0
            
        st = to_sec(parts[0])
        en = to_sec(parts[1])
        txt = ' '.join(lines[time_idx+1:])
        txt = re.sub(r'<[^>]+>', '', txt).strip()
        if txt:
            entries.append({'start': round(st, 2), 'dur': round(max(0.3, en - st), 2), 'text': txt})
    return entries

print("Parsed entries:", parse_srt(sampleSrt))

