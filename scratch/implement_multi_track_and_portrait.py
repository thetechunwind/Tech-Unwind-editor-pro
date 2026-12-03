#!/usr/bin/env python3
"""
Comprehensive upgrade for Tech Unwind – Editor (3).html:
1. Multi-Layer Visual Support:
   - Multiple visual layers (Layer 1 Base, Layer 2 Media, Layer 3 Captions/Text, Layer 4 Graphics, Layer 5 Overlay...)
   - Stack multiple images/videos/cutouts on top of each other at the exact same timestamp
   - Independent scale, position, rotation, opacity, keyframing, z-ordering for each layer
   - Dynamic track addition ("➕ Visual Layer") and track re-assignment in inspector
2. Multiple Audio Tracks:
   - Multiple independent audio tracks (Audio 1 Voiceover, Audio 2 BGM Music, Audio 3 Sound FX, Audio 4 Ambience...)
   - Add background music, mouse clicks, typing sounds, transitions without overwriting voiceover
   - Independent volume, mute, fade-in, fade-out per clip and per track
   - Simultaneous real-time multi-track playback and mixed-down MP4 export with AAC audio
3. Expanded Portrait Workspace:
   - Toggleable right-side portrait deck layout
   - Preview display panel expands fully along the right side of the screen from top to bottom
   - Massive 9:16 video view without vertical squishing or cropping
   - Full timeline and editing tools accessible on the left/center
   - Seamless toggle via header button, stage view button, and Shift+P shortcut
"""

import os, sys, re

HTML_FILE = os.path.join(os.path.dirname(__file__), "..", "Tech Unwind \u2013 Editor (3).html")
HTML_FILE = os.path.normpath(HTML_FILE)

with open(HTML_FILE, "r", encoding="utf-8") as f:
    html = f.read()

print(f"Loaded {HTML_FILE} ({len(html)} bytes)")

# ─────────────────────────────────────────────────────────────────────────────
# 1. CSS UPGRADE: Workspace Grid, Portrait Workspace, Multi-Track Styles
# ─────────────────────────────────────────────────────────────────────────────

OLD_CSS_WS = '''.ws{flex:1;min-height:0;display:grid;grid-template-columns:250px 1fr 300px;gap:0;position:relative;overflow:hidden;transition:grid-template-columns .2s ease}
.ws.lib-hidden{grid-template-columns:0px 1fr 300px}
.ws.props-hidden{grid-template-columns:250px 1fr 0px}
.ws.lib-hidden.props-hidden,.ws.focus-mode{grid-template-columns:0px 1fr 0px}
.ws.lib-hidden .lib,.ws.props-hidden .props,.ws.focus-mode .lib,.ws.focus-mode .props{display:none}'''

NEW_CSS_WS = '''.ws{flex:1;min-height:0;display:grid;grid-template-columns:260px 1fr 310px;grid-template-rows:1fr 8px var(--tl-h, 240px);grid-template-areas:"lib stage props" "res res res" "tl tl tl";gap:0;position:relative;overflow:hidden;transition:grid-template-columns .2s ease}
.ws .lib{grid-area:lib;min-width:0;min-height:0}
.ws .stage{grid-area:stage;min-width:0;min-height:0}
.ws .props{grid-area:props;min-width:0;min-height:0}
.ws .resizer-h{grid-area:res}
.ws .tl{grid-area:tl;height:100%!important;border-top:1px solid rgba(255,255,255,0.12)}
.ws.lib-hidden{grid-template-columns:0px 1fr 310px}
.ws.props-hidden{grid-template-columns:260px 1fr 0px}
.ws.lib-hidden.props-hidden,.ws.focus-mode{grid-template-columns:0px 1fr 0px}
.ws.lib-hidden .lib,.ws.props-hidden .props,.ws.focus-mode .lib,.ws.focus-mode .props{display:none}

/* ─── Expanded Portrait Workspace (Right-Side Full-Height Display Deck) ─── */
.ws.portrait-workspace{grid-template-columns:270px 1fr minmax(360px, 460px);grid-template-rows:1fr 8px var(--tl-h, 260px);grid-template-areas:"lib props stage" "res res stage" "tl tl stage"}
.ws.portrait-workspace .lib{border-right:1px solid rgba(255,255,255,0.12)}
.ws.portrait-workspace .props{border-left:1px solid rgba(255,255,255,0.12);border-right:1px solid rgba(255,255,255,0.12);display:grid!important}
.ws.portrait-workspace .stage{border-left:1px solid rgba(255,255,255,0.15);box-shadow:-12px 0 32px rgba(0,0,0,0.55);height:100%!important;z-index:20}
.ws.portrait-workspace.lib-hidden{grid-template-columns:0px 1fr minmax(360px, 460px)}
.ws.portrait-workspace.props-hidden{grid-template-columns:280px 0px minmax(360px, 460px)}
.ws.portrait-workspace.focus-mode{grid-template-columns:0px 0px 1fr}

/* ─── Multi-Track Timeline & Audio Lanes ─── */
.lane-audio{background:rgba(200,242,58,0.025)!important}
.lane-audio:nth-child(odd){background:rgba(200,242,58,0.05)!important}
.lab{display:flex!important;align-items:center;justify-content:space-between;width:124px!important;padding:4px 6px!important;gap:4px;box-sizing:border-box}
.lab-info{display:flex;align-items:center;gap:5px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex:1}
.lab-icon{font-size:11px;flex:none}
.lab-name{font-size:11px;font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.lane-mute-btn{background:none;border:none;padding:2px 4px;font-size:11px;cursor:pointer;opacity:0.6;border-radius:4px;line-height:1;flex:none}
.lane-mute-btn:hover{opacity:1;background:rgba(255,255,255,0.12)}
.lane-mute-btn.muted{opacity:1;color:#ff5a5a;background:rgba(255,90,90,0.15)}
.btn-deck-active{background:var(--lime)!important;color:var(--ink)!important;font-weight:800!important;border-color:var(--lime)!important}
.badge-deck-opt{cursor:pointer;transition:transform .15s}
.badge-deck-opt:hover{transform:scale(1.04)}'''

