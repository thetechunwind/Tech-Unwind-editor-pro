#!/usr/bin/env python3
"""
Patch Whisper transcription pipeline to prevent hallucination and repetition loops:
1. whisper_transcribe.py:
   - Add extract_clean_words() to discard silence segments (no_speech_prob > 0.6),
     high-compression loops (compression_ratio > 2.4), and out-of-bounds timestamps.
   - Add deduplicate_chunks() to kill repeating 1-word, 2-word, or n-gram loop cycles
     and strip trailing silence hallucinations (e.g. 'You', 'Thank you for watching', 'Subscribe').
   - In transcribe_local(): add condition_on_previous_text=False, temperature=(0.0, 0.2, 0.4, 0.6, 0.8),
     compression_ratio_threshold=2.4, no_speech_threshold=0.6, hallucination_silence_threshold=2.0.

2. whisper_server.py:
   - Use the updated transcribe parameters and extract_clean_words().

3. Tech Unwind – Editor (3).html:
   - In applyWhisperChunksToProject(): push clips directly to PRJ.clips instead of addClip()
     so freeStart() does not push clips into an endless caterpillar (up to 84.9s).
   - In chunkWordsClient(): add client-side de-looping and trailing hallucination stripping.
"""

import os
import re
import sys

BASE_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
os.chdir(BASE_DIR)

print(f"Working in: {BASE_DIR}")

# ─────────────────────────────────────────────────────────────────────────────
# 1. PATCH whisper_transcribe.py
# ─────────────────────────────────────────────────────────────────────────────
with open("whisper_transcribe.py", "r", encoding="utf-8") as f:
    wt_code = f.read()

# Add anti-hallucination helper functions before chunk_words
NEW_HELPERS = '''
HALLUCINATION_PHRASES = {
    'you', 'thank you', 'thank you for watching', 'thanks for watching',
    'please subscribe', 'subscribe', 'subtitles by', 'transcript by',
    'like and subscribe', 'bye', 'see you next time'
}

def extract_clean_words(result, total_audio_sec=None):
    """
    Extracts word timestamps while discarding:
    1. Silence segments (no_speech_prob > 0.6 and avg_logprob < -0.5)
    2. Repetition loop segments (compression_ratio > 2.4)
    3. Low-confidence hallucinations (avg_logprob < -1.2)
    4. Words hallucinated past the end of the audio file
    5. Immediate consecutive word repetitions
    """
    all_words = []
    for seg in result.get('segments', []):
        no_speech = seg.get('no_speech_prob', 0.0)
        comp_ratio = seg.get('compression_ratio', 1.0)
        avg_logprob = seg.get('avg_logprob', 0.0)
        
        # Skip silence segments
        if no_speech > 0.6 and avg_logprob < -0.5:
            continue
        # Skip repetition loop segments (gzip compression ratio threshold)
        if comp_ratio > 2.4:
            continue
        # Skip very low confidence hallucinations
        if avg_logprob < -1.2:
            continue
            
        words = seg.get('words', [])
        for w in words:
            word_str = w.get('word', '').strip()
            if not word_str:
                continue
            start = float(w.get('start', 0.0))
            end = float(w.get('end', start + 0.3))
            
            # Drop words hallucinated past the actual audio length
            if total_audio_sec and start >= (total_audio_sec - 0.05):
                continue
            if total_audio_sec and end > total_audio_sec:
                end = total_audio_sec
                
            all_words.append({
                'word': word_str,
                'start': start,
                'end': end
            })
            
    # Word-level repetition filter: suppress identical words repeated 3+ times
    cleaned_words = []
    for w in all_words:
        norm = re.sub(r'[*.,!?:;\"\'()\\[\\]{}]', '', w['word']).strip().lower()
        if len(cleaned_words) >= 2:
            prev1 = re.sub(r'[*.,!?:;\"\'()\\[\\]{}]', '', cleaned_words[-1]['word']).strip().lower()
            prev2 = re.sub(r'[*.,!?:;\"\'()\\[\\]{}]', '', cleaned_words[-2]['word']).strip().lower()
            if norm == prev1 and norm == prev2:
                continue
        cleaned_words.append(w)
        
    return cleaned_words

def deduplicate_chunks(chunks):
    """
    Suppresses repetition loops where Whisper repeats phrases from the start,
    consecutive identical chunks, and trailing silence hallucinations (e.g. 'You').
    """
    if not chunks:
        return []
        
    cleaned = []
    for i, c in enumerate(chunks):
        raw = c['text'].strip()
        norm = re.sub(r'[*.,!?:;\"\'()]', '', raw).strip().lower()
        
        # 1. Skip consecutive identical chunks
        if cleaned:
            prev_norm = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-1]['text']).strip().lower()
            if norm == prev_norm:
                continue
                
        # 2. Skip 2-chunk repeating cycles: [A, B, A] -> next is B
        if len(cleaned) >= 3:
            prev1 = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-1]['text']).strip().lower()
            prev2 = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-2]['text']).strip().lower()
            prev3 = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-3]['text']).strip().lower()
            if norm == prev2 and prev1 == prev3:
                continue

        # 3. Skip 3-chunk repeating cycles: [A, B, C, A, B] -> next is C
        if len(cleaned) >= 5:
            prev1 = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-1]['text']).strip().lower()
            prev2 = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-2]['text']).strip().lower()
            prev3 = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-3]['text']).strip().lower()
            prev4 = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-4]['text']).strip().lower()
            prev5 = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-5]['text']).strip().lower()
            if norm == prev3 and prev1 == prev4 and prev2 == prev5:
                continue
                
        cleaned.append(c)
        
    # 4. Strip trailing silence hallucinations (e.g. 'You', 'Thank you', 'Subscribe')
    while cleaned:
        last_norm = re.sub(r'[*.,!?:;\"\'()]', '', cleaned[-1]['text']).strip().lower()
        if last_norm in HALLUCINATION_PHRASES:
            cleaned.pop()
        else:
            break
            
    return cleaned
'''

