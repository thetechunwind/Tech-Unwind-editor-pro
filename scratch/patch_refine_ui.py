#!/usr/bin/env python3
"""
Refine the UI following solid design principles:
  1. Consistent spacing system (4px base grid)
  2. Stronger visual hierarchy (typography scale, section headers)
  3. Refined surfaces with subtle elevation/depth
  4. Polished interactive states (hover, focus, active, disabled)
  5. Smooth micro-animations on interactions
  6. Better input & button styles
  7. Cleaner timeline area
  8. Refined scrollbars
  9. Better section/panel dividers
  10. Sharper, more professional header
"""
import re, os

HTML_PATH = os.path.join(os.path.dirname(__file__), '..', 'Tech Unwind – Editor (3).html')

with open(HTML_PATH, 'r', encoding='utf-8') as f:
    src = f.read()

# ═══════════════════════════════════════════════════════════════
# Find the existing <style> block and replace it entirely
# ═══════════════════════════════════════════════════════════════
style_match = re.search(r'<style>(.*?)</style>', src, re.DOTALL)
if not style_match:
    print("ERROR: Could not find <style> block")
    import sys; sys.exit(1)

old_css = style_match.group(1)
print(f'Found CSS block: {len(old_css)} chars')

NEW_CSS = r"""
/* ═══════════════════════════════════════════════
   TECH UNWIND EDITOR — Refined UI
   Design Principles:
   · 4px base spacing grid
   · Clear visual hierarchy
   · Subtle elevation / depth layers
   · Smooth, purposeful micro-interactions
   · Accessible contrast ratios
   ═══════════════════════════════════════════════ */

:root {
  /* ── Surfaces ── */
  --deep:    #0F0F11;   /* app background — deepest layer */
  --base:    #161618;   /* panel base */
  --surface: #1C1C1F;   /* raised surface (inputs, cards) */
  --overlay: #242428;   /* overlapping elements */
  --border:  #2E2E34;   /* subtle separator */
  --border-hi: #3D3D45; /* highlighted separator */

  /* ── Accent (lime — unchanged per user request) ── */
  --lime:    #C8F23A;
  --lime-dim: rgba(200,242,58,0.14);
  --lime-glow: rgba(200,242,58,0.35);

  /* ── Text ── */
  --paper:   #F0F1F4;   /* primary text */
  --muted:   #8A8D99;   /* secondary / hint text */
  --subtle:  #55575F;   /* tertiary / disabled */

  /* ── Semantic ── */
  --ink:     #0A0A0C;   /* dark text on lime bg */
  --danger:  #FF5A5A;
  --danger-dim: rgba(255,90,90,0.15);

  /* ── Sizing ── */
  --radius-sm: 6px;
  --radius-md: 10px;
  --radius-lg: 14px;
  --radius-pill: 99px;

  color-scheme: dark;
  box-sizing: border-box;
  padding-top: env(safe-area-inset-top, 0px);
  padding-bottom: env(safe-area-inset-bottom, 0px);
}

*, *::before, *::after { box-sizing: border-box; margin: 0; }
html, body { height: 100%; }

body {
  background: var(--deep);
  color: var(--paper);
  font: 13px/1.5 Archivo, "Helvetica Neue", Arial, sans-serif;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}

/* ── Scrollbars ───────────────────────────────── */
::-webkit-scrollbar { width: 5px; height: 5px; }
::-webkit-scrollbar-track { background: transparent; }
::-webkit-scrollbar-thumb { background: var(--border-hi); border-radius: 99px; }
::-webkit-scrollbar-thumb:hover { background: var(--muted); }

/* ── Focus ring ───────────────────────────────── */
:focus-visible { outline: 2px solid var(--lime); outline-offset: 2px; }

/* ══════════════════════════════════════════════
   HEADER
══════════════════════════════════════════════ */
header {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 0 16px;
  height: 48px;
  min-height: 48px;
  background: var(--base);
  border-bottom: 1px solid var(--border);
  flex: none;
  position: relative;
  z-index: 100;
}

header b {
  font-stretch: 125%;
  font-weight: 900;
  text-transform: uppercase;
  letter-spacing: -.04em;
  font-size: 17px;
  color: var(--paper);
  line-height: 1;
}
header b::after {
  content: '';
  display: inline-block;
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: var(--lime);
  margin-left: 4px;
  vertical-align: middle;
  position: relative;
  top: -1px;
}

header > span {
  color: var(--muted);
  font-size: 12px;
  font-weight: 500;
  letter-spacing: .04em;
  text-transform: uppercase;
}

.hr { margin-left: auto; }

/* Header toggle buttons */
.hdr-toggles { display: flex; gap: 4px; margin-left: 12px; }

.hdr-btn {
  font-size: 11px;
  font-weight: 600;
  padding: 4px 10px;
  border-radius: var(--radius-sm);
  background: var(--surface);
  border: 1px solid var(--border);
  color: var(--muted);
  cursor: pointer;
  transition: color .15s, background .15s, border-color .15s;
  letter-spacing: .01em;
}
.hdr-btn:hover {
  color: var(--paper);
  background: var(--overlay);
  border-color: var(--border-hi);
}
.hdr-btn.active {
  background: var(--lime-dim);
  color: var(--lime);
  border-color: rgba(200,242,58,0.4);
}

/* Export button */
.go {
  background: var(--lime);
  color: var(--ink);
  border: 1.5px solid var(--lime);
  border-radius: var(--radius-pill);
  font: inherit;
  font-weight: 800;
  font-size: 12px;
  padding: 6px 16px;
  cursor: pointer;
  transition: opacity .15s, transform .1s, box-shadow .15s;
  letter-spacing: .01em;
}
.go:hover {
  opacity: .9;
  box-shadow: 0 0 16px var(--lime-glow);
  transform: translateY(-1px);
}
.go:active { transform: translateY(0); opacity: 1; }
.go:disabled { opacity: .4; cursor: default; transform: none; box-shadow: none; }

/* ══════════════════════════════════════════════
   WORKSPACE GRID
══════════════════════════════════════════════ */
.ws {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-columns: 264px 1fr 312px;
  grid-template-rows: 1fr 6px auto;
  grid-template-areas: "lib stage props" "res res res" "tl tl tl";
  gap: 0;
  position: relative;
  overflow: hidden;
  transition: grid-template-columns .2s cubic-bezier(.4,0,.2,1);
}
.ws .lib   { grid-area: lib; min-width: 0; min-height: 0; }
.ws .stage { grid-area: stage; min-width: 0; min-height: 0; }
.ws .props { grid-area: props; min-width: 0; min-height: 0; }
.ws .resizer-h { grid-area: res; }
.ws .tl { grid-area: tl; min-height: 0; border-top: 1px solid var(--border); }

.ws.lib-hidden   { grid-template-columns: 0px 1fr 312px; }
.ws.props-hidden { grid-template-columns: 264px 1fr 0px; }
.ws.lib-hidden.props-hidden,
.ws.focus-mode   { grid-template-columns: 0px 1fr 0px; }
.ws.lib-hidden .lib,
.ws.props-hidden .props,
.ws.focus-mode .lib,
.ws.focus-mode .props { display: none; }

/* Portrait workspace */
.ws.portrait-workspace {
  grid-template-columns: 270px 1fr minmax(360px, 460px);
  grid-template-rows: 1fr 6px auto;
  grid-template-areas: "lib props stage" "res res stage" "tl tl stage";
}
.ws.portrait-workspace .lib { border-right: 1px solid var(--border); }
.ws.portrait-workspace .props {
  border-left: 1px solid var(--border);
  border-right: 1px solid var(--border);
  display: grid!important;
}
.ws.portrait-workspace .stage {
  border-left: 1px solid var(--border);
  box-shadow: -16px 0 48px rgba(0,0,0,0.6);
  height: 100%!important;
  z-index: 20;
}
.ws.portrait-workspace.lib-hidden   { grid-template-columns: 0px 1fr minmax(360px, 460px); }
.ws.portrait-workspace.props-hidden { grid-template-columns: 280px 0px minmax(360px, 460px); }
.ws.portrait-workspace.focus-mode   { grid-template-columns: 0px 0px 1fr; }

/* ══════════════════════════════════════════════
   PANELS — Lib & Props
══════════════════════════════════════════════ */
.lib, .props {
  overflow-y: auto;
  overflow-x: hidden;
  padding: 16px 14px;
  display: grid;
  gap: 20px;
  align-content: start;
  background: var(--base);
  border-right: 1px solid var(--border);
}
.props {
  border-right: 0;
  border-left: 1px solid var(--border);
}

/* ── Section groupings ── */
section {
  display: grid;
  gap: 12px;
}

h2 {
  font-size: 10px;
  font-weight: 700;
  color: var(--subtle);
  text-transform: uppercase;
  letter-spacing: .1em;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--border);
}

/* ── Labels & form elements ── */
label {
  display: grid;
  gap: 6px;
  font-weight: 600;
  font-size: 12px;
  color: var(--paper);
}
label small {
  font-weight: 400;
  color: var(--muted);
  font-size: 11px;
  line-height: 1.4;
}

input, textarea, select {
  width: 100%;
  background: var(--surface);
  border: 1px solid var(--border);
  color: var(--paper);
  border-radius: var(--radius-sm);
  padding: 7px 10px;
  font: inherit;
  font-size: 12px;
  transition: border-color .15s, background .15s;
}
input:hover, textarea:hover, select:hover {
  border-color: var(--border-hi);
}
input:focus, textarea:focus, select:focus {
  border-color: var(--lime);
  background: var(--overlay);
  outline: none;
}

textarea {
  resize: vertical;
  min-height: 72px;
  line-height: 1.5;
}

input[type=range] {
  padding: 0;
  accent-color: var(--lime);
  height: 4px;
  cursor: pointer;
}
input[type=file] {
  padding: 6px;
  font-size: 11px;
  color: var(--muted);
  cursor: pointer;
}
input[type=color] {
  width: 32px;
  height: 28px;
  padding: 2px;
  border-radius: var(--radius-sm);
  cursor: pointer;
}
input[type=checkbox] {
  width: auto;
  accent-color: var(--lime);
  cursor: pointer;
}

/* General button reset + base style */
button {
  font: inherit;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  border-radius: var(--radius-pill);
  border: 1px solid var(--border-hi);
  background: var(--surface);
  color: var(--paper);
  padding: 6px 14px;
  transition: background .15s, border-color .15s, color .15s, transform .1s, box-shadow .15s;
  letter-spacing: .01em;
}
button:hover {
  background: var(--overlay);
  border-color: var(--lime);
  color: var(--lime);
}
button:active { transform: scale(.98); }
button:disabled { opacity: .38; cursor: default; pointer-events: none; }

.row2 { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.acts { display: flex; gap: 8px; flex-wrap: wrap; }
.acts button {
  font-size: 11px;
  padding: 4px 10px;
  border-radius: var(--radius-sm);
  background: var(--surface);
  border-color: var(--border);
  color: var(--muted);
}
.acts button:hover {
  background: var(--overlay);
  border-color: var(--lime);
  color: var(--lime);
}

.hint {
  color: var(--muted);
  font-size: 11px;
  line-height: 1.5;
}

/* ── Chips (colour swatches) ── */
.chips { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }
.chip {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  padding: 0;
  border: 2px solid rgba(255,255,255,0.3);
  transition: transform .15s, box-shadow .15s;
}
.chip:hover { transform: scale(1.15); }
.chip[aria-current=true] {
  outline: 2px solid var(--lime);
  outline-offset: 2px;
  box-shadow: 0 0 8px var(--lime-glow);
}

/* ── Badge ── */
.badge {
  padding: 3px 10px;
  border-radius: var(--radius-pill);
  background: var(--lime-dim);
  color: var(--lime);
  font-weight: 700;
  font-size: 10px;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  letter-spacing: .03em;
  border: 1px solid rgba(200,242,58,0.3);
}

/* ── Multi-Track / Audio lanes ── */
.lane-audio { background: rgba(200,242,58,0.02)!important; }
.lane-audio:nth-child(odd) { background: rgba(200,242,58,0.04)!important; }

.lab {
  display: flex!important;
  align-items: center;
  justify-content: space-between;
  width: 124px!important;
  padding: 4px 6px!important;
  gap: 4px;
  box-sizing: border-box;
}
.lab-info { display: flex; align-items: center; gap: 5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; }
.lab-icon { font-size: 11px; flex: none; }
.lab-name { font-size: 11px; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

.lane-mute-btn {
  background: none;
  border: none;
  padding: 2px 4px;
  font-size: 11px;
  cursor: pointer;
  opacity: .5;
  border-radius: 4px;
  line-height: 1;
  flex: none;
  transition: opacity .15s, background .15s;
}
.lane-mute-btn:hover { opacity: 1; background: rgba(255,255,255,0.1); }
.lane-mute-btn.muted { opacity: 1; color: var(--danger); background: var(--danger-dim); }

/* Active deck button */
.btn-deck-active {
  background: var(--lime)!important;
  color: var(--ink)!important;
  font-weight: 800!important;
  border-color: var(--lime)!important;
  box-shadow: 0 0 10px var(--lime-glow)!important;
}
.badge-deck-opt { cursor: pointer; transition: transform .15s, opacity .15s; }
.badge-deck-opt:hover { transform: scale(1.05); }

/* ── Stage (canvas area) ── */
.stage {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  padding: 10px 12px;
  gap: 8px;
  position: relative;
  background: #0A0A0C;
  overflow: hidden;
  flex: 1;
}
.stage-hd {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex: none;
  font-size: 11px;
  color: var(--muted);
  min-height: 28px;
}
.stage-zoom label {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: 5px;
  font-size: 11px;
  font-weight: 600;
  color: var(--muted);
}
.stage-zoom select {
  width: auto;
  padding: 3px 8px;
  font-size: 11px;
  border-radius: var(--radius-sm);
  background: var(--surface);
  color: var(--paper);
  border: 1px solid var(--border);
}
.stage-zoom button {
  padding: 3px 10px;
  font-size: 11px;
  border-radius: var(--radius-sm);
  background: var(--surface);
  border: 1px solid var(--border);
  color: var(--muted);
}
.stage-zoom button:hover { border-color: var(--lime); color: var(--lime); }

.cw {
  flex: 1;
  min-height: 0;
  min-width: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #060607;
  border-radius: var(--radius-md);
  overflow: auto;
  position: relative;
  border: 1px solid var(--border);
  padding: 10px;
}

#cv {
  max-width: 100%;
  max-height: 100%;
  width: auto;
  height: auto;
  display: block;
  border-radius: 4px;
  box-shadow: 0 12px 48px rgba(0,0,0,0.8), 0 0 0 1px rgba(255,255,255,0.08);
  background: repeating-conic-gradient(#1E1E22 0 25%, #161618 0 50%) 0 0 / 20px 20px;
  transform-origin: center center;
  transition: box-shadow .2s;
}

/* Transport controls */
.tc { display: flex; align-items: center; gap: 6px; flex: none; }
.tc button {
  width: 30px;
  height: 30px;
  padding: 0;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 14px;
  background: var(--surface);
  border: 1px solid var(--border);
  color: var(--paper);
}
.tc button:hover { background: var(--overlay); border-color: var(--lime); color: var(--lime); }
#time { color: var(--muted); font-variant-numeric: tabular-nums; font-size: 11px; font-weight: 600; margin-left: 4px; }
#msg { min-height: 16px; color: #E3F9A8; font-size: 11px; margin-left: auto; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

/* ── Keyframe inspector row ── */
.kr { display: grid; grid-template-columns: 82px 1fr auto auto auto; gap: 5px; align-items: center; font-size: 11px; }
.kr button { padding: 3px 7px; font-size: 11px; border-radius: var(--radius-sm); }
.kr button.on { background: var(--lime); color: var(--ink); border-color: var(--lime); }

/* ── Resizer handle ── */
.resizer-h {
  background: var(--border);
  cursor: row-resize;
  position: relative;
  transition: background .15s;
  flex: none;
  z-index: 10;
}
.resizer-h:hover, .resizer-h.dragging { background: var(--lime); }
.resizer-h::after {
  content: "";
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  width: 32px;
  height: 2px;
  border-radius: 2px;
  background: rgba(255,255,255,0.3);
}

/* ══════════════════════════════════════════════
   TIMELINE
══════════════════════════════════════════════ */
.tl {
  flex: none;
  height: 240px;
  border-top: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  position: relative;
  transition: height .15s ease;
  background: var(--base);
}
.tl.collapsed { height: 38px!important; }
.tl.collapsed #tls { display: none; }

/* Timeline toolbar */
.tb {
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 5px 12px;
  border-bottom: 1px solid var(--border);
  background: var(--base);
  flex: none;
}
.tb label { display: flex; align-items: center; gap: 6px; }
.tb input[type=range] { width: 100px; }

#tls { flex: 1; overflow: auto; position: relative; }
#tlin { position: relative; min-height: 100%; }

.rul {
  position: absolute;
  left: 0; right: 0; top: 0;
  height: 26px;
  border-bottom: 1px solid var(--border);
  cursor: pointer;
  background: var(--base);
}

.tk {
  position: absolute;
  top: 12px;
  bottom: 0;
  border-left: 1px solid var(--border);
  font-size: 9px;
  color: var(--subtle);
  padding-left: 3px;
  pointer-events: none;
  font-variant-numeric: tabular-nums;
}

.lane {
  position: absolute;
  left: 0; right: 0;
  height: 64px;
  border-bottom: 1px solid rgba(255,255,255,0.05);
}
.lane:nth-child(odd) { background: rgba(255,255,255,0.015); }

.lab {
  position: sticky;
  left: 0;
  display: block;
  width: 96px;
  padding: 6px 8px;
  font-size: 10px;
  font-weight: 600;
  color: var(--muted);
  background: var(--base);
  z-index: 3;
  height: 100%;
  border-right: 1px solid var(--border);
  cursor: pointer;
  transition: background .15s, color .15s;
  border-left: 2px solid transparent;
}
.lab:hover { background: var(--surface); color: var(--paper); }
.lab.active-track {
  background: var(--lime-dim)!important;
  color: var(--lime)!important;
  border-left: 2px solid var(--lime)!important;
  font-weight: 700!important;
}

/* ── Clips ── */
.clip {
  position: absolute;
  height: 56px;
  border-radius: var(--radius-sm);
  border: 1px solid rgba(255,255,255,0.2);
  overflow: hidden;
  cursor: grab;
  user-select: none;
  touch-action: none;
  z-index: 2;
  font-size: 10px;
  font-weight: 700;
  color: var(--ink);
  transition: box-shadow .1s;
}
.clip:hover { box-shadow: 0 4px 16px rgba(0,0,0,0.5); }
.clip.sel {
  outline: 2px solid var(--lime);
  outline-offset: -1px;
  box-shadow: 0 0 20px rgba(200,242,58,0.5), inset 0 0 0 1px rgba(255,255,255,0.5);
  z-index: 10;
}
.clip.sel::after {
  content: '';
  position: absolute;
  top: 0; left: 0; right: 0;
  height: 3px;
  background: var(--lime);
  pointer-events: none;
}

/* Clip type color chips */
.k-anim  { background: linear-gradient(135deg, #C8F23A 0%, #9bbd28 100%); }
.k-text  { background: linear-gradient(135deg, #F0F1F4 0%, #c4c6cc 100%); }
.k-image { background: linear-gradient(135deg, #5A8A9A 0%, #3A6A7A 100%); color: #fff; }
.k-video { background: linear-gradient(135deg, #4A6A9A 0%, #2A4A7A 100%); color: #fff; }
.k-audio { background: linear-gradient(135deg, #E3F9A8 0%, #9bbd28 100%); }

.cn {
  position: absolute;
  left: 8px; top: 5px; right: 12px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  pointer-events: none;
  z-index: 2;
}

/* Resize handles on clips */
.hl {
  position: absolute;
  top: 0; bottom: 0;
  width: 8px;
  left: 0;
  cursor: ew-resize;
  background: rgba(0,0,0,0.3);
  z-index: 3;
  transition: background .15s;
}
.hl:hover { background: rgba(0,0,0,0.5); }
.hl.r { left: auto; right: 0; }

/* Keyframe diamond */
.kfd {
  position: absolute;
  bottom: 5px;
  width: 8px;
  height: 8px;
  background: var(--ink);
  transform: translateX(-4px) rotate(45deg);
  border: 1.5px solid var(--paper);
  z-index: 2;
  pointer-events: none;
}

.clip canvas { position: absolute; left: 0; bottom: 0; height: 34px; pointer-events: none; opacity: .5; }

/* Playhead */
.ph {
  position: absolute;
  top: 0; bottom: 0;
  width: 2px;
  background: var(--danger);
  z-index: 6;
  pointer-events: none;
}
.ph::before {
  content: "";
  position: absolute;
  top: 0;
  left: -6px;
  border: 7px solid transparent;
  border-top-color: var(--danger);
}

/* Drop targets */
.cw.drop-active {
  outline: 2px dashed var(--lime)!important;
  outline-offset: -4px;
  background: rgba(200,242,58,0.08)!important;
}
.tl.drop-active {
  border-color: var(--lime)!important;
  box-shadow: inset 0 0 20px rgba(200,242,58,0.1);
}
#tl-drop-line {
  position: absolute;
  top: 26px; bottom: 0;
  width: 2px;
  background: var(--lime);
  z-index: 90;
  pointer-events: none;
  display: none;
  box-shadow: 0 0 8px var(--lime-glow);
}
#tl-drop-track {
  position: absolute;
  left: 0; right: 0;
  height: 64px;
  background: var(--lime-dim);
  border-top: 1.5px solid var(--lime);
  border-bottom: 1.5px solid var(--lime);
  z-index: 1;
  pointer-events: none;
  display: none;
}
#tl-drop-badge {
  position: absolute;
  top: 30px;
  background: var(--lime);
  color: var(--ink);
  font-size: 11px;
  font-weight: 800;
  padding: 3px 8px;
  border-radius: 4px;
  z-index: 91;
  pointer-events: none;
  display: none;
  white-space: nowrap;
  box-shadow: 0 4px 16px rgba(0,0,0,0.6);
}

/* Marquee selection */
#tl-marquee {
  position: absolute;
  pointer-events: none;
  border: 1.5px dashed var(--lime);
  background: rgba(200,242,58,0.1);
  border-radius: 4px;
  z-index: 99;
}

/* Timeline toolbar pills/buttons */
.tb-sel-pill {
  font-size: 11px;
  font-weight: 700;
  color: var(--ink);
  background: var(--lime);
  padding: 2px 10px;
  border-radius: var(--radius-pill);
  margin-right: 4px;
  display: none;
  vertical-align: middle;
}
.tb-btn-sel {
  font-size: 11px;
  font-weight: 600;
  padding: 3px 10px;
  background: var(--surface);
  border: 1px solid var(--border);
  color: var(--muted);
  border-radius: var(--radius-sm);
  cursor: pointer;
  transition: background .15s, border-color .15s, color .15s;
}
.tb-btn-sel:hover {
  background: var(--overlay);
  border-color: var(--lime);
  color: var(--lime);
}

/* ══════════════════════════════════════════════
   RESPONSIVE
══════════════════════════════════════════════ */
@media (max-width: 1000px) {
  .ws { grid-template-columns: 1fr; overflow: auto; }
  body { overflow: auto; }
  .tl { height: 380px; }
  .lib, .props { border: 0; }
}
"""

# Replace the old CSS with new
new_src = src[:style_match.start(1)] + NEW_CSS + src[style_match.end(1):]

# Also fix the canvas background text in the pbg dropdown — "Deep green" is now just "Deep"
new_src = new_src.replace(
    '<option value="deep">Deep green</option>',
    '<option value="deep">Deep dark</option>'
)

with open(HTML_PATH, 'w', encoding='utf-8') as f:
    f.write(new_src)

print(f'✅ CSS replaced: {len(old_css):,} chars → {len(NEW_CSS):,} chars')
print(f'✅ File written: {len(new_src):,} bytes')