assert OLD_CSS_WS in html, "OLD_CSS_WS not found!"
html = html.replace(OLD_CSS_WS, NEW_CSS_WS, 1)
print("✅ Patched CSS Grid with Portrait Workspace & Multi-Track styles.")

# ─────────────────────────────────────────────────────────────────────────────
# 2. HTML MARKUP: Move resizer & tl inside .ws and add buttons
# ─────────────────────────────────────────────────────────────────────────────

# In Header: Add "📱 Portrait Workspace" toggle button
OLD_HDR_TOGGLES = '<div class="hdr-toggles"><button id="btn-toggle-lib" class="hdr-btn" title="Toggle project panel">Project ◨</button><button id="btn-toggle-props" class="hdr-btn" title="Toggle inspector panel">◧ Inspector</button></div>'
NEW_HDR_TOGGLES = '<div class="hdr-toggles"><button id="btn-toggle-lib" class="hdr-btn" title="Toggle project panel">Project ◨</button><button id="btn-toggle-props" class="hdr-btn" title="Toggle inspector panel">◧ Inspector</button><button id="btn-toggle-portrait" class="hdr-btn" title="Toggle Expanded Right-Side Portrait Workspace (Shift+P)">📱 Portrait Workspace</button></div>'

assert OLD_HDR_TOGGLES in html, "OLD_HDR_TOGGLES not found!"
html = html.replace(OLD_HDR_TOGGLES, NEW_HDR_TOGGLES, 1)
print("✅ Added Portrait Workspace button to Header.")

# In Stage Header: Add view button
OLD_STAGE_ZOOM = '<button id="btnfocus" title="Toggle full preview focus (collapse panels & timeline)">⛶ Focus</button>'
NEW_STAGE_ZOOM = '<button id="btn-stage-portrait" class="hdr-btn" title="Toggle full-height right-side display panel (Shift+P)" style="margin-right:4px">📱 Portrait Deck</button><button id="btnfocus" title="Toggle full preview focus (collapse panels & timeline)">⛶ Focus</button>'

assert OLD_STAGE_ZOOM in html, "OLD_STAGE_ZOOM not found!"
html = html.replace(OLD_STAGE_ZOOM, NEW_STAGE_ZOOM, 1)
print("✅ Added Portrait Deck button to Stage Header.")

# In Left Sidebar: Add layer/track creation buttons
OLD_SIDE_MEDIA = '<label>Add music or audio<input type="file" id="faudio" accept="audio/*" multiple></label></section>'
NEW_SIDE_MEDIA = '''<label>Add music or audio<input type="file" id="faudio" accept="audio/*" multiple></label>
<div class="row2" style="margin-top:2px">
  <button id="btn-side-add-vlayer" type="button" class="tb-btn-sel" style="padding:6px 8px;font-size:11px" title="Add another visual layer for images, photos, videos or stickers">➕ Visual Layer</button>
  <button id="btn-side-add-atrack" type="button" class="tb-btn-sel" style="padding:6px 8px;font-size:11px" title="Add another audio track for BGM, Foley, or sound effects">➕ Audio Track</button>
</div>
</section>'''

assert OLD_SIDE_MEDIA in html, "OLD_SIDE_MEDIA not found!"
html = html.replace(OLD_SIDE_MEDIA, NEW_SIDE_MEDIA, 1)
print("✅ Added Layer/Track creation buttons to Left Sidebar.")

# In Timeline Toolbar: Add track creation buttons
OLD_TB_BUTTONS = '<button class="tb-btn-sel" id="btn-sel-all" title="Select all clips (Cmd+A / Ctrl+A)">Select All</button>'
NEW_TB_BUTTONS = '<button class="tb-btn-sel" id="btn-sel-all" title="Select all clips (Cmd+A / Ctrl+A)">Select All</button><button class="tb-btn-sel" id="btn-add-vtrack" title="Add a new Visual Layer for stacking images/graphics">➕ Visual Layer</button><button class="tb-btn-sel" id="btn-add-atrack" title="Add a new Audio Track for music or sound effects">➕ Audio Track</button>'

assert OLD_TB_BUTTONS in html, "OLD_TB_BUTTONS not found!"
html = html.replace(OLD_TB_BUTTONS, NEW_TB_BUTTONS, 1)
print("✅ Added Layer/Track creation buttons to Timeline Toolbar.")

# Move resizer and timeline inside .ws container so CSS Grid can dock .stage across all rows!
OLD_WS_CLOSE = '''</main>
<aside class="props" id="props"></aside>
</div>
<div class="resizer-h" id="tlresizer" title="Drag to resize timeline • Double-click to toggle compact/expand"></div>
<section class="tl"><div class="tb">'''

NEW_WS_CLOSE = '''</main>
<aside class="props" id="props"></aside>
<div class="resizer-h" id="tlresizer" title="Drag to resize timeline • Double-click to toggle compact/expand"></div>
<section class="tl"><div class="tb">'''

