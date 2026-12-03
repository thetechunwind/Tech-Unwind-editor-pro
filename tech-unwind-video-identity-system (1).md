# TECH UNWIND — VIDEO IDENTITY & MOTION GRAPHICS SYSTEM

Status: version 1.0, 6 Nov 2026. This extends the existing identity. The logo, logo animation, colours, fonts and the template and motion tools already built are **not** redesigned here. Everything marked **(built)** exists today in the Tech Unwind Editor or Motion Studio. Everything marked **(to build)** still needs producing.

**What this document is based on.** I examined five reference videos (frame sheets at 2 frames per second, plus measured cut rates and loudness). I could not listen to them, so sound-design details beyond loudness are recommendations, not observations. I did not and cannot create native DaVinci Fusion files here: the Fusion section is a precise build guide, and the editor produces drop-in assets (PNG sequences with transparency, MP4, WAV) that work in Resolve today.

---
## 1. WHAT THE REFERENCES DO (AND WHY IT WORKS)

| # | Reference | Length | Avg shot* | Loudness | What it is |
|---|---|---|---|---|---|
| 1 | “Birds aren’t real” collage | 15 s (5 s loop ×3) | n/a (continuous animation) | −14.7 LUFS | Mixed-media collage: Capitol, cut-outs, red crowds, duotone grade, film grain, slow parallax push into a giant bird with a target reticle, tiny micro-text in the corners |
| 2 | Hedy Lamarr explainer | 32 s | ≈1.1 s | −14.2 LUFS | Paper and parchment surfaces, sparse serif-italic words, cut-out illustration (radio tower with signal arcs), UI chips (Wi-Fi, Bluetooth, GPS) with ripples, gold frames, two-panel transitions |
| 3 | “The Scream” explainer | 42 s | ≈3.5 s | −14.4 LUFS | One hero object (the painting) staged in different “sets”: gallery wall with a spotlight lamp, gridded white wall, green cutting mat with a hand, dark spotlight. Serif title with a red italic accent word, big year with a red underline, labels around the object, words that float and scatter |
| 4 | Founders brand film | 94 s | ≈1.2 s | −22.9 LUFS, range 5.2 LU | Interview and b-roll. Big rounded-sans captions, word by word, previous words dimmed, accent-colour words, rounded video cards on cream, phone mock-ups on a cutting mat |
| 5 | History of money | 26 s | ≈0.8 s | −14.3 LUFS | Neutral linen and paper backgrounds, one object per frame (coin, card, phone on newspaper, hands), small serif words, sepia illustration, matrix code |

*Measured by scene-change detection at a 0.25 threshold. For reference 1 the detector is unreliable because the grain and continuous animation trigger it.

### The creative principles, extracted
1. **One subject per frame.** Every strong frame has a single hero object or face and a lot of empty space (refs 3 and 5).
2. **Two typographic voices.** A loud display face for claims, plus a small editorial serif italic for annotation. The contrast is what feels “premium” (refs 2, 3, 5).
3. **Consistent “sets”.** The same object is shown on a small set of recurring surfaces (wall, paper, mat, spotlight), which makes a fast-cut video feel like one world (ref 3).
4. **Explain with callouts, not paragraphs.** Labels with leader lines, UI chips and signal rings replace sentences (refs 2, 3).
5. **A single hot accent.** One strong colour (red in the references) is used only for emphasis: a word, an underline, a signal (refs 2, 3).
6. **Captions as choreography.** Words arrive one by one on the voice beat, re-centre or stack, and the older words dim (refs 4 and the Founded reference).
7. **Pacing in two gears.** Fast cuts of about 1 second for information, then a 3 to 4 second scenic hold with camera motion so the viewer can breathe (refs 2, 3 vs 5).
8. **Constant micro-motion.** Nothing is ever perfectly still: slow push-ins, parallax, grain, drifting words (refs 1, 3).
9. **Texture over gradient.** Paper, linen, grain and cut-out shadows give a tactile, editorial feel without flashy effects (refs 1, 2, 5).
10. **Loudness discipline.** Four of five sit at about −14 LUFS with almost no range (1.8 to 2.8 LU): a flat, platform-ready mix. Reference 4 is quiet and dynamic, which is a dialogue-led mix, not a target to copy.
11. **Retention structure.** A hook in the first second, an open question (“what if fear could be turned into a painting?”), a new visual surface every 2 to 4 seconds, and a payoff.

### What we do not copy
The torn-paper collage look, the red palette, the specific footage, the music, and the promotional end screens. We borrow the *principles*.

