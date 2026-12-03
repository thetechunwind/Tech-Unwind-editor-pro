#!/usr/bin/env python3
import os, sys
try:
    import whisper
except ImportError:
    venv_py = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'whisper_env', 'bin', 'python3')
    if os.path.exists(venv_py) and sys.executable != venv_py:
        os.execv(venv_py, [venv_py] + sys.argv)
"""
Tech Unwind – Local Whisper & Video Export Server
------------------------------------------------
Provides local HTTP REST endpoints on http://127.0.0.1:8765 for:
  1. GET  /status      -> Health check and available models
  2. POST /transcribe  -> Transcribes audio and returns 1-3 word kinetic captions
  3. POST /mux         -> Merges H.264 video and audio into a single MP4 with AAC
"""

import sys
import os
import json
import io
import cgi
import tempfile
import subprocess
import urllib.parse
from http.server import HTTPServer, BaseHTTPRequestHandler

# Import transcriber routines from whisper_transcribe.py
import whisper_transcribe

PORT = 8765
CACHED_MODELS = {}

def get_ffmpeg_path():
    venv_ffmpeg = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'whisper_env', 'bin', 'ffmpeg')
    if os.path.exists(venv_ffmpeg):
        return venv_ffmpeg
    import shutil
    return shutil.which('ffmpeg') or 'ffmpeg'