# Also find where </section> closes .tl before <script src="nvidia_assets.js"> and put </div> there
OLD_TL_CLOSE = '''<div id="tls"><div id="tlin"></div></div></section>
<script src="nvidia_assets.js"></script>'''

NEW_TL_CLOSE = '''<div id="tls"><div id="tlin"></div></div></section>
</div>
<script src="nvidia_assets.js"></script>'''

assert OLD_WS_CLOSE in html, "OLD_WS_CLOSE not found!"
assert OLD_TL_CLOSE in html, "OLD_TL_CLOSE not found!"
html = html.replace(OLD_WS_CLOSE, NEW_WS_CLOSE, 1)
html = html.replace(OLD_TL_CLOSE, NEW_TL_CLOSE, 1)
print("✅ Enclosed .resizer-h and .tl inside .ws for multi-mode CSS Grid docking.")

# ─────────────────────────────────────────────────────────────────────────────
# 3. JAVASCRIPT: Dynamic Track Architecture, Compositing, and Audio Mixing
# ─────────────────────────────────────────────────────────────────────────────

# Replace static TRK definition with dynamic track system
OLD_TRK_DEF = "var TRK=['Layer 3 (top)','Layer 2','Layer 1 (base)','Audio'],LH=64,GUT=96,RUL=26,PROPS=[['x','Position X','%',1,1],['y','Position Y','%',1,1],['s','Scale','%',100,1],['r','Rotation','°',1,1],['o','Opacity','%',100,1]];"

NEW_TRK_DEF = '''// ── Dynamic Multi-Track System (Multiple Visual Layers + Multiple Audio Tracks) ──
var DEFAULT_TRACKS = [
  { id: 0,  name: 'Layer 4 (Overlay / Top)',     kind: 'visual', mute: false },
  { id: 11, name: 'Layer 3 (Graphic / PIP)',     kind: 'visual', mute: false },
  { id: 1,  name: 'Layer 2 (Captions / Text)',   kind: 'visual', mute: false },
  { id: 10, name: 'Layer 2 (Media / Image 2)',   kind: 'visual', mute: false },
  { id: 2,  name: 'Layer 1 (Base Video / Image)',kind: 'visual', mute: false },
  { id: 3,  name: 'Audio 1 (Voiceover)',         kind: 'audio',  vol: 1, mute: false },
  { id: 20, name: 'Audio 2 (Music / BGM)',       kind: 'audio',  vol: 1, mute: false },
  { id: 21, name: 'Audio 3 (Sound FX / SFX)',    kind: 'audio',  vol: 1, mute: false },
  { id: 22, name: 'Audio 4 (Ambience / Extra)',  kind: 'audio',  vol: 1, mute: false }
];

function getTracks(){
  if(!PRJ.tracks || !PRJ.tracks.length){
    PRJ.tracks = JSON.parse(JSON.stringify(DEFAULT_TRACKS));
  }
  return PRJ.tracks;
}
function getTrackById(id){
  return getTracks().find(function(t){ return t.id === id; });
}
function getTrackIndex(id){
  return getTracks().findIndex(function(t){ return t.id === id; });
}
function getVisualTracks(){
  return getTracks().filter(function(t){ return t.kind === 'visual'; });
}
function getAudioTracks(){
  return getTracks().filter(function(t){ return t.kind === 'audio'; });
}
function addVisualTrack(name){
  var maxId = PRJ.tracks.reduce(function(m, t){ return Math.max(m, t.id); }, 0);
  var nextId = maxId + 1;
  var vCount = getVisualTracks().length + 1;
  var newTrk = { id: nextId, name: name || ('Layer ' + vCount + ' (Overlay)'), kind: 'visual', mute: false };
  PRJ.tracks.unshift(newTrk);
  layout(); DIRTY = true;
  say('Added ' + newTrk.name + ' to timeline.');
  return newTrk;
}
function addAudioTrack(name){
  var maxId = PRJ.tracks.reduce(function(m, t){ return Math.max(m, t.id); }, 0);
  var nextId = maxId + 1;
  var aCount = getAudioTracks().length + 1;
  var newTrk = { id: nextId, name: name || ('Audio ' + aCount + ' (Music/SFX)'), kind: 'audio', vol: 1, mute: false };
  PRJ.tracks.push(newTrk);
  layout(); DIRTY = true;
  say('Added ' + newTrk.name + ' to timeline.');
  return newTrk;
}
function findAvailableTrack(kind, startT, dur, preferredId){
  var trks = kind === 'audio' ? getAudioTracks() : getVisualTracks();
  if(!trks.length) return 0;
  if(preferredId !== undefined){
    var pref = trks.find(function(t){ return t.id === preferredId; });
    if(pref){
      var blocked = PRJ.clips.some(function(c){
        return c.track === pref.id && c.start < startT + dur - 0.001 && c.start + c.dur > startT + 0.001;
      });
      if(!blocked) return pref.id;
    }
  }
  for(var i=0; i<trks.length; i++){
    var trk = trks[i];
    var isBusy = PRJ.clips.some(function(c){
      return c.track === trk.id && c.start < startT + dur - 0.001 && c.start + c.dur > startT + 0.001;
    });
    if(!isBusy) return trk.id;
  }
  return preferredId !== undefined ? preferredId : trks[0].id;
}

// Transparent proxy for legacy TRK[i] and TRK.length lookups
var TRK = new Proxy([], {
  get: function(target, prop){
    if(prop === 'length') return getTracks().length;
    var idx = parseInt(prop);
    if(isFinite(idx)){
      var t = getTrackById(idx) || getTracks()[idx];
      return t ? t.name : ('Track ' + idx);
    }
    return target[prop];
  }
});

var LH=64,GUT=128,RUL=26,PROPS=[['x','Position X','%',1,1],['y','Position Y','%',1,1],['s','Scale','%',100,1],['r','Rotation','°',1,1],['o','Opacity','%',100,1]];'''