---
## 2. THE TECH UNWIND VIDEO LANGUAGE

**Core idea (already in the brand):** *every story has a knot, and we unwind it.* In video this becomes one repeating motion: **reveal from below behind a mask, hold, exit upward**, with rings that open, lines that draw and a dot that floats free.

### 2.1 Surfaces (the recurring “sets”)
| Surface | Colour | Used for |
|---|---|---|
| **Deep** | Deep green with a soft green glow and a faint lime ring | News, hooks, shorts, weekly shows |
| **Paper** | Paper with ink text and Moss accents | Tech Talks, explainers, quotes, diagrams |
| **Signal** | Lime full-frame | Section dividers, big numbers, emphasis beats |
Never invent a fourth surface. Photography and footage sit *on* these, graded toward green (see 2.5).

### 2.2 Palette (existing, unchanged)
| Colour | HEX | Fusion float RGB |
|---|---|---|
| Deep green | `#0D2B1D` | 0.051, 0.169, 0.114 |
| Forest | `#134430` | 0.075, 0.267, 0.188 |
| Moss | `#1E6046` | 0.118, 0.376, 0.275 |
| Green | `#2F8A63` | 0.184, 0.541, 0.388 |
| Lime | `#C8F23A` | 0.784, 0.949, 0.227 |
| Mint | `#E3F9A8` | 0.89, 0.976, 0.659 |
| Paper | `#F2F5EA` | 0.949, 0.961, 0.918 |
| Ink | `#07170F` | 0.027, 0.09, 0.059 |
**Lime is the single signal colour.** Use it for the highlighted word, the source dot, the progress bar and callout tags. Lime never appears as large decoration except on the Signal surface.

### 2.3 Typography (existing, unchanged)
- **Display:** Archivo, expanded width (125%), weight 900, uppercase, tracking −0.035 em, line height 0.95. For headlines, numbers, tags.
- **Editorial voice:** Newsreader 500 and *italic* for annotations, chapter titles, quotes and “micro words”. Never bold, never uppercase.
- **Captions (story style):** Archivo 800, semi-expanded, tracking −0.045 em, white with a soft shadow, centred slightly below middle (about 58% of height), words build and re-centre; accent words in lime; one or two words per phrase set in Newsreader italic.
- **UI labels and sources:** Archivo 800, 22 to 30 px at 1080 wide.
- Fonts: install the static instances of Archivo and Newsreader in your system for Resolve (see section 8).

### 2.4 Motion rules
- **Easing.** Reveals use *ease-out cubic* (equivalent to a bezier of 0.215, 0.61, 0.355, 1). Moves between two held states use *ease-in-out cubic*. Badges and pills use a *back* overshoot of about 7%.
- **Stagger.** Lines of a headline start 0.14 s apart; words in a caption step 0.12 to 0.3 s depending on the voice.
- **Durations.** Text reveal 0.6 to 0.7 s, wipes 0.35 s, exits 0.3 to 0.4 s, badge pop 0.45 s.
- **Hold.** Never hold a graphic still: add a 4 to 6 percent slow push-in or a 2 percent drift for the whole shot.
- **No effects for their own sake.** Allowed: mask reveals, wipes, scale pops, glow, grain. Not allowed: glitch packs, bounce on every element, spinning transitions, lens flares.

### 2.5 Image and footage treatment
- Grade footage and stills toward green: desaturate slightly and multiply a green tone (about `#4FAE7C`) at 25 to 35 percent. The editor's “Photo treatment” is the reference look.
- Darken busy footage 20 to 30 percent under text; add a very subtle vignette.
- Cut-out objects get a soft contact shadow (black, 16% opacity, ellipse under the object).
- Add fine film grain at 3 to 5 percent to *all* graphics and footage so everything reads as one piece.

### 2.6 Layout and safe zones (vertical 1080 × 1920)
- Side margins 64 px. Keep key text inside the centre 80% of the width.
- **Recommended** safe area (conservative, check against the current Reels and Shorts overlays before locking): keep text out of the top 250 px and the bottom 420 px, and keep 120 px clear on the right edge for action buttons.
- Corner logo tag: 5% from the top-left. Source label: bottom-left, above the bottom caption zone.
- Landscape 1920 × 1080: margins 64 px, headline block never wider than 55% of the frame.