# Insert helpers right before chunk_words if not already present
if "def extract_clean_words" not in wt_code:
    wt_code = wt_code.replace("def chunk_words(", NEW_HELPERS + "\ndef chunk_words(")

# Update chunk_words to return deduplicate_chunks(chunks)
old_return = "    return chunks\n\ndef transcribe_local"
new_return = "    return deduplicate_chunks(chunks)\n\ndef transcribe_local"
if old_return in wt_code:
    wt_code = wt_code.replace(old_return, new_return)
elif "return deduplicate_chunks(chunks)" not in wt_code:
    # Look for last return in chunk_words
    idx_cw = wt_code.find("def chunk_words(")
    idx_tl = wt_code.find("def transcribe_local(")
    cw_slice = wt_code[idx_cw:idx_tl]
    cw_slice_new = re.sub(r'return chunks', 'return deduplicate_chunks(chunks)', cw_slice)
    wt_code = wt_code[:idx_cw] + cw_slice_new + wt_code[idx_tl:]

# Update transcribe_local implementation
OLD_TRANSCRIBE_LOCAL = '''def transcribe_local(audio_path, model_name="base.en", prompt="Nvidia, Jensen Huang, Harvey Jones, CEO, AI, chips, GPU"):
    """Transcribes audio using local openai-whisper with word timestamps."""
    import whisper
    audio_data = load_audio_mono_16k(audio_path)
    model = whisper.load_model(model_name)
    result = model.transcribe(
        audio_data,
        word_timestamps=True,
        fp16=False,
        initial_prompt=prompt,
        temperature=0.0
    )
    
    all_words = []
    for seg in result.get('segments', []):
        for w in seg.get('words', []):
            all_words.append({
                'word': w['word'],
                'start': w['start'],
                'end': w['end']
            })
            
    chunks = chunk_words(all_words)
    return {
        "full_text": result.get('text', '').strip(),
        "chunks": chunks,
        "raw_words": all_words
    }'''