assert OLD_TRK_DEF in html, "OLD_TRK_DEF not found!"
html = html.replace(OLD_TRK_DEF, NEW_TRK_DEF, 1)
print("✅ Replaced static TRK array with dynamic multi-track engine.")

# Replace compose() visual drawing loop with multi-layer rendering (bottom base layer to top overlay)
OLD_COMPOSE = 'try{for(var tr=2;tr>=0;tr--)PRJ.clips.forEach(function(c){if(c.track===tr&&t>=c.start-1e-6&&t<c.start+c.dur)drawClip(c2,c,t,w,h)})}finally{x=sx;W=sw;H=sh;u=su;P=sP}}'
NEW_COMPOSE = '''try{
  // Draw visual tracks from bottom (base layer) to top (overlays/captions/PIP)
  var vTracks = getVisualTracks().slice().reverse();
  vTracks.forEach(function(trk){
    if(trk.mute || trk.hide) return;
    PRJ.clips.forEach(function(c){
      if(c.track === trk.id && t >= c.start - 1e-6 && t < c.start + c.dur){
        drawClip(c2, c, t, w, h);
      }
    });
  });
}finally{x=sx;W=sw;H=sh;u=su;P=sP}}'''

assert OLD_COMPOSE in html, "OLD_COMPOSE not found!"
html = html.replace(OLD_COMPOSE, NEW_COMPOSE, 1)
print("✅ Patched compose() to draw all visual layers with proper z-stacking.")

# Replace startAudio() with multi-track mixing and mute support
OLD_START_AUDIO = 'function startAudio(t){stopAudio();if(!PRJ.clips.some(function(c){return c.buf}))return;var ac=actx();if(ac.resume)ac.resume();var now=ac.currentTime+.05;PRJ.clips.forEach(function(c){if(!c.buf||c.mute||c.start+c.dur<=t)return;var off=t-c.start,when=now+Math.max(0,-off),inp=c.trim+Math.max(0,off),len=c.dur-Math.max(0,off),n=ac.createBufferSource(),g=ac.createGain();n.buffer=c.buf;g.gain.value=c.vol;if(c.fadeIn>0){g.gain.setValueAtTime(0,when);g.gain.linearRampToValueAtTime(c.vol,when+c.fadeIn)}if(c.fadeOut>0){var e=now+(c.start+c.dur-t);g.gain.setValueAtTime(c.vol,Math.max(when,e-c.fadeOut));g.gain.linearRampToValueAtTime(0,e)}n.connect(g);g.connect(ac.destination);n.start(when,inp,Math.max(.01,len));srcs.push(n)})}'
NEW_START_AUDIO = '''function startAudio(t){
  stopAudio();
  if(!PRJ.clips.some(function(c){return c.buf})) return;
  var ac=actx();
  if(ac.resume) ac.resume();
  var now=ac.currentTime+.05;
  PRJ.clips.forEach(function(c){
    if(!c.buf || c.mute || c.start + c.dur <= t) return;
    var trk = getTrackById(c.track);
    if(trk && trk.mute) return; // Track is muted
    var trkVol = (trk && isFinite(trk.vol)) ? trk.vol : 1.0;
    var finalVol = Math.max(0, (c.vol != null ? c.vol : 1.0) * trkVol);

    var off = t - c.start, when = now + Math.max(0, -off), inp = c.trim + Math.max(0, off), len = c.dur - Math.max(0, off);
    var n = ac.createBufferSource(), g = ac.createGain();
    n.buffer = c.buf;
    g.gain.value = finalVol;
    if(c.fadeIn > 0){
      g.gain.setValueAtTime(0, when);
      g.gain.linearRampToValueAtTime(finalVol, when + c.fadeIn);
    }
    if(c.fadeOut > 0){
      var e = now + (c.start + c.dur - t);
      g.gain.setValueAtTime(finalVol, Math.max(when, e - c.fadeOut));
      g.gain.linearRampToValueAtTime(0, e);
    }
    n.connect(g);
    g.connect(ac.destination);
    n.start(when, inp, Math.max(.01, len));
    srcs.push(n);
  });
}'''

assert OLD_START_AUDIO in html, "OLD_START_AUDIO not found!"
html = html.replace(OLD_START_AUDIO, NEW_START_AUDIO, 1)
print("✅ Patched startAudio() with multi-track independent volume & mute.")

# Replace mixdown() to respect track mute and mix all audio tracks
OLD_MIXDOWN = '''async function mixdown(D){
  var sr=48000,oc=new OfflineAudioContext(2,Math.ceil(D*sr),sr),any=false;
  PRJ.clips.forEach(function(c){
    if(!c.buf||c.mute)return;
    any=true;
    var n=oc.createBufferSource(),g=oc.createGain();
    n.buffer=c.buf;
    g.gain.value=c.vol;
    if(c.fadeIn>0){g.gain.setValueAtTime(0,c.start);g.gain.linearRampToValueAtTime(c.vol,c.start+c.fadeIn)}
    if(c.fadeOut>0){g.gain.setValueAtTime(c.vol,c.start+c.dur-c.fadeOut);g.gain.linearRampToValueAtTime(0,c.start+c.dur)}
    n.connect(g);g.connect(oc.destination);n.start(c.start,c.trim,c.dur)
  });
  if(!any)return null;
  var rendered = await oc.startRendering();
  return { buffer: rendered, blob: wavOf(rendered) };
}'''

