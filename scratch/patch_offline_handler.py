#!/usr/bin/env python3
"""
Patch Tech Unwind – Editor (3).html to provide clear guidance when Whisper server is offline.
"""
import os, sys

HTML_FILE = os.path.join(os.path.dirname(__file__), '..', 'Tech Unwind \u2013 Editor (3).html')
HTML_FILE = os.path.normpath(HTML_FILE)

with open(HTML_FILE, 'r', encoding='utf-8') as f:
    html = f.read()

OLD_FETCH = '''      var qs = '?model=' + encodeURIComponent(model) + '&prompt=' + encodeURIComponent(prompt);
      var resp = await fetch(WHISPER_SERVER_URL + '/transcribe' + qs, {
        method: 'POST',
        headers: { 'Content-Type': 'audio/wav' },
        body: audioPayload
      });'''

NEW_FETCH = '''      var qs = '?model=' + encodeURIComponent(model) + '&prompt=' + encodeURIComponent(prompt);
      var resp;
      try {
        resp = await fetch(WHISPER_SERVER_URL + '/transcribe' + qs, {
          method: 'POST',
          headers: { 'Content-Type': 'audio/wav' },
          body: audioPayload
        });
      } catch(fetchErr){
        throw new Error('Local Whisper Server is offline on port 8765.\\n\\nTo start it:\\n1. Double-click "Start_Whisper_Server.command" in your project folder, OR\\n2. In Terminal run:\\n   ./start_whisper_server.sh');
      }'''

OLD_PILL = '''    .catch(function(){
      pill.textContent = '⚪ Server Offline';
      pill.style.background = 'rgba(255,255,255,0.06)';
      pill.style.borderColor = 'rgba(255,255,255,0.18)';
      pill.style.color = 'var(--ash)';
    });'''

NEW_PILL = '''    .catch(function(){
      pill.textContent = '⚪ Server Offline';
      pill.style.background = 'rgba(255,255,255,0.06)';
      pill.style.borderColor = 'rgba(255,255,255,0.18)';
      pill.style.color = 'var(--ash)';
      pill.title = 'Click for instructions to start local server';
      pill.style.cursor = 'pointer';
      pill.onclick = function(){
        alert('Local Whisper Server is currently offline on port 8765.\\n\\nTo start it:\\n1. Double-click "Start_Whisper_Server.command" in this project folder, OR\\n2. In Terminal run:\\n   ./start_whisper_server.sh\\n\\nOnce started, this pill will turn green (🟢 Server Ready).');
      };
    });'''

if OLD_FETCH in html:
    html = html.replace(OLD_FETCH, NEW_FETCH, 1)
    print("✅ Patched fetch error handler in editor.")
else:
    print("⚠️ OLD_FETCH not found verbatim.")

if OLD_PILL in html:
    html = html.replace(OLD_PILL, NEW_PILL, 1)
    print("✅ Patched status pill in editor.")
else:
    print("⚠️ OLD_PILL not found verbatim.")

with open(HTML_FILE, 'w', encoding='utf-8') as f:
    f.write(html)

print("Saved editor HTML.")