NEW_TRANSCRIBE_LOCAL = '''def transcribe_local(audio_path, model_name="base.en", prompt="Nvidia, Jensen Huang, Harvey Jones, CEO, AI, chips, GPU"):
    """Transcribes audio using local openai-whisper with word timestamps and anti-loop safeguards."""
    import whisper
    audio_data = load_audio_mono_16k(audio_path)
    total_audio_sec = len(audio_data) / 16000.0
    model = whisper.load_model(model_name)
    result = model.transcribe(
        audio_data,
        word_timestamps=True,
        fp16=False,
        initial_prompt=prompt,
        condition_on_previous_text=False,
        temperature=(0.0, 0.2, 0.4, 0.6, 0.8),
        compression_ratio_threshold=2.4,
        no_speech_threshold=0.6,
        logprob_threshold=-1.0,
        hallucination_silence_threshold=2.0
    )
    
    all_words = extract_clean_words(result, total_audio_sec=total_audio_sec)
    chunks = chunk_words(all_words)
    return {
        "full_text": result.get('text', '').strip(),
        "chunks": chunks,
        "raw_words": all_words
    }'''

if OLD_TRANSCRIBE_LOCAL in wt_code:
    wt_code = wt_code.replace(OLD_TRANSCRIBE_LOCAL, NEW_TRANSCRIBE_LOCAL)

with open("whisper_transcribe.py", "w", encoding="utf-8") as f:
    f.write(wt_code)
print("✅ Updated whisper_transcribe.py with anti-loop and anti-hallucination engine.")

# ─────────────────────────────────────────────────────────────────────────────
# 2. PATCH whisper_server.py
# ─────────────────────────────────────────────────────────────────────────────
with open("whisper_server.py", "r", encoding="utf-8") as f:
    ws_code = f.read()

OLD_SERVER_TRANSCRIBE = '''                self.log_message(f"Transcribing audio ({len(audio_data)/16000:.1f}s) with {model_name}...")
                result = model.transcribe(
                    audio_data,
                    word_timestamps=True,
                    fp16=False,
                    initial_prompt=prompt,
                    temperature=0.0
                )

                all_words = []
                for seg in result.get('segments', []):
                    for w in seg.get('words', []):
                        all_words.append({
                            'word': w['word'],
                            'start': w['start'],
                            'end': w['end']
                        })

                chunks = whisper_transcribe.chunk_words(all_words)'''

NEW_SERVER_TRANSCRIBE = '''                total_audio_sec = len(audio_data) / 16000.0
                self.log_message(f"Transcribing audio ({total_audio_sec:.1f}s) with {model_name} (condition_on_previous_text=False)...")
                result = model.transcribe(
                    audio_data,
                    word_timestamps=True,
                    fp16=False,
                    initial_prompt=prompt,
                    condition_on_previous_text=False,
                    temperature=(0.0, 0.2, 0.4, 0.6, 0.8),
                    compression_ratio_threshold=2.4,
                    no_speech_threshold=0.6,
                    logprob_threshold=-1.0,
                    hallucination_silence_threshold=2.0
                )

                all_words = whisper_transcribe.extract_clean_words(result, total_audio_sec=total_audio_sec)
                chunks = whisper_transcribe.chunk_words(all_words)'''

if OLD_SERVER_TRANSCRIBE in ws_code:
    ws_code = ws_code.replace(OLD_SERVER_TRANSCRIBE, NEW_SERVER_TRANSCRIBE)
    with open("whisper_server.py", "w", encoding="utf-8") as f:
        f.write(ws_code)
    print("✅ Updated whisper_server.py with condition_on_previous_text=False & extract_clean_words.")
else:
    print("⚠️ OLD_SERVER_TRANSCRIBE not found verbatim; checking if already patched...")
    if "condition_on_previous_text=False" in ws_code:
        print("whisper_server.py already contains condition_on_previous_text=False.")

# ─────────────────────────────────────────────────────────────────────────────
# 3. PATCH Tech Unwind – Editor (3).html
# ─────────────────────────────────────────────────────────────────────────────
HTML_FILE = "Tech Unwind – Editor (3).html"
with open(HTML_FILE, "r", encoding="utf-8") as f:
    html = f.read()

