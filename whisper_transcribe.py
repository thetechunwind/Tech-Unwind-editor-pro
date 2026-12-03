#!/usr/bin/env python3
import os, sys
try:
    import whisper
except ImportError:
    venv_py = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'whisper_env', 'bin', 'python3')
    if os.path.exists(venv_py) and sys.executable != venv_py:
        os.execv(venv_py, [venv_py] + sys.argv)
"""
Tech Unwind – Whisper Voiceover Transcriber & Kinetic Caption Generator
------------------------------------------------------------------------
Transcribes audio using local OpenAI Whisper (or OpenAI Cloud API),
extracts word-level timestamps, chunks them into 1-to-3 words per clip
according to Tech Unwind brand rules, highlights key terms with *stars*,
and outputs:
  1. Plain script text (1-3 words per line) for Story Builder
  2. Editor-ready JSON clips for Track 1
"""

import sys
import os
import re
import json
import argparse
import numpy as np
import soundfile as sf
import scipy.signal

# High-impact keywords for automatic *accent* highlighting (Tech Unwind lime highlight)
KEYWORD_PATTERNS = [
    r"\b(Nvidia|NVIDIA|Jensen|Huang|Jones|Harvey|CEO|AI|Blackwell|GPU|GPUs|Denny's|San Jose|Silicon Valley)\b",
    r"\b(\$?\d+[\d,\.]*(?:\s*(?:billion|trillion|million|percent|%|years))?)\b",
    r"\b(stepping down|resigned|bombshell|monopoly|investigation|antitrust|chips|stocks|market)\b"
]

def load_audio_mono_16k(audio_path, target_sr=16000):
    """Loads audio from file or bytes and resamples to 16kHz mono float32 without ffmpeg."""
    data, sr = sf.read(audio_path, dtype='float32')
    if data.ndim > 1:
        data = data.mean(axis=1)
    if sr != target_sr:
        # Use polyphase filtering when ratio is simple, otherwise standard resample
        if sr == 24000 and target_sr == 16000:
            data = scipy.signal.resample_poly(data, 2, 3).astype(np.float32)
        elif sr == 48000 and target_sr == 16000:
            data = scipy.signal.resample_poly(data, 1, 3).astype(np.float32)
        elif sr == 44100 and target_sr == 16000:
            num = int(round(len(data) * float(target_sr) / sr))
            data = scipy.signal.resample(data, num).astype(np.float32)
        else:
            num = int(round(len(data) * float(target_sr) / sr))
            data = scipy.signal.resample(data, num).astype(np.float32)
    return data

def highlight_text(text):
    """Adds *stars* around impactful words if not already highlighted."""
    if "*" in text:
        return text
    # Avoid highlighting small stop words
    for pat in KEYWORD_PATTERNS:
        text, n = re.subn(pat, r"*\1*", text, count=1, flags=re.IGNORECASE)
        if n > 0:
            break
    return text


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
        norm = ''.join(ch for ch in w['word'] if ch.isalnum()).lower()
        if len(cleaned_words) >= 2:
            prev1 = ''.join(ch for ch in cleaned_words[-1]['word'] if ch.isalnum()).lower()
            prev2 = ''.join(ch for ch in cleaned_words[-2]['word'] if ch.isalnum()).lower()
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
        norm = ''.join(ch for ch in raw if ch.isalnum()).lower()
        
        # 1. Skip consecutive identical chunks
        if cleaned:
            prev_norm = ''.join(ch for ch in cleaned[-1]['text'] if ch.isalnum()).lower()
            if norm == prev_norm:
                continue
                
        # 2. Skip 2-chunk repeating cycles: [A, B, A] -> next is B
        if len(cleaned) >= 3:
            prev1 = ''.join(ch for ch in cleaned[-1]['text'] if ch.isalnum()).lower()
            prev2 = ''.join(ch for ch in cleaned[-2]['text'] if ch.isalnum()).lower()
            prev3 = ''.join(ch for ch in cleaned[-3]['text'] if ch.isalnum()).lower()
            if norm == prev2 and prev1 == prev3:
                continue

        # 3. Skip 3-chunk repeating cycles: [A, B, C, A, B] -> next is C
        if len(cleaned) >= 5:
            prev1 = ''.join(ch for ch in cleaned[-1]['text'] if ch.isalnum()).lower()
            prev2 = ''.join(ch for ch in cleaned[-2]['text'] if ch.isalnum()).lower()
            prev3 = ''.join(ch for ch in cleaned[-3]['text'] if ch.isalnum()).lower()
            prev4 = ''.join(ch for ch in cleaned[-4]['text'] if ch.isalnum()).lower()
            prev5 = ''.join(ch for ch in cleaned[-5]['text'] if ch.isalnum()).lower()
            if norm == prev3 and prev1 == prev4 and prev2 == prev5:
                continue
                
        cleaned.append(c)
        
    # 4. Strip trailing silence hallucinations (e.g. 'You', 'Thank you', 'Subscribe')
    while cleaned:
        last_norm = ''.join(ch for ch in cleaned[-1]['text'] if ch.isalnum()).lower()
        if last_norm in HALLUCINATION_PHRASES:
            cleaned.pop()
        else:
            break
            
    return cleaned