### 2.7 Sound system
Measured from the references: about −14 LUFS integrated with a range under 3 LU for short pieces. Recommendations:
| Format | Integrated | True peak | Range |
|---|---|---|---|
| Shorts and Reels | −14 LUFS | −1 dBTP | 3 LU or less |
| Weekly compilation | −14 LUFS | −1 dBTP | 5 LU or less |
| Tech Talks (voice-led) | −16 LUFS | −1 dBTP | 6 LU or less |
Sound kit to build (original or licensed, not copied): a soft **word tick** for caption words, a short **whoosh** for wipes (0.35 s), a low **sub hit** for big numbers and stats, a 1 s **riser** into the hook and into section dividers, a soft **paper slide** for Tech Talks transitions, a **tonal sting** (about 1.5 s) for the logo. Music bed 18 to 22 dB under the voice. Duck the music by 6 dB under captions that matter.

---
## 3. SHORT-FORM SYSTEM (Instagram Reels, YouTube Shorts)

Canvas 1080 × 1920, 30 fps, 45 to 60 seconds.

### Structure
| Time | Beat | Elements |
|---|---|---|
| 0 to 1 s | **Hook** | Full-bleed image or the Deep surface, hook headline (kinetic words or story caption), corner logo tag |
| 1 to 8 s | **Context** | Photo or clip cuts every 1 to 1.5 s, story captions building word by word |
| 8 to 40 s | **Evidence beats**, one every 6 to 10 s | Big number, chart, map, callouts, quote, newspaper highlight, source label |
| 40 to 52 s | **Payoff** | Plain statement on the Signal surface (lime), then back to footage |
| last 3 s | **Close** | End card with logo, handle and Follow / Share / Save buttons |

### Elements
- **Hook headline**: Deep surface, one or two lines, lime accent word. Built with “Kinetic words” or the story-builder first scene.
- **Story captions** (built): the caption style in 2.3.
- **Lower third** (built): lime logo tile slides in, paper bar opens with name and role. Overlay on its own layer.
- **Source label** (built): small dark capsule with a lime dot and the publication name, bottom-left, 3 s, appears when a claim is made.
- **Big stat** (built): count-up number on the Signal surface with an underline and one line of context.
- **Charts and map** (built): line, bar, donut and location-highlight animations.
- **Callouts** (built): labels with leader lines around a subject.
- **Transitions**: lime wipe (built) for topic changes; hard cuts everywhere else.
- **End card** (built): see section 5.

---
## 4. LONG-FORM SYSTEM

### 4A. Weekly Tech News compilation
Canvas 1920 × 1080 (or 1080 × 1920 for a vertical cut), 30 fps, 8 to 12 minutes.

**Make the stories feel connected with five recurring devices:**
1. **Numbered progress.** Every story title carries a thin progress bar and “03 of 8”.
2. **Section words.** Stories are grouped under a one-word lime divider (AI, Gadgets, Security, Markets).
3. **The persistent corner tag.** The logo tag stays in the top-left for the whole episode.
4. **Source labels** use one style everywhere.
5. **One closing rule.** Every story ends on a plain-language “why it matters” line before the next divider.

**Running order:** cold open (best 10 s) → **Weekly intro** (episode, date, the five top stories) → [**Section divider** → **Story title** → story (a short-form cut re-timed for landscape or the vertical cut) → source label] × N → **recap** of the week → **closing** (end card).

### 4B. Tech Talks
**Subtle distinction:** the Paper surface, serif-led titles in Newsreader, thin rules, Moss accents and progress dots. The logo tile inverts (Deep tile, lime mark). Lime is reserved for callouts and progress. Pacing is slower: 3 to 6 second holds, camera moves instead of cuts.

**Running order:** cold open → title card → [**Chapter heading** → explanation with **callouts**, **quote cards**, **diagrams**, **supporting footage**] × N → closing summary → end card.

---
## 5. MOTION GRAPHICS LIBRARY

Each element lists design, animation, purpose, application, and status.