NEW_MIXDOWN = '''async function mixdown(D){
  var sr=48000,oc=new OfflineAudioContext(2,Math.ceil(D*sr),sr),any=false;
  PRJ.clips.forEach(function(c){
    if(!c.buf||c.mute)return;
    var trk = getTrackById(c.track);
    if(trk && trk.mute) return;
    var trkVol = (trk && isFinite(trk.vol)) ? trk.vol : 1.0;
    var finalVol = Math.max(0, (c.vol != null ? c.vol : 1.0) * trkVol);
    any=true;
    var n=oc.createBufferSource(),g=oc.createGain();
    n.buffer=c.buf;
    g.gain.value=finalVol;
    if(c.fadeIn>0){g.gain.setValueAtTime(0,c.start);g.gain.linearRampToValueAtTime(finalVol,c.start+c.fadeIn)}
    if(c.fadeOut>0){g.gain.setValueAtTime(finalVol,c.start+c.dur-c.fadeOut);g.gain.linearRampToValueAtTime(0,c.start+c.dur)}
    n.connect(g);g.connect(oc.destination);n.start(c.start,c.trim,c.dur)
  });
  if(!any)return null;
  var rendered = await oc.startRendering();
  return { buffer: rendered, blob: wavOf(rendered) };
}'''

assert OLD_MIXDOWN in html, "OLD_MIXDOWN not found!"
html = html.replace(OLD_MIXDOWN, NEW_MIXDOWN, 1)
print("✅ Patched mixdown() to mix all audio tracks on export.")

# Replace layout() to render dynamic tracks with mute/solo buttons and audio lane styling
OLD_LAYOUT = '''function layout(){
  var dur=projDur(),pps=PRJ.pps,wd=GUT+(Math.max(dur,10)+8)*pps,h='<div class="rul" id="rul" style="width:'+wd+'px">',step=pps>=100?1:pps>=45?2:5;
  for(var s=0;s*1<=Math.max(dur,10)+8;s+=step)h+='<span class="tk" style="left:'+(GUT+s*pps)+'px">'+s+'s</span>';
  h+='</div>';
  var selSet = new Set(PRJ.sels || []);
  for(var i=0;i<4;i++){
    var trkClips = PRJ.clips.filter(function(c){ return c.track === i; });
    var allSel = trkClips.length > 0 && trkClips.every(function(c){ return selSet.has(c.id); });
    h+='<div class="lane" data-track="'+i+'" style="top:'+(RUL+i*LH)+'px;width:'+wd+'px"><span class="lab'+(allSel?' active-track':'')+'" data-track="'+i+'" title="Click to highlight & select all clips on '+TRK[i]+'">'+TRK[i]+'</span></div>';
  }
  PRJ.clips.forEach(function(c){
    var isSel = selSet.has(c.id) || (c.id === PRJ.sel);
    var kd='';Object.keys(c.kf).forEach(function(p){c.kf[p].forEach(function(k){kd+='<b class="kfd" style="left:'+(k.t*pps)+'px"></b>'})});
    h+='<div class="clip k-'+c.kind+(isSel?' sel':'')+'" data-id="'+c.id+'" style="left:'+(GUT+c.start*pps)+'px;top:'+(RUL+c.track*LH+4)+'px;width:'+Math.max(14,c.dur*pps)+'px"><span class="cn">'+esc(c.name)+'</span>'+(c.peaks?'<canvas data-wf="'+c.id+'"></canvas>':'')+kd+'<i class="hl" data-h="l"></i><i class="hl r" data-h="r"></i></div>';
  });
  h+='<div class="ph" id="ph"></div>';
  $('tlin').style.width=wd+'px';
  $('tlin').style.height=(RUL+4*LH)+'px';
  $('tlin').innerHTML=h;'''

NEW_LAYOUT = '''function layout(){
  var dur=projDur(),pps=PRJ.pps,wd=GUT+(Math.max(dur,10)+8)*pps,h='<div class="rul" id="rul" style="width:'+wd+'px">',step=pps>=100?1:pps>=45?2:5;
  for(var s=0;s*1<=Math.max(dur,10)+8;s+=step)h+='<span class="tk" style="left:'+(GUT+s*pps)+'px">'+s+'s</span>';
  h+='</div>';
  var selSet = new Set(PRJ.sels || []);
  var tracks = getTracks();
  for(var i=0;i<tracks.length;i++){
    var trk = tracks[i];
    var trkClips = PRJ.clips.filter(function(c){ return c.track === trk.id; });
    var allSel = trkClips.length > 0 && trkClips.every(function(c){ return selSet.has(c.id); });
    var isAudio = trk.kind === 'audio';
    h+='<div class="lane'+(isAudio?' lane-audio':'')+'" data-track="'+trk.id+'" style="top:'+(RUL+i*LH)+'px;width:'+wd+'px">'
      +'<div class="lab'+(allSel?' active-track':'')+'" data-track="'+trk.id+'" title="Click to select all clips on '+esc(trk.name)+'">'
      +'<div class="lab-info"><span class="lab-icon">'+(isAudio?'🎵':'🖼️')+'</span><span class="lab-name">'+esc(trk.name)+'</span></div>'
      +'<button class="lane-mute-btn'+(trk.mute?' muted':'')+'" data-mute-track="'+trk.id+'" title="'+(trk.mute?'Unmute track':'Mute track')+'">'+(trk.mute?'🔇':'🔊')+'</button>'
      +'</div></div>';
  }
  PRJ.clips.forEach(function(c){
    var isSel = selSet.has(c.id) || (c.id === PRJ.sel);
    var kd='';Object.keys(c.kf).forEach(function(p){c.kf[p].forEach(function(k){kd+='<b class="kfd" style="left:'+(k.t*pps)+'px"></b>'})});
    var trkIdx = getTrackIndex(c.track);
    if(trkIdx === -1) trkIdx = 0;
    h+='<div class="clip k-'+c.kind+(isSel?' sel':'')+'" data-id="'+c.id+'" style="left:'+(GUT+c.start*pps)+'px;top:'+(RUL+trkIdx*LH+4)+'px;width:'+Math.max(14,c.dur*pps)+'px"><span class="cn">'+esc(c.name)+'</span>'+(c.peaks?'<canvas data-wf="'+c.id+'"></canvas>':'')+kd+'<i class="hl" data-h="l"></i><i class="hl r" data-h="r"></i></div>';
  });
  h+='<div class="ph" id="ph"></div>';
  $('tlin').style.width=wd+'px';
  $('tlin').style.height=(RUL+tracks.length*LH+50)+'px';
  $('tlin').innerHTML=h;'''

