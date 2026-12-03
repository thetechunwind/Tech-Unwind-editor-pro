#!/usr/bin/env python3
import sys

html_file = "Tech Unwind – Editor (3).html"
with open(html_file, "r", encoding="utf-8") as f:
    content = f.read()

# 1. Update timeline toolbar: add "Paste SRT" button
old_tb = '<button class="tb-btn-sel" id="btn-sel-text" title="Click to select all text & caption clips on Layer 2">Select Text Layer</button>'
new_tb = '<button class="tb-btn-sel" id="btn-tb-paste-srt" style="background:rgba(200,242,58,0.15);border-color:var(--lime);color:var(--lime);font-weight:700" title="Paste or import SRT subtitles onto timeline (Track 1)">📋 Paste SRT</button><button class="tb-btn-sel" id="btn-sel-text" title="Click to select all text & caption clips on Layer 2">Select Text Layer</button>'

if old_tb in content:
    content = content.replace(old_tb, new_tb, 1)
    print("1. Injected Paste SRT button into timeline toolbar.")
else:
    print("Error: old_tb not found!")
    sys.exit(1)

# 2. Update Whisper sidebar: add Paste SRT button & update file input accept
old_sb_btns = '''    <button id="btn-whisper-import-json" type="button" class="tb-btn-sel" style="flex:1;font-size:11px;padding:4px" title="Import generated captions JSON">
      📂 Import JSON / TXT
    </button>
    <input type="file" id="whisper-json-file" accept=".json,.txt" style="display:none">'''

new_sb_btns = '''    <button id="btn-whisper-import-json" type="button" class="tb-btn-sel" style="flex:1;font-size:11px;padding:4px" title="Import generated captions JSON, TXT or SRT">
      📂 Import SRT/JSON
    </button>
    <button id="btn-whisper-paste-srt" type="button" class="tb-btn-sel" style="flex:1;font-size:11px;padding:4px;background:rgba(200,242,58,0.14);border-color:var(--lime);color:var(--lime);font-weight:700" title="Paste SRT text directly to timeline">
      📋 Paste SRT
    </button>
    <input type="file" id="whisper-json-file" accept=".json,.txt,.srt" style="display:none">'''

if old_sb_btns in content:
    content = content.replace(old_sb_btns, new_sb_btns, 1)
    print("2. Injected Paste SRT button and updated file input accept in Whisper sidebar.")
else:
    print("Error: old_sb_btns not found!")
    sys.exit(1)

# 3. Add Modal Dialog HTML right before </body>
modal_html = '''
<!-- SRT Import Modal Dialog -->
<div id="modal-srt" style="display:none;position:fixed;inset:0;background:rgba(0,0,0,0.78);backdrop-filter:blur(5px);z-index:9999;align-items:center;justify-content:center;padding:16px">
  <div style="background:#0D2B1D;border:1px solid rgba(200,242,58,0.35);border-radius:12px;width:100%;max-width:540px;box-shadow:0 24px 64px rgba(0,0,0,0.85);display:flex;flex-direction:column;overflow:hidden">
    <div style="padding:12px 18px;border-bottom:1px solid rgba(255,255,255,0.12);display:flex;align-items:center;justify-content:space-between">
      <div style="display:flex;align-items:center;gap:8px">
        <span style="font-size:18px">📋</span>
        <b style="font-size:13px;color:var(--lime)">Paste SRT Subtitles to Timeline</b>
      </div>
      <button id="modal-srt-close" type="button" style="background:none;border:none;color:var(--ash);font-size:18px;cursor:pointer;padding:2px 6px">✕</button>
    </div>
    <div style="padding:14px 18px;display:flex;flex-direction:column;gap:10px">
      <p style="margin:0;font-size:11px;color:var(--ash);line-height:1.4">
        Paste your <b>.srt</b> subtitle text below. Each subtitle cue will be created on <b>Track 1 (Layer 2)</b> with exact start and duration timing, ready to edit in the Inspector.
      </p>
      <textarea id="modal-srt-text" style="width:100%;height:160px;font-family:monospace;font-size:11px;background:#040E08;border:1px solid rgba(255,255,255,0.18);border-radius:8px;padding:8px 10px;color:var(--paper);resize:vertical" placeholder="1&#10;00:00:00,000 --> 00:00:01,500&#10;Nvidia's board announced&#10;&#10;2&#10;00:00:01,500 --> 00:00:03,000&#10;Jensen Huang is stepping down"></textarea>
      
      <div style="display:flex;flex-direction:column;gap:5px;font-size:11px;color:var(--paper);margin-top:2px">
        <label style="display:flex;align-items:center;gap:8px;cursor:pointer">
          <input type="checkbox" id="srt-opt-highlight" checked>
          <span>Auto-highlight key impact keywords with <b>*stars*</b> (lime accent color)</span>
        </label>
        <label style="display:flex;align-items:center;gap:8px;cursor:pointer">
          <input type="checkbox" id="srt-opt-upper" checked>
          <span>Convert captions to UPPERCASE (Tech Unwind story style)</span>
        </label>
        <label style="display:flex;align-items:center;gap:8px;cursor:pointer">
          <input type="checkbox" id="srt-opt-replace" checked>
          <span>Replace existing caption clips on Track 1</span>
        </label>
      </div>
      <div id="modal-srt-preview" style="font-size:11px;color:var(--lime);font-weight:700;min-height:16px"></div>
    </div>
    <div style="padding:10px 18px;background:rgba(0,0,0,0.25);border-top:1px solid rgba(255,255,255,0.08);display:flex;justify-content:flex-end;gap:8px">
      <button id="modal-srt-cancel" type="button" style="padding:6px 14px;font-size:12px;border-radius:8px;background:transparent;border:1px solid rgba(255,255,255,0.2);color:var(--paper)">Cancel</button>
      <button id="modal-srt-submit" type="button" class="go" style="padding:6px 18px;font-size:12px;border-radius:8px;font-weight:700">⚡ Build Captions on Track 1</button>
    </div>
  </div>
</div>
'''