| Element | Visual design | Animation | Purpose and use | Status |
|---|---|---|---|---|
| **Logo tag (corner)** | Lime tile with the mark plus “TECH UNWIND” in small Archivo | Fades in 0.5 s, fades out 0.4 s | Constant brand presence in every format | built |
| **Hook headline** | Deep surface, large uppercase headline, lime accent | Words type in, background wipes between phrases | First second of every short | built |
| **Story captions** | Archivo 800, tight, centred, soft shadow | Words build, previous dim, final fade to 35% | Carries the voice over footage | built |
| **Lower third** | Lime tile + paper bar, name and role | Tile slides, bar opens, reverse on exit | Name and role of a person | built |
| **Source label** | Dark capsule, lime dot, “SOURCE” + name | Slides in 0.4 s from the left | Credibility for every factual claim | built |
| **Big stat** | Lime surface, giant ink number, underline, one line of context | Counts up over 2 s, line reveals | The single most important number | built |
| **Charts** (line, bar, donut) | Dotted gridlines, lime data, label bubble | Lines draw, bars grow, slices sweep | Data in under 8 s | built |
| **Map highlight** | Dotted world, camera zoom, region glows lime, pin and rings | Fly-in 3 s, pin drop, card | Location stories | built |
| **Callouts** | Subject centred, lime tags with leader lines | Subject pops, lines draw one at a time | Explaining parts of an object | built |
| **Quote card** | Paper, giant serif quote mark, Moss accent word | Words rise one by one, rule draws | Quotes in Tech Talks and shorts | built |
| **Word chips** | Rounded buttons, dark / lime / outlined | Picker scroll | Lists of three | built |
| **Wipe transition** | Lime and forest bars with the mark flash | 0.35 s in, hold, out | Topic change | built |
| **Weekly intro** | Deep surface, episode pill, headline, five numbered stories | Pill pops, lines rise, rows draw | Episode opener | built |
| **Story title** | Giant lime story number, category pill, headline, progress bar | Number slides up, bar fills | Starts every weekly story | built |
| **Section divider** | Full lime panel with the section word in Deep | Wipe in 0.35 s, hold, wipe out | Between weekly sections | built |
| **Chapter heading** | Paper, “Chapter 2” in serif, big serif title, progress dots | Rule draws, title lines fade up | Tech Talks chapters | built |
| **End card** | Mark in a ring, wordmark, tagline, Follow / Share / Save | Mark pops, buttons stagger | Every close | built |
| **Newspaper highlight** | Page with masthead, highlighter sweeps | Page tilts in, highlighter sweeps | News stories on a print source | built |
| **Diagram kit** | Boxes, arrows and nodes on Paper, lime or Moss highlights | Nodes pop, arrows draw | Tech Talks explanation | **to build** |
| **Timeline strip** | Horizontal dated line with nodes | Line draws, nodes pop | History and roadmaps | **to build** |
| **Versus panel** | Two columns, two photos, VS badge | Split reveal | Comparisons | partly built (photo versus template) |
| **Hero-object set** | Object on Paper, Deep or a wall with a spotlight | Slow camera push, shadow | Product and device stories | **to build in Fusion (3D)** |
| **Paper-slide transition** | Paper panel slides across with soft shadow | 0.5 s | Tech Talks chapter change | **to build** |

---
## 6. FORMAT SPECS AT A GLANCE
| Format | Canvas | Frame rate | Length | Surface | Cut rate |
|---|---|---|---|---|---|
| Short | 1080 × 1920 | 30 | 45 to 60 s | Deep, Signal accents | about 1.2 s average |
| Weekly | 1920 × 1080 | 30 | 8 to 12 min | Deep, Signal dividers | stories as shorts; 3 to 4 s scenic holds between |
| Tech Talks | 1920 × 1080 | 30 | 8 to 20 min | Paper | 3 to 6 s holds, camera moves |

---
## 7. USING WHAT IS ALREADY BUILT IN DAVINCI RESOLVE
The Tech Unwind Editor exports assets that drop straight into Resolve.
1. Create a project with timeline **1080 × 1920 @ 30** (shorts) or **1920 × 1080 @ 30** (long-form), colour science **DaVinci YRGB**, timeline colour space **Rec.709 Gamma 2.4**.
2. In the editor, set the canvas to match. For overlays (lower third, source label, logo tag, callouts) set **Canvas background: Transparent**, add only the overlay clips, and export **PNG sequence (ZIP)**. Unzip and import as an **image sequence**; place it on video track 2 or above. Alpha is preserved.
3. For full-frame graphics (hook, big stat, chapter, divider, end card) export **MP4 (H.264)**. The MP4 is constant frame rate and imports cleanly. Resolve Free on Linux cannot decode H.264: use the PNG sequence there.
4. The mixed **audio WAV** is saved as a separate file; place it on an audio track and align it to the start.
5. Export at **4K (2×)** for graphics you will scale or reframe, and at 1× for everything else.
Organise the Media Pool: `TU / Graphics / Short`, `TU / Graphics / Weekly`, `TU / Graphics / Talks`, `TU / Audio`, `TU / Footage`. File names: `TU_Short_Hook_v01`, `TU_Weekly_StoryTitle_03of08_v01`.