assert OLD_LAYOUT in html, "OLD_LAYOUT not found!"
html = html.replace(OLD_LAYOUT, NEW_LAYOUT, 1)
print("✅ Patched layout() with multi-track rendering.")

# Replace pointer dragging track constraint with dynamic track resolver
OLD_DRAG_MOVE = '''    var row=Math.floor((e.clientY-$('tlin').getBoundingClientRect().top-RUL)/LH);
    row=Math.max(0,Math.min(3,row));
    if(isVis(c)?row<3:row===3)c.track=row;'''

NEW_DRAG_MOVE = '''    var tracks = getTracks();
    var row=Math.floor((e.clientY-$('tlin').getBoundingClientRect().top-RUL)/LH);
    row=Math.max(0,Math.min(tracks.length - 1, row));
    var targetTrk = tracks[row];
    if(targetTrk){
      if(isVis(c) ? targetTrk.kind === 'visual' : targetTrk.kind === 'audio'){
        c.track = targetTrk.id;
      }
    }'''

assert OLD_DRAG_MOVE in html, "OLD_DRAG_MOVE not found!"
html = html.replace(OLD_DRAG_MOVE, NEW_DRAG_MOVE, 1)
print("✅ Patched pointermove timeline dragging for all tracks.")

# Replace getDropInfo in timeline drag & drop
OLD_GET_DROP_INFO = '''  function getDropInfo(e){
    var rect = tlin.getBoundingClientRect();
    var relX = e.clientX - rect.left - GUT;
    var rawT = Math.max(0, relX / PRJ.pps);
    var t = Math.max(0, snapT(rawT));

    var relY = e.clientY - rect.top - RUL;
    var row = Math.floor(relY / LH);
    row = Math.max(0, Math.min(3, row));

    return { t: t, row: row, rawT: rawT };
  }'''

NEW_GET_DROP_INFO = '''  function getDropInfo(e){
    var rect = tlin.getBoundingClientRect();
    var relX = e.clientX - rect.left - GUT;
    var rawT = Math.max(0, relX / PRJ.pps);
    var t = Math.max(0, snapT(rawT));

    var relY = e.clientY - rect.top - RUL;
    var tracks = getTracks();
    var row = Math.floor(relY / LH);
    row = Math.max(0, Math.min(tracks.length - 1, row));
    var trk = tracks[row];

    return { t: t, row: row, trackId: trk ? trk.id : 0, trackName: trk ? trk.name : 'Track', rawT: rawT };
  }'''

assert OLD_GET_DROP_INFO in html, "OLD_GET_DROP_INFO not found!"
html = html.replace(OLD_GET_DROP_INFO, NEW_GET_DROP_INFO, 1)

# Also update dropBadge in dragover:
html = html.replace(
    "dropBadge.textContent = TRK[info.row] + ' • ' + info.t.toFixed(2) + 's';",
    "dropBadge.textContent = info.trackName + ' • ' + info.t.toFixed(2) + 's';"
)
# And in drop handler:
html = html.replace(
    "await addFiles(files, false, info.t, info.row);",
    "await addFiles(files, false, info.t, info.trackId);"
)
print("✅ Patched timeline Drag & Drop track resolution.")

# Update addFiles() with multi-track smart placement
OLD_ADD_FILES = '''async function addFiles(list,audioOnly,startT,targetTrack){
  var t = (startT !== undefined) ? Math.max(0, startT) : PH;
  var addedClips = [];
  var total = list.length;
  for(var i=0; i<total; i++){
    var f = list[i];
    try {
      if(f.type.indexOf('image/') === 0){
        say('Loading image ' + f.name + ' (' + (i+1) + '/' + total + ')…');
        var im = await loadImg(f);
        var trk = (targetTrack !== undefined && targetTrack < 3) ? targetTrack : 2;
        var c = addClip({kind:'image', name:f.name, track:trk, start:t, dur:4, el:im, fit:'cover'});
        addedClips.push(c);
        t += 4.0;
      }
      else if(f.type.indexOf('video/') === 0){
        say('Loading video ' + f.name + ' (' + (i+1) + '/' + total + ')…');
        var v = await loadVid(f), b = await decodeAud(f);
        var trk = (targetTrack !== undefined && targetTrack < 3) ? targetTrack : 2;
        var c = addClip({kind:'video', name:f.name, track:trk, start:t, dur:v.duration, srcDur:v.duration, el:v, fit:'cover', buf:b, vol:1, mute:false, fadeIn:0, fadeOut:0});
        addedClips.push(c);
        t += v.duration;
      }
      else if(f.type.indexOf('audio/') === 0){
        say('Decoding audio ' + f.name + ' (' + (i+1) + '/' + total + ')…');
        var ab = await decodeAud(f);
        if(!ab){ say('This browser could not read ' + f.name + '.'); continue; }
        var c = addClip({kind:'audio', name:f.name, track:3, start:t, dur:ab.duration, srcDur:ab.duration, buf:ab, peaks:peaksOf(ab),vol:1, mute:false, fadeIn:0, fadeOut:0});
        addedClips.push(c);
        t += ab.duration;
      }'''