def chunk_words(words_list, max_words=3, min_pause=0.32):
    """
    Groups words with timestamps into 1-to-3 word kinetic captions.
    words_list: list of dicts with keys 'word', 'start', 'end'
    """
    chunks = []
    current_chunk = []
    
    for i, w in enumerate(words_list):
        word_clean = w.get('word', '').strip()
        if not word_clean:
            continue
            
        start = float(w.get('start', 0.0))
        end = float(w.get('end', start + 0.3))
        
        # Check if there was a pause before this word
        pause_before = False
        if current_chunk:
            prev_end = current_chunk[-1]['end']
            if start - prev_end >= min_pause:
                pause_before = True
                
        # If current chunk has reached max_words, or there's a strong pause, flush it
        if current_chunk and (len(current_chunk) >= max_words or pause_before):
            c_text = " ".join(item['word'].strip() for item in current_chunk)
            c_start = current_chunk[0]['start']
            c_end = current_chunk[-1]['end']
            c_dur = max(0.4, c_end - c_start)
            chunks.append({
                "text": c_text,
                "start": round(c_start, 2),
                "dur": round(c_dur, 2)
            })
            current_chunk = []
            
        current_chunk.append({
            'word': word_clean,
            'start': start,
            'end': end
        })
        
        # If word ends with a period, comma, question mark, or colon, end the chunk immediately
        if word_clean.endswith(('.', '?', '!', ':', ';', ',')):
            c_text = " ".join(item['word'].strip() for item in current_chunk)
            c_start = current_chunk[0]['start']
            c_end = current_chunk[-1]['end']
            c_dur = max(0.4, c_end - c_start)
            chunks.append({
                "text": c_text,
                "start": round(c_start, 2),
                "dur": round(c_dur, 2)
            })
            current_chunk = []

    if current_chunk:
        c_text = " ".join(item['word'].strip() for item in current_chunk)
        c_start = current_chunk[0]['start']
        c_end = current_chunk[-1]['end']
        c_dur = max(0.4, c_end - c_start)
        chunks.append({
            "text": c_text,
            "start": round(c_start, 2),
            "dur": round(c_dur, 2)
        })
        
    # Apply kinetic highlights and ensure non-overlapping durations
    for idx, c in enumerate(chunks):
        c['text'] = highlight_text(c['text'])
        # Extend duration slightly so captions don't flash off abruptly during short pauses
        if idx < len(chunks) - 1:
            next_start = chunks[idx + 1]['start']
            if next_start > c['start']:
                # Extend up to 90% of gap or max +0.2s
                max_allowed = next_start - c['start']
                c['dur'] = round(min(max_allowed, max(c['dur'], max_allowed * 0.9)), 2)
        else:
            c['dur'] = round(max(c['dur'], 1.2), 2)
            
    return deduplicate_chunks(chunks)

def transcribe_local(audio_path, model_name="base.en", prompt="Nvidia, Jensen Huang, Harvey Jones, CEO, AI, chips, GPU"):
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
    }

