#!/usr/bin/env python3
import sys

html_file = "Tech Unwind – Editor (3).html"
with open(html_file, "r", encoding="utf-8") as f:
    content = f.read()

# 1. Add CSS for drag and drop visual indicators
old_css = ".clip.sel::after{content:'';position:absolute;top:0;left:0;right:0;height:4px;background:var(--lime);pointer-events:none}"

new_css = """.clip.sel::after{content:'';position:absolute;top:0;left:0;right:0;height:4px;background:var(--lime);pointer-events:none}
.cw.drop-active{outline:3px dashed var(--lime)!important;outline-offset:-6px;background:rgba(200,242,58,0.12)!important}
.tl.drop-active{border-color:var(--lime)!important;box-shadow:inset 0 0 16px rgba(200,242,58,0.2)}
#tl-drop-line{position:absolute;top:26px;bottom:0;width:2px;background:var(--lime);z-index:90;pointer-events:none;display:none;box-shadow:0 0 8px var(--lime)}
#tl-drop-track{position:absolute;left:0;right:0;height:64px;background:rgba(200,242,58,0.14);border-top:1.5px solid var(--lime);border-bottom:1.5px solid var(--lime);z-index:1;pointer-events:none;display:none}
#tl-drop-badge{position:absolute;top:30px;background:var(--lime);color:var(--ink);font-size:11px;font-weight:800;padding:3px 8px;border-radius:4px;z-index:91;pointer-events:none;display:none;white-space:nowrap;box-shadow:0 4px 12px rgba(0,0,0,0.5)}"""

if old_css in content:
    content = content.replace(old_css, new_css, 1)
    print("1. Injected drop zone CSS styles.")
else:
    print("Error: old_css not found!")
    sys.exit(1)

# 2. Update addFiles function to accept startT and targetTrack
old_add_files = """async function addFiles(list,audioOnly){for(var i=0;i<list.length;i++){var f=list[i];try{if(f.type.indexOf('image/')===0){var im=await loadImg(f);addClip({kind:'image',name:f.name,track:2,start:PH,dur:4,el:im,fit:'cover'})}
else if(f.type.indexOf('video/')===0){say('Loading '+f.name+'…');var v=await loadVid(f),b=await decodeAud(f);addClip({kind:'video',name:f.name,track:2,start:PH,dur:v.duration,srcDur:v.duration,el:v,fit:'cover',buf:b,vol:1,mute:false,fadeIn:0,fadeOut:0});say('')}
else if(f.type.indexOf('audio/')===0){say('Decoding '+f.name+'…');var ab=await decodeAud(f);if(!ab){say('This browser could not read '+f.name+'.');continue}addClip({kind:'audio',name:f.name,track:3,start:PH,dur:ab.duration,srcDur:ab.duration,buf:ab,peaks:peaksOf(ab),vol:1,mute:false,fadeIn:0,fadeOut:0});say('')}
}catch(e){say('Could not load '+f.name+'.')}}}"""

new_add_files = """async function addFiles(list,audioOnly,startT,targetTrack){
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
      }
    } catch(e){
      console.warn('File load error:', e);
      say('Could not load ' + f.name + ': ' + (e && e.message || e));
    }
  }
  if(addedClips.length > 0){
    PRJ.sels = addedClips.map(function(c){ return c.id; });
    PRJ.sel = addedClips[addedClips.length - 1].id;
    layout();
    renderProps();
    DIRTY = true;
    say('Added ' + addedClips.length + ' clip(s) to timeline!');
  }
  return addedClips;
}"""

if old_add_files in content:
    content = content.replace(old_add_files, new_add_files, 1)
    print("2. Enhanced addFiles to support exact position and track placement.")
else:
    print("Error: old_add_files not found!")
    sys.exit(1)