if 'id="modal-srt"' not in content:
    content = content.replace('</body>', modal_html + '\n</body>', 1)
    print("3. Injected modal-srt HTML before </body>.")

# 4. Add SRT Parser, Global Paste & Drag-Drop JS logic
srt_js = '''
/* ===== SRT Subtitle Parser & Timeline Integration ===== */
function parseSrtTime(str){
  if(!str) return 0;
  var m = str.trim().match(/(\\d+):(\\d+):(\\d+)[,\\.](\\d+)/);
  if(!m) return 0;
  var hrs = parseInt(m[1], 10);
  var mins = parseInt(m[2], 10);
  var secs = parseInt(m[3], 10);
  var ms = parseInt(m[4].padEnd(3, '0').slice(0, 3), 10);
  return hrs * 3600 + mins * 60 + secs + ms / 1000;
}

function isSrtFormat(text){
  if(!text || typeof text !== 'string') return false;
  return /\\d{1,2}:\\d{2}:\\d{2}[,\\.]\\d{2,3}\\s*-->\\s*\\d{1,2}:\\d{2}:\\d{2}[,\\.]\\d{2,3}/.test(text);
}

function parseSrt(srtContent){
  var blocks = srtContent.replace(/\\r\\n/g, '\\n').replace(/\\r/g, '\\n').trim().split(/\\n\\s*\\n/);
  var entries = [];
  for(var i = 0; i < blocks.length; i++){
    var lines = blocks[i].split('\\n').map(function(l){ return l.trim(); }).filter(Boolean);
    if(!lines.length) continue;
    var timeLineIdx = -1;
    for(var j = 0; j < lines.length; j++){
      if(lines[j].indexOf('-->') !== -1){
        timeLineIdx = j;
        break;
      }
    }
    if(timeLineIdx === -1) continue;
    var timeParts = lines[timeLineIdx].split('-->');
    if(timeParts.length < 2) continue;
    var startT = parseSrtTime(timeParts[0]);
    var endT = parseSrtTime(timeParts[1]);
    var dur = Math.max(0.3, endT - startT);
    var textLines = lines.slice(timeLineIdx + 1);
    var text = textLines.join(' ').replace(/<[^>]+>/g, '').trim();
    if(text){
      entries.push({
        start: +startT.toFixed(2),
        dur: +dur.toFixed(2),
        text: text
      });
    }
  }
  return entries;
}

function importSrtToTimeline(srtText, opts){
  opts = Object.assign({
    highlight: true,
    upper: true,
    replace: true,
    size: 11
  }, opts || {});

  var entries = parseSrt(srtText);
  if(!entries || !entries.length){
    say('No valid SRT subtitle blocks found in text.');
    return 0;
  }

  // 1. If replace is enabled, remove existing clips on Track 1 (Captions)
  if(opts.replace){
    PRJ.clips = PRJ.clips.filter(function(c){ return c.track !== 1; });
  }

  var addedClips = [];
  var scriptLines = [];

  for(var i = 0; i < entries.length; i++){
    var item = entries[i];
    var text = item.text;
    if(opts.highlight && typeof highlightCaptionText === 'function'){
      text = highlightCaptionText(text);
    }
    scriptLines.push(text);

    var wc = capTok(text).length || 1;
    var step = Math.min(0.28, Math.max(0.12, (item.dur - 0.4) / Math.max(1, wc)));

    var c = addClip({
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
    addedClips.push(c);
  }

  // Also update Story Builder script textarea
  if($('sbtext') && scriptLines.length){
    $('sbtext').value = scriptLines.join('\\n');
  }

  // Select all new caption clips
  if(addedClips.length > 0){
    PRJ.sels = addedClips.map(function(c){ return c.id; });
    PRJ.sel = addedClips[0].id;
    seek(addedClips[0].start);
  }

  layout();
  renderProps();
  DIRTY = true;
  say('Imported ' + addedClips.length + ' editable captions from SRT onto Track 1! Press Space to preview.');
  return addedClips.length;
}

// SRT Modal Controller
function openSrtModal(initialText){
  var m = $('modal-srt');
  if(!m) return;
  m.style.display = 'flex';
  var ta = $('modal-srt-text');
  if(ta){
    if(initialText) ta.value = initialText;
    ta.focus();
    updateSrtModalPreview();
  }
}

function closeSrtModal(){
  var m = $('modal-srt');
  if(m) m.style.display = 'none';
}

function updateSrtModalPreview(){
  var ta = $('modal-srt-text');
  var prev = $('modal-srt-preview');
  if(!ta || !prev) return;
  var txt = ta.value.trim();
  if(!txt){ prev.textContent = ''; return; }
  var entries = parseSrt(txt);
  if(entries.length > 0){
    var maxT = entries[entries.length - 1].start + entries[entries.length - 1].dur;
    prev.textContent = '✓ Detected ' + entries.length + ' subtitle cue(s) spanning ' + entries[0].start.toFixed(2) + 's to ' + maxT.toFixed(2) + 's.';
    prev.style.color = 'var(--lime)';
  } else {
    prev.textContent = 'Waiting for valid SRT timecodes (e.g. 00:00:01,000 --> 00:00:03,000)...';
    prev.style.color = 'var(--ash)';
  }
}

if($('modal-srt-text')){
  $('modal-srt-text').addEventListener('input', updateSrtModalPreview);
}
if($('modal-srt-close')) $('modal-srt-close').onclick = closeSrtModal;
if($('modal-srt-cancel')) $('modal-srt-cancel').onclick = closeSrtModal;

if($('modal-srt-submit')){
  $('modal-srt-submit').onclick = function(){
    var ta = $('modal-srt-text');
    var txt = ta ? ta.value.trim() : '';
    if(!txt){ say('Please paste some SRT subtitle text first.'); return; }
    var opts = {
      highlight: $('srt-opt-highlight') ? $('srt-opt-highlight').checked : true,
      upper: $('srt-opt-upper') ? $('srt-opt-upper').checked : true,
      replace: $('srt-opt-replace') ? $('srt-opt-replace').checked : true
    };
    var n = importSrtToTimeline(txt, opts);
    if(n > 0){
      closeSrtModal();
    }
  };
}

if($('btn-tb-paste-srt')) $('btn-tb-paste-srt').onclick = function(){ openSrtModal(); };
if($('btn-whisper-paste-srt')) $('btn-whisper-paste-srt').onclick = function(){ openSrtModal(); };

// Intercept Global Paste (Cmd+V / Ctrl+V): if clipboard has SRT text, auto-import!
window.addEventListener('paste', function(e){
  var active = document.activeElement;
  if(active && (active.tagName === 'INPUT' || active.tagName === 'TEXTAREA')){
    return; // User is pasting inside an input or textarea
  }
  var text = (e.clipboardData || window.clipboardData).getData('text');
  if(text && isSrtFormat(text)){
    e.preventDefault();
    openSrtModal(text);
    say('Detected SRT subtitle in clipboard! Confirm import below.');
  }
});
'''