NEW_ADD_FILES = '''async function addFiles(list,audioOnly,startT,targetTrack){
  var t = (startT !== undefined) ? Math.max(0, startT) : PH;
  var addedClips = [];
  var total = list.length;
  for(var i=0; i<total; i++){
    var f = list[i];
    try {
      if(f.type.indexOf('image/') === 0){
        say('Loading image ' + f.name + ' (' + (i+1) + '/' + total + ')…');
        var im = await loadImg(f);
        var dur = 4.0;
        var trk = (targetTrack !== undefined && getTrackById(targetTrack) && getTrackById(targetTrack).kind === 'visual')
                  ? targetTrack
                  : findAvailableTrack('visual', t, dur, 2);
        var c = addClip({kind:'image', name:f.name, track:trk, start:t, dur:dur, el:im, fit:'cover'});
        addedClips.push(c);
        if(targetTrack === undefined) t += dur;
      }
      else if(f.type.indexOf('video/') === 0){
        say('Loading video ' + f.name + ' (' + (i+1) + '/' + total + ')…');
        var v = await loadVid(f), b = await decodeAud(f);
        var dur = v.duration;
        var trk = (targetTrack !== undefined && getTrackById(targetTrack) && getTrackById(targetTrack).kind === 'visual')
                  ? targetTrack
                  : findAvailableTrack('visual', t, dur, 2);
        var c = addClip({kind:'video', name:f.name, track:trk, start:t, dur:dur, srcDur:dur, el:v, fit:'cover', buf:b, vol:1, mute:false, fadeIn:0, fadeOut:0});
        addedClips.push(c);
        if(targetTrack === undefined) t += dur;
      }
      else if(f.type.indexOf('audio/') === 0){
        say('Decoding audio ' + f.name + ' (' + (i+1) + '/' + total + ')…');
        var ab = await decodeAud(f);
        if(!ab){ say('This browser could not read ' + f.name + '.'); continue; }
        var dur = ab.duration;
        var trk = (targetTrack !== undefined && getTrackById(targetTrack) && getTrackById(targetTrack).kind === 'audio')
                  ? targetTrack
                  : findAvailableTrack('audio', t, dur, 3);
        var c = addClip({kind:'audio', name:f.name, track:trk, start:t, dur:dur, srcDur:dur, buf:ab, peaks:peaksOf(ab), vol:1, mute:false, fadeIn:0, fadeOut:0});
        addedClips.push(c);
        if(targetTrack === undefined) t += dur;
      }'''

assert OLD_ADD_FILES in html, "OLD_ADD_FILES not found!"
html = html.replace(OLD_ADD_FILES, NEW_ADD_FILES, 1)
print("✅ Patched addFiles() with multi-track non-overlapping placement.")

# Add Track Selector to single-clip Inspector in renderProps()
OLD_RENDER_CLIP_HEAD = "var h='<section><h2>Clip</h2><label>Name'+inp('name',c.name)+'</label><div class=\"row2\"><label>Start (s)'+inp('start',c.start.toFixed(2),1)+'</label><label>Length (s)'+inp('dur',c.dur.toFixed(2),1)+'</label></div></section>';"

NEW_RENDER_CLIP_HEAD = '''var isAudio = c.kind === 'audio';
var validTracks = isAudio ? getAudioTracks() : getVisualTracks();
var trackOpts = validTracks.map(function(t){ return [t.id, t.name]; });
var h='<section><h2>Clip</h2><label>Name'+inp('name',c.name)+'</label><label>Track / Layer'+sel('track',c.track,trackOpts)+'</label><div class="row2"><label>Start (s)'+inp('start',c.start.toFixed(2),1)+'</label><label>Length (s)'+inp('dur',c.dur.toFixed(2),1)+'</label></div></section>';'''

assert OLD_RENDER_CLIP_HEAD in html, "OLD_RENDER_CLIP_HEAD not found!"
html = html.replace(OLD_RENDER_CLIP_HEAD, NEW_RENDER_CLIP_HEAD, 1)
print("✅ Added Track / Layer selector to Inspector Properties panel.")

# Update setPath / input handling in props for 'track'
OLD_PROPS_INPUT = "if(p==='name'||p==='start'||p==='dur'||p==='trim')layout();DIRTY=true}"
NEW_PROPS_INPUT = "if(p==='track'){var nTrk=parseInt(v);if(isFinite(nTrk)){c.track=nTrk;layout();DIRTY=true;renderProps();return}}if(p==='name'||p==='start'||p==='dur'||p==='trim')layout();DIRTY=true}"