---
## 8. FUSION BUILD GUIDE (to make the library native and reusable)
**Goal:** every element becomes a **Fusion macro** published as a **Title** (Edit page) so an editor only types text and picks colours.

**Setup once**
- Fonts: install Archivo (use the static **Expanded Black** instance if present in the package, otherwise the variable font) and Newsreader (Regular, Medium, Italic). *Unverified:* the exact static file names in the Google Fonts download. Text+ cannot adjust a variable font's width axis, so use a static instance.
- Colour: create a **Power Bin** with eight flat Background nodes named TU_Deep, TU_Forest, TU_Moss, TU_Green, TU_Lime, TU_Mint, TU_Paper, TU_Ink using the float values in section 2.2.
- Easing: in the Spline editor, save these as presets. *Ease-out cubic* is approximately a bezier with the first handle near 22% time and 61% value and the second near 36% time and 100% value (treat these as a starting point and match by eye). *Ease-in-out cubic* = handles at 33% and 67% time. *Back overshoot* = key at 65% time with value 107%, final key at 100% with value 100%.
- Grain: one **Film Grain** node at about 4% strength, saved as a small macro you drop above every graphic.

**Recipes**
- **Lower third.** Rectangle mask (rounded) for the bar, animated width 0 to bar width over 0.6 s (ease-out); a Background (Lime) clipped to a rounded rectangle for the tile, X-translated from off-screen; two Text+ nodes (name Archivo Expanded Black 44 px, role Archivo 700 27 px); Merge; publish Name, Role, tile colour, bar colour. Exit by reversing the keys (copy keys, **Reverse** in the Spline editor).
- **Story captions.** One Text+ with **Write On** is too rigid for re-centring. Instead use **Text+ with Follower > Character** or build the phrase as separate Text+ words using the **Duplicate** tool with 0.12 s offsets. Fade each word 0 to 100% over 0.2 s, scale 107% to 100%, blur 7 px to 0. For dimmed history, give older words a 40% blend by expression on the word index.
- **Hook / story title.** Text+ with **Follower** (Write On style), line-by-line using a **Text+ Transform** with a **Mask** below the baseline to create the rise-from-below reveal.
- **Big stat.** Add a published **Number** control, keyframe it from 0 to the target value (ease-out, about 2 s), and bind the Text+ *Styled Text* to it with an expression. Fusion expressions are Lua; I have not tested the exact expression in your build, so verify the syntax there.
- **Section divider / wipe.** Rectangle mask on a Lime Background, animated X from the left edge past the right edge with ease-in-out over 0.35 s; hold; reverse.
- **Callouts.** Polyline masks for leader lines with **Stroke > Write On**, small circle at the target, Text+ in a rounded Rectangle for the tag.
- **Hero-object set (3D).** Image Plane 3D for the cut-out on a Backdrop plane, a Spot Light with soft shadows, camera with a slow Z push (4 to 6% over the shot), Depth of Field at low strength.

**Publishing**
Right-click the macro, **Create Macro**, choose published controls only (text, colours, durations), save into `Templates/Edit/Titles/TechUnwind/`. Duplicate for each format at its own resolution.

---
## 9. PRODUCTION WORKFLOW AND CHECKLIST
**Per short:** script → pick 6 to 10 stills or clips → build in the editor's story builder or in Resolve → add evidence elements → source labels → end card → audio mix → export check.

**Quality check before publishing**
- Hook visible in the first second; text readable at phone size.
- No text in the top 250 px or bottom 420 px.
- Every factual number has a source label.
- Lime appears only as an accent, and only once per frame except in lists.
- Audio at the target loudness with a true peak of −1 dBTP or lower.
- Captions match the voice word for word; accent words reflect the key claim.
- Corner logo tag present throughout.

---
## 10. WHAT IS BUILT, WHAT IS NEXT
**Built and published now:** the Tech Unwind Editor with all “built” elements above, the story builder (script plus photos into a captioned edit), PNG, MP4 and WAV exports up to 4K, and the Motion Studio.
**Next (in order):** (1) diagram kit and timeline strip; (2) paper-slide transition; (3) native Fusion macros for the eight most-used elements (lower third, source label, big stat, divider, story title, chapter heading, callouts, end card); (4) a sound kit; (5) a hero-object 3D set; (6) a locked Reels and Shorts safe-zone template checked against the platforms' current overlays.
