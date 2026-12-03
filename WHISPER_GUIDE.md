# 🎙️ OpenAI Whisper Auto-Captions & SRT Support for Tech Unwind

This project includes a complete OpenAI Whisper transcription and kinetic captioning engine integrated directly into **Tech Unwind – Editor**. Whenever you bring in a voiceover, Whisper will automatically generate synchronized **1–3 words kinetic captions** formatted according to the Tech Unwind design system.

---

## ⚡ Method 1: In the Web Editor (One-Click)

1. Open [Tech Unwind – Editor (3).html](file:///Users/victorajakaye/Desktop/untitled%20folder%205/Tech%20Unwind%20%E2%80%93%20Editor%20(3).html) in your browser (Chrome or Edge recommended).
2. Look at the left sidebar under **🎙️ Whisper Auto-Captions**.
3. Choose your audio source:
   - Click **"Voiceover audio file"** to select any WAV/MP3 file, OR
   - Click **"🎵 Use Track 3 Audio"** to use the audio currently loaded on the timeline.
4. Select your **Whisper Engine**:
   - **Local Whisper (Server :8765)**: Completely free, offline, and runs directly on your machine using the pre-installed PyTorch & Whisper models (`base.en` or `tiny.en`).
   - **OpenAI API (Cloud whisper-1)**: Transcribes via OpenAI's cloud API (enter your API key once; it is saved in your browser's `localStorage`).
5. Click **"⚡ Transcribe & Build Captions on Track 1"**:
   - Transcribes the speech with word-level timestamps.
   - Automatically chunks into **1 to 3 words** per clip.
   - Automatically adds `*stars*` around high-impact words (`*Nvidia*`, `*CEO*`, `*Jensen*`, `*AI*`, `*stepping down*`).
   - Places the audio on Track 3 and populates Track 1 with synchronized kinetic captions.
   - Fills the Story Builder script text so you can also use it with your images!

---

## 📋 Method 2: Paste or Drag & Drop SRT Subtitles

You can now paste or drag SRT files directly into the timeline:

1. **Clipboard Paste (Cmd+V / Ctrl+V)**:
   - Copy any SRT subtitle text from anywhere.
   - Click anywhere in the editor window and press **`Cmd+V`** (Mac) or **`Ctrl+V`** (Windows).
   - The editor detects the SRT format automatically, opens the preview dialog, and imports every cue directly onto **Track 1 (Layer 2)**.
2. **Drag & Drop `.srt` Files**:
   - Drag any `.srt` file directly from Finder / Desktop onto the timeline tracks or canvas.
   - The editor immediately parses all timecodes and builds the captions on Track 1.
3. **Dedicated "📋 Paste SRT" Button**:
   - Click **"📋 Paste SRT"** in the timeline toolbar or sidebar.
   - Paste your subtitles into the box, choose your options (`*stars*` auto-highlighting, UPPERCASE story style, replace existing), and click **Build Captions on Track 1**.
4. **Full In-Editor Editing**:
   - Every single imported SRT cue becomes an editable text clip on Track 1.
   - Click any caption clip on the timeline to edit its wording, fix timing, change colors, adjust size, or change animations in the Inspector.
   - Click the **"Layer 2"** track header to select all captions and change their styling in bulk!

---

## 💻 Method 3: Command Line (CLI)

You can run transcription directly from your terminal:

```bash
# Transcribe any audio file into 1-3 word kinetic captions and export SRT + JSON + TXT:
./whisper_transcribe.py "Audio/Generated Audio November 13, 2026 - 10_22PM.wav" \
  --model base.en \
  --out-srt subtitles.srt \
  --out-json captions_generated.json \
  --out-txt script_generated.txt
```

### Options:
- `--model base.en`: High accuracy (recommended, pre-downloaded).
- `--model tiny.en`: Ultra-fast transcription (pre-downloaded).
- `--out-srt <file.srt>`: Saves standard SubRip SRT subtitles.
- `--out-json <file.json>`: Saves editor-ready clip JSON that can be imported directly into the editor via the **"📂 Import SRT/JSON"** button.
- `--out-txt <file.txt>`: Saves 1–3 words per line script ready to paste into Story Builder.
- `--prompt "..."`: Glossary keywords to guide Whisper spelling of names and technical terms.
- `--api --api-key sk-...`: Uses OpenAI Cloud Whisper API instead of local models.