assert OLD_PROPS_INPUT in html, "OLD_PROPS_INPUT not found!"
html = html.replace(OLD_PROPS_INPUT, NEW_PROPS_INPUT, 1)

# In multi-select inspector: update multi-move-track options dynamically
OLD_MULTI_TRACK = """  h+='<section><h2>Batch Actions</h2>'
    +'<label>Move highlighted clips to layer'
    +'<select id="multi-move-track">'
    +'<option value="">Choose target layer…</option>'
    +'<option value="0">Layer 3 (top) — Overlays</option>'
    +'<option value="1">Layer 2 — Text / Captions</option>'
    +'<option value="2">Layer 1 (base) — Media / Cards</option>'
    +'<option value="3">Audio Layer</option>'
    +'</select></label>'"""

NEW_MULTI_TRACK = """  h+='<section><h2>Batch Actions</h2>'
    +'<label>Move highlighted clips to layer'
    +'<select id="multi-move-track">'
    +'<option value="">Choose target layer…</option>'
    +getTracks().map(function(t){ return '<option value="'+t.id+'">'+esc(t.name)+'</option>'; }).join('')
    +'</select></label>'"""

assert OLD_MULTI_TRACK in html, "OLD_MULTI_TRACK not found!"
html = html.replace(OLD_MULTI_TRACK, NEW_MULTI_TRACK, 1)
print("✅ Patched multi-move-track dropdown.")

# ─────────────────────────────────────────────────────────────────────────────
# 4. PORTRAIT WORKSPACE CONTROLLER & INTERACTION WIRES
# ─────────────────────────────────────────────────────────────────────────────

PORTRAIT_AND_TRACK_LOGIC = '''
/* ===== Expanded Portrait Workspace & Multi-Track Controller ===== */
function togglePortraitWorkspace(forcedState){
  var ws = document.querySelector('.ws');
  if(!ws) return;
  var isPortrait = (forcedState !== undefined) ? forcedState : !ws.classList.contains('portrait-workspace');
  ws.classList.toggle('portrait-workspace', isPortrait);

  var btnHdr = $('btn-toggle-portrait');
  if(btnHdr){
    btnHdr.classList.toggle('btn-deck-active', isPortrait);
    btnHdr.textContent = isPortrait ? 'Standard Layout' : '📱 Portrait Workspace';
  }
  var btnStage = $('btn-stage-portrait');
  if(btnStage){
    btnStage.classList.toggle('btn-deck-active', isPortrait);
    btnStage.textContent = isPortrait ? 'Standard View' : '📱 Portrait Deck';
  }

  localStorage.setItem('techunwind_portrait_workspace', isPortrait ? '1' : '0');
  applyCanvasScale();
  layout();
  DIRTY = true;
  say(isPortrait ? 'Switched to Expanded Right-Side Portrait Workspace!' : 'Switched to Standard Layout.');
}

if($('btn-toggle-portrait')) $('btn-toggle-portrait').onclick = function(){ togglePortraitWorkspace(); };
if($('btn-stage-portrait')) $('btn-stage-portrait').onclick = function(){ togglePortraitWorkspace(); };

// Buttons for adding layers & tracks
if($('btn-add-vtrack')) $('btn-add-vtrack').onclick = function(){ addVisualTrack(); };
if($('btn-add-atrack')) $('btn-add-atrack').onclick = function(){ addAudioTrack(); };
if($('btn-side-add-vlayer')) $('btn-side-add-vlayer').onclick = function(){ addVisualTrack(); };
if($('btn-side-add-atrack')) $('btn-side-add-atrack').onclick = function(){ addAudioTrack(); };

// Track mute button listener on timeline lanes
$('tlin').addEventListener('click', function(e){
  var btn = e.target.closest('button[data-mute-track]');
  if(btn){
    e.stopPropagation();
    var trkId = parseInt(btn.dataset.muteTrack);
    var trk = getTrackById(trkId);
    if(trk){
      trk.mute = !trk.mute;
      if(PLAY && trk.kind === 'audio') startAudio(PH);
      layout();
      DIRTY = true;
      say((trk.mute ? 'Muted ' : 'Unmuted ') + trk.name + '.');
    }
    return;
  }
});

// Shortcut: Shift+P toggles Portrait Workspace
document.addEventListener('keydown', function(e){
  var t = e.target;
  if(t && t.matches && t.matches('input,textarea,select')) return;
  if((e.key === 'p' || e.key === 'P') && e.shiftKey){
    e.preventDefault();
    togglePortraitWorkspace();
  }
});

// Auto-switch to portrait workspace when 9:16 portrait canvas size is chosen
if($('psz')){
  $('psz').addEventListener('change', function(e){
    var val = e.target.value;
    if(val === '1080x1920' || val === '1080x1350'){
      var ws = document.querySelector('.ws');
      if(ws && !ws.classList.contains('portrait-workspace')){
        togglePortraitWorkspace(true);
      }
    }
  });
}

// Restore saved portrait preference
if(localStorage.getItem('techunwind_portrait_workspace') === '1'){
  togglePortraitWorkspace(true);
}
'''

# Insert the logic right before requestAnimationFrame(loop)
assert "requestAnimationFrame(loop);" in html, "loop anchor not found!"
html = html.replace("requestAnimationFrame(loop);", PORTRAIT_AND_TRACK_LOGIC + "\nrequestAnimationFrame(loop);", 1)
print("✅ Injected Portrait Workspace and Multi-Track controller logic.")

with open(HTML_FILE, "w", encoding="utf-8") as f:
    f.write(html)

print("🎉 Successfully patched Tech Unwind – Editor (3).html!")