class WhisperHandler(BaseHTTPRequestHandler):
    def log_message(self, format, *args):
        sys.stdout.write(f"[Server] {self.address_string()} - {format % args}\n")
        sys.stdout.flush()

    def send_cors_headers(self):
        self.send_header('Access-Control-Allow-Origin', '*')
        self.send_header('Access-Control-Allow-Methods', 'GET, POST, OPTIONS')
        self.send_header('Access-Control-Allow-Headers', 'Content-Type, Authorization, X-Requested-With')

    def do_OPTIONS(self):
        self.send_response(200)
        self.send_cors_headers()
        self.end_headers()

    def do_GET(self):
        parsed = urllib.parse.urlparse(self.path)
        if parsed.path in ('/status', '/health', '/'):
            self.send_response(200)
            self.send_cors_headers()
            self.send_header('Content-Type', 'application/json')
            self.end_headers()
            resp = {
                "status": "ready",
                "service": "Tech Unwind Whisper & Mux Server",
                "default_model": "base.en",
                "available_models": ["tiny.en", "base.en"],
                "has_ffmpeg": os.path.exists(get_ffmpeg_path())
            }
            self.wfile.write(json.dumps(resp).encode('utf-8'))
        else:
            self.send_response(404)
            self.end_headers()

    def do_POST(self):
        parsed = urllib.parse.urlparse(self.path)
        if parsed.path == '/transcribe':
            try:
                qs = urllib.parse.parse_qs(parsed.query)
                model_name = qs.get('model', ['base.en'])[0]
                prompt = qs.get('prompt', ["Nvidia, Jensen Huang, Harvey Jones, CEO, AI, chips, GPU, Denny's"])[0]

                content_len = int(self.headers.get('Content-Length', 0))
                if content_len <= 0:
                    self.send_error_resp("No audio payload received (Content-Length 0).")
                    return

                audio_bytes = self.rfile.read(content_len)
                
                content_type = self.headers.get('Content-Type', '')
                if 'multipart/form-data' in content_type and b'\r\n\r\n' in audio_bytes:
                    head, body = audio_bytes.split(b'\r\n\r\n', 1)
                    boundary = content_type.split('boundary=')[-1].encode()
                    if boundary in body:
                        body = body.split(b'--' + boundary)[0].rstrip(b'\r\n')
                    audio_bytes = body

                audio_buffer = io.BytesIO(audio_bytes)
                audio_data = whisper_transcribe.load_audio_mono_16k(audio_buffer)
                
                import whisper
                if model_name not in CACHED_MODELS:
                    self.log_message(f"Loading Whisper model '{model_name}'...")
                    CACHED_MODELS[model_name] = whisper.load_model(model_name)
                model = CACHED_MODELS[model_name]

                total_audio_sec = len(audio_data) / 16000.0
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
                chunks = whisper_transcribe.chunk_words(all_words)
                script_text = "\n".join(c['text'] for c in chunks)

                resp_data = {
                    "status": "ok",
                    "full_text": result.get('text', '').strip(),
                    "chunks": chunks,
                    "script": script_text,
                    "word_count": len(all_words),
                    "chunk_count": len(chunks),
                    "duration": round(len(audio_data) / 16000, 2)
                }

                self.send_response(200)
                self.send_cors_headers()
                self.send_header('Content-Type', 'application/json')
                self.end_headers()
                self.wfile.write(json.dumps(resp_data).encode('utf-8'))
                self.log_message(f"Transcribed successfully: {len(chunks)} kinetic chunks generated.")

            except Exception as e:
                import traceback
                traceback.print_exc()
                self.send_error_resp(f"Transcription error: {str(e)}")

        elif parsed.path == '/mux':
            try:
                content_type = self.headers.get('Content-Type', '')
                content_len = int(self.headers.get('Content-Length', 0))
                if content_len <= 0:
                    self.send_error_resp("No payload received.")
                    return

                ctype, pdict = cgi.parse_header(content_type)
                if ctype != 'multipart/form-data':
                    self.send_error_resp("Expected multipart/form-data with video and audio.")
                    return

                pdict['boundary'] = bytes(pdict['boundary'], 'utf-8')
                fields = cgi.parse_multipart(self.rfile, pdict)

                video_list = fields.get('video')
                audio_list = fields.get('audio')
                if not video_list or not audio_list:
                    self.send_error_resp("Missing 'video' or 'audio' part in multipart upload.")
                    return

                video_bytes = video_list[0]
                audio_bytes = audio_list[0]
                self.log_message(f"Muxing video ({len(video_bytes):,} bytes) + audio ({len(audio_bytes):,} bytes)...")

                ffmpeg_bin = get_ffmpeg_path()
                with tempfile.TemporaryDirectory() as td:
                    vid_file = os.path.join(td, 'input_video.mp4')
                    aud_file = os.path.join(td, 'input_audio.wav')
                    out_file = os.path.join(td, 'output_muxed.mp4')

                    with open(vid_file, 'wb') as f: f.write(video_bytes)
                    with open(aud_file, 'wb') as f: f.write(audio_bytes)

                    cmd = [
                        ffmpeg_bin, '-y',
                        '-i', vid_file,
                        '-i', aud_file,
                        '-c:v', 'copy',
                        '-c:a', 'aac',
                        '-b:a', '192k',
                        '-movflags', '+faststart',
                        '-shortest',
                        out_file
                    ]
                    p = subprocess.run(cmd, capture_output=True, text=True)
                    if p.returncode != 0:
                        raise RuntimeError(f"FFmpeg failed: {p.stderr}")

                    with open(out_file, 'rb') as f:
                        muxed_bytes = f.read()

                self.send_response(200)
                self.send_cors_headers()
                self.send_header('Content-Type', 'video/mp4')
                self.send_header('Content-Length', str(len(muxed_bytes)))
                self.send_header('Content-Disposition', 'attachment; filename="tech-unwind-video.mp4"')
                self.end_headers()
                self.wfile.write(muxed_bytes)
                self.log_message(f"Muxed successfully! Output size: {len(muxed_bytes):,} bytes.")

            except Exception as e:
                import traceback
                traceback.print_exc()
                self.send_error_resp(f"Muxing error: {str(e)}")
        else:
            self.send_response(404)
            self.end_headers()

    def send_error_resp(self, msg):
        self.send_response(500)
        self.send_cors_headers()
        self.send_header('Content-Type', 'application/json')
        self.end_headers()
        self.wfile.write(json.dumps({"status": "error", "message": msg}).encode('utf-8'))

def run_server():
    server_address = ('127.0.0.1', PORT)
    httpd = HTTPServer(server_address, WhisperHandler)
    print(f"🚀 Tech Unwind Server listening on http://127.0.0.1:{PORT}")
    print(f"👉 Transcribe: http://127.0.0.1:{PORT}/transcribe")
    print(f"👉 Mux Video+Audio: http://127.0.0.1:{PORT}/mux")
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        print("\nStopping server...")
        httpd.server_close()

if __name__ == "__main__":
    run_server()