---

## 🚀 Running the Local Whisper Server

If the server ever stops, you can start it anytime with:

```bash
./start_whisper_server.sh
```

Or:

```bash
./whisper_env/bin/python3 whisper_server.py
```

It listens on `http://127.0.0.1:8765`. When running, the editor shows a green badge: `🟢 Server Ready (:8765)`.

---

## 🛡️ Anti-Hallucination & Anti-Loop Engine

Whisper has a known tendency to hallucinate repeated words or phrases when encountering silence, background music, or pauses (often repeating sentences from the beginning or creating endless "You" / "Thank you" loops). The system includes built-in safeguards:

1. **`condition_on_previous_text=False`**: Prevents Whisper from carrying previous hallucinations into subsequent 30-second windows.
2. **Temperature Fallback**: Uses adaptive temperature searches `(0.0, 0.2, 0.4, 0.6, 0.8)` to break greedy decoding repetition loops.
3. **Silence & Repetition Filtering**: Segments with high compression ratio (`> 2.4`) or silence probability (`> 0.6`) are automatically discarded.
4. **De-Looping & Hallucination Stripping**: Detects and suppresses consecutive repeating n-grams/cycles and strips trailing silence hallucination tokens (`You`, `Thank you for watching`, `Subscribe`).
5. **Exact Timecode Placement**: Captions are positioned directly at their true timestamps without stacking or drift.

---

## 🎬 Multi-Layer, Multi-Audio & Portrait Editing Workspace

### 1. Multi-Layer Visual Elements
- **Stacking Multiple Images & Visuals**: Add base video/images on `Layer 1`, secondary graphics/photos on `Layer 2`, captions/text on `Layer 3`, picture-in-picture/graphics on `Layer 4`, and top badges/overlays on `Layer 5`.
- **Z-Order Compositing**: Layers are rendered from bottom to top (Layer 1 Base rendered first, higher layers rendered in front).
- **Independent Controls**: Each image or clip has independent Position X/Y, Scale, Rotation, Opacity, Darken, Fit (cover/contain), and Keyframes.
- **Dynamic Track Creation**: Click **`➕ Visual Layer`** in the timeline toolbar or sidebar to add as many visual layers as your project needs.
- **Inspector Track Selector**: Move any clip between layers anytime via the **Track / Layer** dropdown in the Inspector panel or by dragging on the timeline.

### 2. Multi-Audio Tracks & Sound FX
- **Independent Audio Lanes**: Audio tracks (`Audio 1 Voiceover`, `Audio 2 Background Music`, `Audio 3 Sound FX`, `Audio 4 Ambience`) run simultaneously on the timeline.
- **No Overwriting**: Adding background music or sound effects (clicks, typing, swooshes, transitions) places them on dedicated tracks without replacing voiceover audio.
- **Smart Placement**: Dropping or adding audio automatically selects an unoccupied audio track or the hovered track.
- **Independent Controls**: Each audio clip has Volume (0–200%), Fade In, Fade Out, and Mute controls. Each track lane also has a one-click **Mute (🔊/🔇)** button.
- **Export Mixdown**: All audio tracks are mixed together in real time during playback and exported into a single MP4 with synchronized AAC audio.
- **Dynamic Audio Tracks**: Click **`➕ Audio Track`** to add unlimited sound tracks.

### 3. Expanded Portrait Editing Workspace
- **Right-Side Display Deck**: When working with 9:16 portrait videos (TikTok, Reels, Shorts), toggle the **Expanded Portrait Workspace** to dock the preview panel along the entire right-hand side from top to bottom.
- **Full-Height Display**: The portrait preview expands to the full height of your browser window (more than 2.5× larger) with zero vertical squishing, zero cropping, and full clarity.
- **Side-by-Side Tools**: Project panels, Whisper, Story Builder, and Properties Inspector remain visible on the left/center alongside the wide multi-layer timeline below.
- **Instant Toggle**: Switch between **Standard Layout** and **Portrait Workspace** anytime via:
  - Header button: **`📱 Portrait Workspace`**
  - Preview header: **`📱 Portrait Deck`**
  - Keyboard shortcut: **`Shift + P`**
  - Automatic activation when selecting `1080x1920 (TikTok, Reels, Shorts)` canvas size.
