#!/usr/bin/env python3
"""
Test script to inspect Tech Unwind – Editor (3).html sections that will be upgraded:
1. Multi-layer visual track system
2. Multi-audio track mixing engine
3. Expanded Portrait Workspace toggle
"""
import os, sys

HTML_FILE = "Tech Unwind – Editor (3).html"

with open(HTML_FILE, "r", encoding="utf-8") as f:
    html = f.read()

print("File size:", len(html))
assert "var TRK=" in html, "TRK definition not found!"
assert "function compose(" in html, "compose not found!"
assert "function startAudio(" in html, "startAudio not found!"
assert "function mixdown(" in html, "mixdown not found!"
assert "function layout(" in html, "layout not found!"
assert "function addFiles(" in html, "addFiles not found!"
assert "function renderProps(" in html, "renderProps not found!"
assert '<div class="ws">' in html, '<div class="ws"> not found!'

print("All key anchors found cleanly.")

