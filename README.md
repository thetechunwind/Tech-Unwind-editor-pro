# Tech Unwind Editor (Pure Rust macOS Video & Motion Graphics Software)

A native, production-ready macOS desktop video & motion-graphics editor built in **pure Rust** (`eframe` / `egui` + `tiny-skia` + `cosmic-text` + `symphonia` + `cpal`).

## Features

- **Pure-Rust 2D/3D Motion Graphics Engine (37 Templates)**
  - **Core & Brand**: Headline reveal, Lower third, Breaking banner, Number count-up, Logo sting, Scene transition (`blur`, `fade`, `wipe`, `dissolve`, `slide`, `flash`, `circle`, `zoom`), Quote reveal, News ticker, Weekly recap intro, YouTube recap/explainer intros, Rotating logo, Solid card, Corner logo tag.
  - **Data & Editorial**: Line graph, Bar graph, Donut graph, Newspaper headline highlight, Newspaper text highlight, World Map location highlight (720×280 dot-matrix globe + 47 city presets), Phone scrolling feed (interactive hand & thumb + skin tones).
  - **Kinetic & Identity Pack**: Kinetic words cycle, Word chips picker, Falling letters, Pixel reveal to post, Story title (weekly), Weekly intro (episode), Section divider, Chapter heading (Tech Talks), Source label overlay, End card CTA, Callouts on an object, Quote card.
  - **3D Paper & Mesh Deformation**:
    - **Folded Paper Unfold** (Tri-fold H/V, Quad cross-fold, Gate fold, Accordion H/V, 3D perspective strip projection, ghost print-through, cast & desk shadows).
    - **Crumpled Paper Reveal** (12×12 spring-damped mesh warp, crease lines, blob-to-rect morph clip).
    - **Page Turn Reveal** (perspective curl, paper back colors, blurred drop shadow).
    - **Puppet Pin Warp** (Moving Least Squares rigid 2D deformation, per-pin local rotation, interactive canvas pin placement/dragging/rotation, Starter Body Rig, Looping Wave preset).
- **Multi-Track Timeline & Keyframe Engine**
  - Dynamic Visual Layers & Audio Tracks with per-track Mute, click-to-select-track, audio waveform previews, clip split/duplicate/trim, marquee box selection, snapping, and drag-and-drop media placement.
  - Keyframe animation for Transform (`X`, `Y`, `Scale`, `Rotation`, `Opacity`), Effect Layers (`Blur`, `Brightness`, `Contrast`, `Hue Rotate`, `Saturate`), and Puppet Pins (`Pin X`, `Pin Y`, `Pin Rot`), with `Smooth`, `Ease Out`, `Ease In`, and `Linear` interpolation + interactive timeline diamond popover + Blur-to-Clear transition builder.
- **Story Builder, SRT & Whisper Auto-Captions**
  - Paste/import `.srt`, `.json`, or `.txt` captions directly onto Track 1 with automatic `*lime*` keyword highlighting and `_italic_` styling.
  - Transcribe voiceovers via Local Whisper server (`127.0.0.1:8765`) or OpenAI Cloud Whisper API (`whisper-1`).
  - One-click **⚡ Nvidia 40s Story** preset loader and **Story Builder** (script + photos/videos → captioned Ken Burns edit).
- **Real-Time CoreAudio Playback & Export**
  - Pure-Rust multi-track real-time audio mixer (`cpal`) and 48kHz stereo WAV mixdown (`hound`).
  - Export up to **4K (2×)**: H.264 + AAC MP4, MP4 + separate WAV (for DaVinci Resolve), or transparent PNG Sequence ZIP + WAV.
- **Project Save/Load & Undo/Redo**
  - Save/open `.tuproj` JSON project files and 50-step Undo/Redo (`Cmd+Z` / `Cmd+Shift+Z`).

## Download for macOS

1. Open the **Releases** page of this GitHub repository (or **Actions → Build macOS App & Release → Artifacts**).
2. Download the `.dmg` matching your Mac:
   - **Apple Silicon (M1/M2/M3/M4)**: `TechUnwindEditor-Apple-Silicon-arm64.dmg`
   - **Intel Mac**: `TechUnwindEditor-Intel-x86_64.dmg`
3. Open the `.dmg` and drag **Tech Unwind Editor.app** into **Applications**.
4. *(If macOS Gatekeeper warns on first launch for an ad-hoc signed app)*: Right-click `Tech Unwind Editor.app` → **Open**, or run:
   ```bash
   xattr -cr "/Applications/Tech Unwind Editor.app"
   ```

## Build from Source (macOS)

```bash
cargo test
cargo build --release
./packaging/macos/build_app.sh
./packaging/macos/create_dmg.sh
```

## Keyboard Shortcuts

- `Space`: Play / Pause
- `S`: Split selected clip at playhead
- `Delete` / `Backspace`: Delete selected clip(s)
- `←` / `→`: Step 1 frame (`Shift + ←/→`: step 1 second)
- `Shift + P`: Toggle Portrait Workspace
- `Cmd + Z` / `Cmd + Shift + Z`: Undo / Redo
- `Cmd + A` / `Esc`: Select All / Clear Selection
