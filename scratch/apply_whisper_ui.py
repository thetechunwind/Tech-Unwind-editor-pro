#!/usr/bin/env python3
import sys

html_path = "Tech Unwind – Editor (3).html"
with open(html_path, "r", encoding="utf-8") as f:
    content = f.read()

# 1. Add Whisper section in HTML right after <label>Add music or audio...</label></section>
whisper_html = '''<label>Add music or audio<input type="file" id="faudio" accept="audio/*" multiple></label></section>
<section id="sec-whisper" style="background:rgba(200,242,58,0.06);border:1px solid rgba(200,242,58,0.25);border-radius:10px;padding:12px;margin:8px 0">
  <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:6px">
    <h2 style="margin:0;font-size:13px;color:var(--lime);display:flex;align-items:center;gap:6px">
      <span>🎙️</span> Whisper Auto-Captions
    </h2>
    <span id="whisper-status-pill" class="badge" style="font-size:10px;padding:2px 8px">Checking…</span>
  </div>
  <p class="hint" style="margin:4px 0 8px 0;font-size:11px">
    Automatically transcribe any voiceover audio and generate synchronized 1–3 word kinetic captions on Track 1.
  </p>

  <label style="font-size:11px;font-weight:600">Voiceover audio file
    <input type="file" id="whisper-audio-file" accept="audio/*,video/*" style="padding:4px">
  </label>
  
  <div style="display:flex;gap:6px;margin:6px 0 10px 0">
    <button id="btn-whisper-use-timeline" type="button" class="tb-btn-sel" style="flex:1;font-size:11px;padding:4px" title="Use audio currently placed on Track 3">
      🎵 Use Track 3 Audio
    </button>
    <button id="btn-whisper-import-json" type="button" class="tb-btn-sel" style="flex:1;font-size:11px;padding:4px" title="Import generated captions JSON">
      📂 Import JSON / TXT
    </button>
    <input type="file" id="whisper-json-file" accept=".json,.txt" style="display:none">
  </div>

  <div class="row2" style="margin-bottom:6px">
    <label style="font-size:11px">Whisper Engine
      <select id="whisper-engine">
        <option value="local" selected>Local Whisper (Server :8765)</option>
        <option value="api">OpenAI API (Cloud whisper-1)</option>
      </select>
    </label>
    <label style="font-size:11px">Model
      <select id="whisper-model">
        <option value="base.en" selected>base.en (Accurate)</option>
        <option value="tiny.en">tiny.en (Fast)</option>
      </select>
    </label>
  </div>

  <div id="whisper-api-wrap" style="display:none;margin-bottom:8px">
    <label style="font-size:11px">OpenAI API Key
      <input type="password" id="whisper-api-key" placeholder="sk-..." style="padding:4px 8px;font-size:11px">
      <small style="color:var(--ash);font-size:10px">Saved in browser localStorage. Used only for whisper-1.</small>
    </label>
  </div>

  <label style="font-size:11px">Context / Glossary Prompt
    <input type="text" id="whisper-prompt" value="Nvidia, Jensen Huang, Harvey Jones, CEO, AI, chips, GPU, Denny\'s" style="padding:4px 8px;font-size:11px">
  </label>

  <div style="display:flex;flex-direction:column;gap:6px;margin-top:10px">
    <button id="btn-whisper-transcribe" type="button" class="go" style="width:100%;font-size:12px;padding:7px;display:flex;align-items:center;justify-content:center;gap:6px">
      <span>⚡</span> Transcribe & Build Captions on Track 1
    </button>
    <button id="btn-whisper-script-only" type="button" style="width:100%;font-size:11px;padding:5px;background:rgba(255,255,255,0.06);border:1px solid rgba(255,255,255,0.18);border-radius:99px;color:var(--paper)">
      📝 Send Transcribed Script to Story Builder
    </button>
  </div>

  <div id="whisper-progress" style="display:none;margin-top:8px;font-size:11px;color:var(--lime);background:rgba(0,0,0,0.3);padding:6px 10px;border-radius:6px;text-align:center">
    <span id="whisper-progress-text">Transcribing audio…</span>
  </div>
</section>'''

target_html = '<label>Add music or audio<input type="file" id="faudio" accept="audio/*" multiple></label></section>'
if target_html in content:
    content = content.replace(target_html, whisper_html, 1)
    print("HTML section injected successfully.")
else:
    print("Error: target_html not found!")
    sys.exit(1)