def transcribe_api(audio_path, api_key=None, prompt="Nvidia, Jensen Huang, Harvey Jones, CEO, AI, chips, GPU"):
    """Transcribes audio using OpenAI's Whisper API with word timestamps."""
    from openai import OpenAI
    client = OpenAI(api_key=api_key or os.environ.get("OPENAI_API_KEY"))
    with open(audio_path, "rb") as f:
        transcript = client.audio.transcriptions.create(
            file=f,
            model="whisper-1",
            response_format="verbose_json",
            timestamp_granularities=["word"],
            prompt=prompt
        )
    
    words_data = getattr(transcript, 'words', []) or []
    all_words = []
    for w in words_data:
        all_words.append({
            'word': getattr(w, 'word', w.get('word') if isinstance(w, dict) else ''),
            'start': getattr(w, 'start', w.get('start', 0) if isinstance(w, dict) else 0),
            'end': getattr(w, 'end', w.get('end', 0) if isinstance(w, dict) else 0)
        })
    chunks = chunk_words(all_words)
    return {
        "full_text": getattr(transcript, 'text', '').strip(),
        "chunks": chunks,
        "raw_words": all_words
    }


def format_srt_time(sec):
    hrs = int(sec // 3600)
    mins = int((sec % 3600) // 60)
    secs = int(sec % 60)
    ms = int(round((sec - int(sec)) * 1000))
    return f"{hrs:02d}:{mins:02d}:{secs:02d},{ms:03d}"

def chunks_to_srt(chunks):
    blocks = []
    for idx, c in enumerate(chunks):
        st = format_srt_time(c['start'])
        en = format_srt_time(c['start'] + c['dur'])
        blocks.append(str(idx + 1) + "\n" + st + " --> " + en + "\n" + str(c['text']))
    return "\n\n".join(blocks)

def main():
    parser = argparse.ArgumentParser(description="Transcribe audio into Tech Unwind 1-3 word kinetic captions using Whisper.")
    parser.add_argument("audio", help="Path to audio file (WAV, MP3, M4A, etc.)")
    parser.add_argument("--model", default="base.en", choices=["tiny.en", "base.en", "small.en", "base", "tiny"], help="Whisper model to use")
    parser.add_argument("--api", action="store_true", help="Use OpenAI Cloud Whisper API instead of local")
    parser.add_argument("--api-key", default=None, help="OpenAI API Key (if using --api)")
    parser.add_argument("--prompt", default="Nvidia, Jensen Huang, Harvey Jones, CEO, AI, chips, GPU, Denny's", help="Whisper prompt to guide proper nouns")
    parser.add_argument("--out-json", default=None, help="Output JSON path for editor clips")
    parser.add_argument("--out-txt", default=None, help="Output TXT path for Story Builder script")
    parser.add_argument("--out-srt", default=None, help="Output SRT subtitle path")
    
    args = parser.parse_args()
    
    if not os.path.exists(args.audio):
        print(f"Error: audio file '{args.audio}' not found.", file=sys.stderr)
        sys.exit(1)
        
    print(f"🎙️ Transcribing '{args.audio}' with Whisper ({args.model if not args.api else 'OpenAI API'})...")
    
    if args.api:
        res = transcribe_api(args.audio, api_key=args.api_key, prompt=args.prompt)
    else:
        res = transcribe_local(args.audio, model_name=args.model, prompt=args.prompt)
        
    chunks = res['chunks']
    full_text = res['full_text']
    
    print("\n✅ Transcription Complete!")
    print(f"Total words: {len(res['raw_words'])} | Kinetic chunks (1-3 words): {len(chunks)}")
    print("\nFull Text:\n" + full_text)
    
    # Text script for Story Builder (1-3 words per line)
    script_lines = [c['text'] for c in chunks]
    script_text = "\n".join(script_lines)
    
    if args.out_srt:
        with open(args.out_srt, "w", encoding="utf-8") as f:
            f.write(chunks_to_srt(chunks))
        print(f"🎬 Saved SRT subtitles to: {args.out_srt}")
        
    if args.out_txt:
        with open(args.out_txt, "w", encoding="utf-8") as f:
            f.write(script_text)
        print(f"📄 Saved Story Builder script to: {args.out_txt}")
        
    if args.out_json:
        with open(args.out_json, "w", encoding="utf-8") as f:
            json.dump(chunks, f, indent=2)
        print(f"💾 Saved editor captions JSON to: {args.out_json}")
        
    # Also print first 10 chunks as preview
    print("\n--- Preview of Generated 1-3 Word Kinetic Captions ---")
    for i, c in enumerate(chunks[:12]):
        print(f"[{c['start']:5.2f}s - {c['start']+c['dur']:5.2f}s] {c['text']}")
    if len(chunks) > 12:
        print(f"... and {len(chunks)-12} more chunks.")

if __name__ == "__main__":
    main()