target_anchor = "/* ===== Drag and Drop Media into Timeline and Canvas ===== */"
if target_anchor in content:
    content = content.replace(target_anchor, srt_js + "\n" + target_anchor, 1)
    print("4. Injected SRT Engine JavaScript.")
else:
    print("Error: target_anchor not found!")
    sys.exit(1)

# 5. Also update drop listener to handle .srt files directly
old_drop_check = "if(e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0){"
new_drop_check = """if(e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0){
      var rawFiles = Array.prototype.slice.call(e.dataTransfer.files);
      var srtFile = rawFiles.find(function(f){ return f.name.toLowerCase().endsWith('.srt'); });
      if(srtFile){
        var reader = new FileReader();
        reader.onload = function(evt){
          var srtTxt = evt.target.result;
          if(isSrtFormat(srtTxt)){
            importSrtToTimeline(srtTxt, { highlight: true, upper: true, replace: true });
            say('Loaded ' + srtFile.name + ' directly into Track 1 captions!');
          } else {
            say('Could not parse ' + srtFile.name + ' as valid SRT.');
          }
        };
        reader.readAsText(srtFile);
        return;
      }"""

if old_drop_check in content:
    content = content.replace(old_drop_check, new_drop_check, 1)
    print("5. Added .srt file drag-and-drop support to timeline drop listener.")
else:
    print("Warning: old_drop_check not found, checking...")

# 6. Also update whisper-json-file onchange to handle .srt files
old_w_json = "if(f.name.endsWith('.json')){"
new_w_json = """if(f.name.toLowerCase().endsWith('.srt')){
          if(isSrtFormat(str)){
            importSrtToTimeline(str, { highlight: true, upper: true, replace: true });
            say('Imported ' + f.name + ' as editable captions on Track 1!');
          }
        } else if(f.name.endsWith('.json')){"""

if old_w_json in content:
    content = content.replace(old_w_json, new_w_json, 1)
    print("6. Added .srt support to Whisper file import.")
else:
    print("Warning: old_w_json not found!")

with open(html_file, "w", encoding="utf-8") as f:
    f.write(content)

print("Updated Tech Unwind – Editor (3).html with SRT support successfully!")