# 2. Add Whisper JavaScript integration before loop
whisper_js = r'''
/* ===== OpenAI Whisper Client & Auto-Captions Engine ===== */
var WHISPER_SERVER_URL = 'http://127.0.0.1:8765';
var whisperCachedFile = null;

function checkWhisperServer(){
  var pill = $('whisper-status-pill');
  if(!pill) return;
  fetch(WHISPER_SERVER_URL + '/status', { method: 'GET' })
    .then(function(res){ return res.json(); })
    .then(function(data){
      if(data && data.status === 'ready'){
        pill.textContent = '🟢 Server Ready (:8765)';
        pill.style.background = 'rgba(200,242,58,0.2)';
        pill.style.borderColor = 'var(--lime)';
        pill.style.color = 'var(--lime)';
      }
    })
    .catch(function(){
      pill.textContent = '⚪ Server Offline';
      pill.style.background = 'rgba(255,255,255,0.06)';
      pill.style.borderColor = 'rgba(255,255,255,0.18)';
      pill.style.color = 'var(--ash)';
    });
}
setInterval(checkWhisperServer, 10000);
setTimeout(checkWhisperServer, 500);

if($('whisper-engine')){
  $('whisper-engine').onchange = function(e){
    var isApi = e.target.value === 'api';
    if($('whisper-api-wrap')) $('whisper-api-wrap').style.display = isApi ? 'block' : 'none';
  };
}

if($('whisper-api-key')){
  var savedKey = localStorage.getItem('tw_whisper_openai_key') || '';
  if(savedKey) $('whisper-api-key').value = savedKey;
  $('whisper-api-key').onchange = function(e){
    localStorage.setItem('tw_whisper_openai_key', e.target.value.trim());
  };
}

if($('whisper-audio-file')){
  $('whisper-audio-file').onchange = function(e){
    if(e.target.files && e.target.files[0]){
      whisperCachedFile = e.target.files[0];
      say('Selected voiceover: ' + whisperCachedFile.name);
    }
  };
}

if($('btn-whisper-use-timeline')){
  $('btn-whisper-use-timeline').onclick = async function(){
    var audClip = PRJ.clips.find(function(c){ return c.kind === 'audio' && c.buf; });
    if(!audClip){
      say('No audio clip currently loaded on Track 3.');
      return;
    }
    say('Exporting audio from Track 3 for Whisper…');
    var blob = wavOf(audClip.buf);
    whisperCachedFile = new File([blob], audClip.name.replace(/\.[^/.]+$/, "") + ".wav", { type: "audio/wav" });
    say('Prepared voiceover audio (' + audClip.buf.duration.toFixed(1) + 's) from Track 3!');
  };
}

if($('btn-whisper-import-json')){
  $('btn-whisper-import-json').onclick = function(){
    if($('whisper-json-file')) $('whisper-json-file').click();
  };
}

if($('whisper-json-file')){
  $('whisper-json-file').onchange = function(e){
    var f = e.target.files && e.target.files[0];
    if(!f) return;
    var reader = new FileReader();
    reader.onload = function(evt){
      try {
        var str = evt.target.result;
        if(f.name.endsWith('.json')){
          var chunks = JSON.parse(str);
          if(Array.isArray(chunks)){
            applyWhisperChunksToProject(chunks, chunks.map(function(c){ return c.text; }).join('\n'));
            say('Imported ' + chunks.length + ' kinetic captions from ' + f.name + '!');
          }
        } else {
          // Plain text lines
          var lines = str.split('\n').map(function(s){ return s.trim(); }).filter(Boolean);
          if($('sbtext')) $('sbtext').value = lines.join('\n');
          say('Imported ' + lines.length + ' lines into Story Builder script!');
        }
      } catch(err){
        say('Could not parse imported file: ' + err.message);
      }
    };
    reader.readAsText(f);
    e.target.value = '';
  };
}

function highlightCaptionText(text){
  if(text.indexOf('*') !== -1) return text;
  var pats = [
    /\b(Nvidia|NVIDIA|Jensen|Huang|Jones|Harvey|CEO|AI|Blackwell|GPU|GPUs|Denny's|San Jose)\b/i,
    /\b(\$?\d+[\d,\.]*(?:\s*(?:billion|trillion|million|percent|%|years))?)\b/i,
    /\b(stepping down|resigned|bombshell|monopoly|investigation|antitrust|chips|stocks|market)\b/i
  ];
  for(var i = 0; i < pats.length; i++){
    if(pats[i].test(text)){
      return text.replace(pats[i], '*$1*');
    }
  }
  return text;
}

function chunkWordsClient(wordsList){
  var chunks = [];
  var cur = [];
  var maxWords = 3;
  var minPause = 0.32;

  for(var i = 0; i < wordsList.length; i++){
    var w = wordsList[i];
    var word = (w.word || '').trim();
    if(!word) continue;
    var start = +w.start || 0;
    var end = +w.end || (start + 0.3);

    var pauseBefore = false;
    if(cur.length > 0){
      var prevEnd = cur[cur.length - 1].end;
      if(start - prevEnd >= minPause) pauseBefore = true;
    }

    if(cur.length > 0 && (cur.length >= maxWords || pauseBefore)){
      var cText = cur.map(function(item){ return item.word; }).join(' ');
      var cStart = cur[0].start;
      var cEnd = cur[cur.length - 1].end;
      var cDur = Math.max(0.4, cEnd - cStart);
      chunks.push({ text: cText, start: +cStart.toFixed(2), dur: +cDur.toFixed(2) });
      cur = [];
    }

    cur.push({ word: word, start: start, end: end });

    if(/[.,?!:;]$/.test(word)){
      var cText = cur.map(function(item){ return item.word; }).join(' ');
      var cStart = cur[0].start;
      var cEnd = cur[cur.length - 1].end;
      var cDur = Math.max(0.4, cEnd - cStart);
      chunks.push({ text: cText, start: +cStart.toFixed(2), dur: +cDur.toFixed(2) });
      cur = [];
    }
  }

  if(cur.length > 0){
    var cText = cur.map(function(item){ return item.word; }).join(' ');
    var cStart = cur[0].start;
    var cEnd = cur[cur.length - 1].end;
    var cDur = Math.max(0.4, cEnd - cStart);
    chunks.push({ text: cText, start: +cStart.toFixed(2), dur: +cDur.toFixed(2) });
  }

  for(var j = 0; j < chunks.length; j++){
    chunks[j].text = highlightCaptionText(chunks[j].text);
    if(j < chunks.length - 1){
      var nextStart = chunks[j + 1].start;
      if(nextStart > chunks[j].start){
        var maxAllowed = nextStart - chunks[j].start;
        chunks[j].dur = +Math.min(maxAllowed, Math.max(chunks[j].dur, maxAllowed * 0.9)).toFixed(2);
      }
    } else {
      chunks[j].dur = +Math.max(chunks[j].dur, 1.2).toFixed(2);
    }
  }
  return chunks;
}

async function runWhisperTranscription(){
  var prog = $('whisper-progress');
  var progTxt = $('whisper-progress-text');
  var btn = $('btn-whisper-transcribe');
  
  // 1. Resolve Audio File
  var file = whisperCachedFile;
  if(!file && $('whisper-audio-file') && $('whisper-audio-file').files[0]){
    file = $('whisper-audio-file').files[0];
  }
  if(!file){
    var audClip = PRJ.clips.find(function(c){ return c.kind === 'audio' && c.buf; });
    if(audClip){
      var blob = wavOf(audClip.buf);
      file = new File([blob], audClip.name.replace(/\.[^/.]+$/, "") + ".wav", { type: "audio/wav" });
    } else {
      // Try loading default audio asset if available
      try {
        var res = await fetch('Audio/Generated Audio November 13, 2026 - 10_22PM.wav');
        if(res.ok){
          var blob2 = await res.blob();
          file = new File([blob2], "Nvidia_Voiceover.wav", { type: "audio/wav" });
        }
      } catch(e){}
    }
  }

  if(!file){
    say('Please select an audio file or click "Use Track 3 Audio".');
    return null;
  }

  var engine = $('whisper-engine') ? $('whisper-engine').value : 'local';
  var model = $('whisper-model') ? $('whisper-model').value : 'base.en';
  var prompt = $('whisper-prompt') ? $('whisper-prompt').value : "Nvidia, Jensen Huang, Harvey Jones, CEO, AI, chips, GPU";

  if(prog){ prog.style.display = 'block'; }
  if(btn){ btn.disabled = true; }

  try {
    if(engine === 'local'){
      if(progTxt) progTxt.textContent = 'Transcribing with local Whisper (' + model + ')…';
      say('Transcribing with local Whisper…');
      
      // If the file is not already a WAV, decode in browser to ensure perfect WAV compatibility
      var audioPayload = file;
      if(file.type.indexOf('wav') === -1 && file.name.slice(-4).toLowerCase() !== '.wav'){
        if(progTxt) progTxt.textContent = 'Decoding audio into PCM WAV format…';
        var ab = await decodeAud(file);
        if(ab) audioPayload = new File([wavOf(ab)], "audio.wav", { type: "audio/wav" });
      }

      var qs = '?model=' + encodeURIComponent(model) + '&prompt=' + encodeURIComponent(prompt);
      var resp = await fetch(WHISPER_SERVER_URL + '/transcribe' + qs, {
        method: 'POST',
        headers: { 'Content-Type': 'audio/wav' },
        body: audioPayload
      });

      if(!resp.ok){
        var errBody = await resp.text();
        throw new Error('Local server error: ' + errBody);
      }

      var resJson = await resp.json();
      if(resJson.status !== 'ok'){
        throw new Error(resJson.message || 'Transcription failed');
      }

      return {
        chunks: resJson.chunks,
        script: resJson.script,
        audioFile: file
      };

    } else {
      // Cloud OpenAI Whisper API
      var apiKey = $('whisper-api-key') ? $('whisper-api-key').value.trim() : '';
      if(!apiKey){
        throw new Error('Please enter your OpenAI API Key.');
      }
      if(progTxt) progTxt.textContent = 'Uploading to OpenAI Whisper API…';
      say('Calling OpenAI Whisper API…');

      var fd = new FormData();
      fd.append('file', file);
      fd.append('model', 'whisper-1');
      fd.append('response_format', 'verbose_json');
      fd.append('timestamp_granularities[]', 'word');
      if(prompt) fd.append('prompt', prompt);

      var respApi = await fetch('https://api.openai.com/v1/audio/transcriptions', {
        method: 'POST',
        headers: { 'Authorization': 'Bearer ' + apiKey },
        body: fd
      });

      if(!respApi.ok){
        var errJson = await respApi.json();
        throw new Error(errJson.error && errJson.error.message || 'OpenAI API error');
      }

      var resApiJson = await respApi.json();
      var rawWords = resApiJson.words || [];
      var clientChunks = chunkWordsClient(rawWords);
      var clientScript = clientChunks.map(function(c){ return c.text; }).join('\n');

      return {
        chunks: clientChunks,
        script: clientScript,
        audioFile: file
      };
    }
  } finally {
    if(prog){ prog.style.display = 'none'; }
    if(btn){ btn.disabled = false; }
  }
}

async function applyWhisperChunksToProject(chunks, scriptText, audioFile){
  if(!chunks || !chunks.length) return;

  // 1. Remove existing clips on Track 1 (Captions)
  PRJ.clips = PRJ.clips.filter(function(c){ return c.track !== 1; });

  // 2. Add Audio on Track 3 if not present and audioFile provided
  var hasAudio = PRJ.clips.some(function(c){ return c.kind === 'audio' && c.buf; });
  if(!hasAudio && audioFile){
    try {
      var ab = await decodeAud(audioFile);
      if(ab){
        addClip({
          kind: 'audio',
          name: audioFile.name || 'Voiceover',
          track: 3,
          start: 0,
          dur: ab.duration,
          srcDur: ab.duration,
          buf: ab,
          peaks: peaksOf(ab),
          vol: 1,
          mute: false,
          fadeIn: 0,
          fadeOut: 0
        });
      }
    } catch(e){ console.warn('Could not decode audio for track 3:', e); }
  }

  // 3. Create kinetic captions on Track 1
  for(var i = 0; i < chunks.length; i++){
    var item = chunks[i];
    var wc = capTok(item.text).length || 1;
    var step = Math.min(0.28, Math.max(0.12, (item.dur - 0.4) / Math.max(1, wc)));
    addClip({
      kind: 'text',
      name: 'Caption ' + (i + 1) + ' (' + wc + 'w)',
      track: 1,
      start: item.start,
      dur: item.dur,
      tf: { y: 8 },
      txt: {
        text: item.text,
        style: 'caption',
        size: 11,
        color: '#F2F5EA',
        hl: '#C8F23A',
        align: 'center',
        inA: 'build',
        outA: 'fade',
        step: step,
        delay: 0.05,
        upper: true
      }
    });
  }

  // 4. Populate Story Builder script
  if($('sbtext') && scriptText){
    $('sbtext').value = scriptText;
  }

  PH = 0;
  layout();
  DIRTY = true;
  seek(0);
  say('Generated ' + chunks.length + ' kinetic captions on Track 1 with Whisper! Press Space to preview.');
}

if($('btn-whisper-transcribe')){
  $('btn-whisper-transcribe').onclick = async function(){
    try {
      var res = await runWhisperTranscription();
      if(res){
        await applyWhisperChunksToProject(res.chunks, res.script, res.audioFile);
      }
    } catch(err){
      say('Whisper error: ' + err.message);
      alert('Whisper Error: ' + err.message);
    }
  };
}

if($('btn-whisper-script-only')){
  $('btn-whisper-script-only').onclick = async function(){
    try {
      var res = await runWhisperTranscription();
      if(res && res.script){
        if($('sbtext')) $('sbtext').value = res.script;
        say('Transcribed ' + res.chunks.length + ' kinetic chunks into Story Builder script!');
      }
    } catch(err){
      say('Whisper error: ' + err.message);
      alert('Whisper Error: ' + err.message);
    }
  };
}
'''

target_js = "requestAnimationFrame(loop);"
if target_js in content:
    content = content.replace(target_js, whisper_js + "\n" + target_js, 1)
    print("JavaScript section injected successfully.")
else:
    print("Error: target_js not found!")
    sys.exit(1)

with open(html_path, "w", encoding="utf-8") as f:
    f.write(content)

print("Updated Tech Unwind – Editor (3).html successfully!")

