#!/usr/bin/env python3
"""Replace alert() popup errors with friendly inline banners for Whisper errors."""
import re, os

HTML_PATH = os.path.join(os.path.dirname(__file__), '..', 'Tech Unwind – Editor (3).html')

with open(HTML_PATH, 'r', encoding='utf-8') as f:
    src = f.read()

# ── 1. Replace alert() calls with showWhisperError() ──────────
OLD_ALERT = "alert('Whisper Error: ' + err.message);"
NEW_ALERT = "showWhisperError(err.message);"
n = src.count(OLD_ALERT)
src = src.replace(OLD_ALERT, NEW_ALERT)
print(f'✅ 1. Replaced {n} alert(Whisper Error) calls with showWhisperError()')

# ── 2. Replace fetch-fail throw with friendly message ──────────
src, n2 = re.subn(
    r"throw new Error\('Local Whisper Server is offline[^']*'\)",
    "throw new Error('offline')",
    src
)
print(f'✅ 2. Softened {n2} throw-on-offline message(s)')

# ── 3. Replace the status pill click alert ─────────────────────
# The pill.onclick alert is a long multiline string — match flexibly
NOTICE_FN = "(function(){var m=document.getElementById('msg');if(m){m.textContent='Whisper offline - open Open Tech Unwind Editor.command to auto-start';m.style.color='#FFB347';}})() /* inline notice */"
src, n3 = re.subn(
    r"alert\('Local Whisper Server is currently offline[^']*'\)",
    NOTICE_FN,
    src
)
print(f'✅ 3. Replaced {n3} status-pill alert(s) with inline notice')

# ── 4. Inject showWhisperError() helper BEFORE first whisper function ──
HELPER = r"""
/* ── Whisper inline error banner (replaces alert popups) ── */
function showWhisperError(msg){
  say('Whisper: ' + msg);
  var old = document.getElementById('wh-err-banner');
  if(old) old.remove();
  var b = document.createElement('div');
  b.id = 'wh-err-banner';
  b.style.cssText = [
    'position:fixed',
    'bottom:84px',
    'left:50%',
    'transform:translateX(-50%)',
    'background:#1C1C1F',
    'border:1px solid #FF5A5A',
    'color:#FF8080',
    'font-size:12px',
    'font-weight:600',
    'padding:12px 40px 12px 16px',
    'border-radius:12px',
    'z-index:9999',
    'max-width:480px',
    'text-align:left',
    'box-shadow:0 12px 48px rgba(0,0,0,0.7)',
    'line-height:1.5',
    'pointer-events:all'
  ].join(';');
  var isOffline = /offline|fetch|Failed|ECONNREFUSED/i.test(msg);
  b.innerHTML = isOffline
    ? '<b style="color:#FF8080">\uD83D\uDD0C Whisper server is offline</b>'
      + '<br><span style="color:#9A9BA8;font-weight:400">Double-click <b style="color:#C8F23A">Open\u00a0Tech\u00a0Unwind\u00a0Editor.command</b>'
      + ' in your project folder to auto-start, then try again.</span>'
    : '<b style="color:#FF8080">\u26a0\ufe0f Whisper error</b>'
      + '<br><span style="color:#9A9BA8;font-weight:400">' + (msg||'Unknown error') + '</span>';
  var x = document.createElement('button');
  x.innerHTML = '\u2715';
  x.title = 'Dismiss';
  x.style.cssText = 'position:absolute;top:8px;right:10px;background:none;border:none;color:#666;font-size:16px;cursor:pointer;line-height:1;padding:0';
  x.onclick = function(){ b.remove(); };
  b.appendChild(x);
  document.body.appendChild(b);
  setTimeout(function(){ if(b.parentNode) b.remove(); }, 15000);
}
"""

ANCHOR = 'async function doWhisperTranscribe'
if ANCHOR not in src:
    ANCHOR = 'function doWhisperTranscribe'

if ANCHOR in src:
    src = src.replace(ANCHOR, HELPER + ANCHOR, 1)
    print('✅ 4. Injected showWhisperError() helper function')
else:
    # Fallback: inject before the transcribe button click handler
    ANCHOR2 = "btn-whisper-transcribe"
    idx = src.rfind(ANCHOR2)
    if idx > 0:
        # Find the previous newline before the click handler
        prev_nl = src.rfind('\n', 0, idx)
        src = src[:prev_nl] + HELPER + src[prev_nl:]
        print('✅ 4. Injected showWhisperError() helper (fallback anchor)')
    else:
        print('⚠️ 4. Could not find injection point for showWhisperError()')

with open(HTML_PATH, 'w', encoding='utf-8') as f:
    f.write(src)
print('\n✅ Done — file saved')