# Fix applyWhisperChunksToProject() to push clips directly without calling addClip()
OLD_APPLY_LOOP = '''  // 3. Create kinetic captions on Track 1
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
  }'''

NEW_APPLY_LOOP = '''  // 3. Create kinetic captions on Track 1
  // Directly push clips without addClip() to avoid freeStart() cascade pushing captions to 80s+
  var whisperClips = [];
  for(var i = 0; i < chunks.length; i++){
    var item = chunks[i];
    var wc = capTok(item.text).length || 1;
    var step = Math.min(0.28, Math.max(0.12, (item.dur - 0.4) / Math.max(1, wc)));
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
    };
    PRJ.clips.push(c);
    whisperClips.push(c);
  }
  if(whisperClips.length > 0){
    PRJ.sels = whisperClips.map(function(c){ return c.id; });
    PRJ.sel = whisperClips[0].id;
  }'''

if OLD_APPLY_LOOP in html:
    html = html.replace(OLD_APPLY_LOOP, NEW_APPLY_LOOP, 1)
    print("✅ Fixed applyWhisperChunksToProject() in editor to push directly bypassing freeStart().")
else:
    print("⚠️ OLD_APPLY_LOOP not found verbatim in editor HTML.")

# Add de-looping / anti-hallucination to chunkWordsClient in editor
OLD_CHUNK_CLIENT_END = '''  for(var j = 0; j < chunks.length; j++){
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
}'''

NEW_CHUNK_CLIENT_END = '''  for(var j = 0; j < chunks.length; j++){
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

  // Anti-loop & silence hallucination filter
  var HALLUCINATIONS = {
    'you':1, 'thank you':1, 'thank you for watching':1, 'thanks for watching':1,
    'subscribe':1, 'please subscribe':1, 'subtitles by':1, 'bye':1
  };
  var filteredChunks = [];
  for(var k = 0; k < chunks.length; k++){
    var norm = (chunks[k].text || '').replace(/[*.,!?:;\"\'()]/g, '').trim().toLowerCase();
    // 1. Skip consecutive identical chunks
    if(filteredChunks.length > 0){
      var pNorm = (filteredChunks[filteredChunks.length - 1].text || '').replace(/[*.,!?:;\"\'()]/g, '').trim().toLowerCase();
      if(norm === pNorm) continue;
    }
    // 2. Skip 2-chunk loop cycle: [A, B, A] -> next is B
    if(filteredChunks.length >= 3){
      var p1 = (filteredChunks[filteredChunks.length - 1].text || '').replace(/[*.,!?:;\"\'()]/g, '').trim().toLowerCase();
      var p2 = (filteredChunks[filteredChunks.length - 2].text || '').replace(/[*.,!?:;\"\'()]/g, '').trim().toLowerCase();
      var p3 = (filteredChunks[filteredChunks.length - 3].text || '').replace(/[*.,!?:;\"\'()]/g, '').trim().toLowerCase();
      if(norm === p2 && p1 === p3) continue;
    }
    filteredChunks.push(chunks[k]);
  }
  // Strip trailing silence hallucinations
  while(filteredChunks.length > 0){
    var lastNorm = (filteredChunks[filteredChunks.length - 1].text || '').replace(/[*.,!?:;\"\'()]/g, '').trim().toLowerCase();
    if(HALLUCINATIONS[lastNorm]) filteredChunks.pop();
    else break;
  }
  return filteredChunks;
}'''

if OLD_CHUNK_CLIENT_END in html:
    html = html.replace(OLD_CHUNK_CLIENT_END, NEW_CHUNK_CLIENT_END, 1)
    print("✅ Added anti-hallucination and loop breaker to chunkWordsClient() in editor.")
else:
    print("⚠️ OLD_CHUNK_CLIENT_END not found verbatim in editor HTML.")

with open(HTML_FILE, "w", encoding="utf-8") as f:
    f.write(html)
print("✅ Saved Tech Unwind – Editor (3).html.")