# 3. Add drag-and-drop event listeners
dnd_code = """
/* ===== Drag and Drop Media into Timeline and Canvas ===== */
(function setupDragAndDrop(){
  // Prevent browser default file open behavior across the whole window
  window.addEventListener('dragover', function(e){ e.preventDefault(); }, false);
  window.addEventListener('dragenter', function(e){ e.preventDefault(); }, false);
  window.addEventListener('drop', function(e){ e.preventDefault(); }, false);

  var tlin = $('tlin');
  var tls = $('tls');
  var tl = document.querySelector('.tl');
  var cw = document.querySelector('.cw');

  if(!tlin) return;

  // Create drop feedback elements inside tlin
  var dropLine = document.createElement('div');
  dropLine.id = 'tl-drop-line';
  tlin.appendChild(dropLine);

  var dropTrack = document.createElement('div');
  dropTrack.id = 'tl-drop-track';
  tlin.appendChild(dropTrack);

  var dropBadge = document.createElement('div');
  dropBadge.id = 'tl-drop-badge';
  tlin.appendChild(dropBadge);

  function hideTlFeedback(){
    if(tl) tl.classList.remove('drop-active');
    dropLine.style.display = 'none';
    dropTrack.style.display = 'none';
    dropBadge.style.display = 'none';
  }

  function getDropInfo(e){
    var rect = tlin.getBoundingClientRect();
    var relX = e.clientX - rect.left - GUT;
    var rawT = Math.max(0, relX / PRJ.pps);
    var t = Math.max(0, snapT(rawT));

    var relY = e.clientY - rect.top - RUL;
    var row = Math.floor(relY / LH);
    row = Math.max(0, Math.min(3, row));

    return { t: t, row: row, rawT: rawT };
  }

  // 1. Timeline Drag Over
  tls.addEventListener('dragover', function(e){
    e.preventDefault();
    if(e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
    if(tl) tl.classList.add('drop-active');

    var info = getDropInfo(e);
    var xPos = GUT + info.t * PRJ.pps;
    var yPos = RUL + info.row * LH;

    dropLine.style.display = 'block';
    dropLine.style.left = xPos + 'px';

    dropTrack.style.display = 'block';
    dropTrack.style.top = yPos + 'px';

    dropBadge.style.display = 'block';
    dropBadge.style.left = Math.max(GUT, xPos + 8) + 'px';
    dropBadge.style.top = (yPos + 8) + 'px';
    dropBadge.textContent = TRK[info.row] + ' • ' + info.t.toFixed(2) + 's';
  });

  tls.addEventListener('dragleave', function(e){
    if(!e.relatedTarget || !tls.contains(e.relatedTarget)){
      hideTlFeedback();
    }
  });

  // 2. Timeline Drop
  tls.addEventListener('drop', async function(e){
    e.preventDefault();
    var info = getDropInfo(e);
    hideTlFeedback();

    if(e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0){
      var files = Array.prototype.slice.call(e.dataTransfer.files);
      say('Adding ' + files.length + ' dropped file(s) at ' + info.t.toFixed(2) + 's…');
      await addFiles(files, false, info.t, info.row);
      seek(info.t);
    }
  });

  // 3. Canvas Preview Stage Drag and Drop
  if(cw){
    cw.addEventListener('dragover', function(e){
      e.preventDefault();
      if(e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
      cw.classList.add('drop-active');
    });

    cw.addEventListener('dragleave', function(e){
      if(!e.relatedTarget || !cw.contains(e.relatedTarget)){
        cw.classList.remove('drop-active');
      }
    });

    cw.addEventListener('drop', async function(e){
      e.preventDefault();
      cw.classList.remove('drop-active');

      if(e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0){
        var files = Array.prototype.slice.call(e.dataTransfer.files);
        say('Adding ' + files.length + ' file(s) to timeline at playhead (' + PH.toFixed(2) + 's)…');
        await addFiles(files, false, PH, 2);
      }
    });
  }
})();
"""

target_insertion = "sizeCanvas();layout();renderProps();"
if target_insertion in content:
    content = content.replace(target_insertion, dnd_code + "\n" + target_insertion, 1)
    print("3. Injected Drag and Drop engine listeners.")
else:
    print("Error: target_insertion not found!")
    sys.exit(1)

with open(html_file, "w", encoding="utf-8") as f:
    f.write(content)

print("Updated Tech Unwind – Editor (3).html with Drag & Drop successfully!")

