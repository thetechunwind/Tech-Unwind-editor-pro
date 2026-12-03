#!/usr/bin/env python3
"""
Patch script: adds the Crumpled Paper Ball → Uncrumple → Reveal Image animation
to Tech Unwind – Editor (3).html

Inserts:
  A) Crumple IIFE with TPL.crumple, SC.crumple, ORD.push('crumple') after the unfold IIFE
  B) Inspector controls for crumple after the unfold controls block
  C) Convert button on image clips after the unfold convert button
  D) Click handler for btn-convert-crumple after the unfold click handler
  E) Speed change handler extended to cover crumple alongside unfold
"""
import sys, os

HTML_PATH = os.path.join(os.path.dirname(__file__), '..', 'Tech Unwind – Editor (3).html')

with open(HTML_PATH, 'r', encoding='utf-8') as f:
    src = f.read()

# ═══════════════════════════════════════════════════════════════════
# A) CRUMPLE IIFE — insert AFTER the unfold IIFE closing })();
# ═══════════════════════════════════════════════════════════════════
CRUMPLE_IIFE = r"""
/* ═══════════ Crumpled Paper Ball → Uncrumple → Reveal ═══════════ */
(function(){

/* -- hash noise helpers -- */
function hN(a,b){return((Math.sin(a*127.1+b*311.7)*43758.5453)%1+1)%1}
function hN3(a,b,s){return((Math.sin(a*127.1+b*311.7+s*173.3)*43758.5453)%1+1)%1}
function lerp(a,b,t){return a+(b-a)*t}
function clamp01(v){return v<0?0:v>1?1:v}

/* spring-damped ease: overshoots slightly then settles */
function easeSpring(t){
  if(t<=0) return 0;
  if(t>=1) return 1;
  var p=0.35, s=p/4;
  return 1-Math.pow(2,-10*t)*Math.sin((t-s)*(2*Math.PI)/p);
}

/* smooth-step helper */
function smoothstep(e0,e1,v){var t=clamp01((v-e0)/(e1-e0));return t*t*(3-2*t)}

/* -- mesh grid for crumple deformation -- */
var GRID_X = 12, GRID_Y = 12;

/* Generate crumpled positions for a grid point (compressed toward centre + noise) */
function crumplePt(gx, gy, seed){
  /* Centre of frame */
  var cx = 0.5, cy = 0.5;
  /* Crumpled ball radius (~12-15% of frame, matching reference) */
  var radius = 0.08 + hN3(gx, gy, seed+7) * 0.06;
  /* Angle based on grid position with noise */
  var angle = Math.atan2(gy/GRID_Y - 0.5, gx/GRID_X - 0.5) + (hN3(gx,gy,seed)-0.5)*2.5;
  /* Distance from centre: points closer to centre are tighter in ball */
  var dist = radius * (0.3 + hN3(gx,gy,seed+3)*0.7);
  return {
    x: cx + Math.cos(angle) * dist,
    y: cy + Math.sin(angle) * dist
  };
}

/* Flat (home) position for grid point */
function flatPt(gx, gy, imgX, imgY, imgW, imgH){
  return {
    x: imgX + (gx/GRID_X) * imgW,
    y: imgY + (gy/GRID_Y) * imgH
  };
}

/* Render the mesh-warped image */
function renderMesh(ctx, img, progress, W, H, seed, wrinkleAmt){
  if(!img) return;
  var iw = img.naturalWidth || img.width;
  var ih = img.naturalHeight || img.height;
  if(!iw||!ih) return;

  /* Calculate image destination rectangle (cover the canvas) */
  var scale = Math.max(W/iw, H/ih);
  var dw = iw * scale, dh = ih * scale;
  var dx = (W - dw)/2, dy = (H - dh)/2;

  /* Normalise positions to canvas coordinates */
  var imgX = dx/W, imgY = dy/H, imgW = dw/W, imgH = dh/H;

  /* Build grid of interpolated positions */
  var pts = [];
  for(var gy=0; gy<=GRID_Y; gy++){
    var row = [];
    for(var gx=0; gx<=GRID_X; gx++){
      var flat = flatPt(gx, gy, imgX, imgY, imgW, imgH);
      var crumpled = crumplePt(gx, gy, seed);
      /* Ease: use spring for organic feel */
      var t = easeSpring(progress);
      /* Add extra jitter during mid-transition for organic feel */
      var midJitter = Math.sin(progress * Math.PI) * (1-progress) * 0.015;
      var jx = (hN3(gx,gy,seed+99)-0.5) * midJitter;
      var jy = (hN3(gx,gy,seed+88)-0.5) * midJitter;
      row.push({
        x: (lerp(crumpled.x, flat.x, t) + jx) * W,
        y: (lerp(crumpled.y, flat.y, t) + jy) * H
      });
    }
    pts.push(row);
  }

  /* Draw each grid cell as a textured quad (using two triangles) */
  ctx.save();
  for(var gy=0; gy<GRID_Y; gy++){
    for(var gx=0; gx<GRID_X; gx++){
      var tl = pts[gy][gx], tr = pts[gy][gx+1];
      var bl = pts[gy+1][gx], br = pts[gy+1][gx+1];
      /* Source coordinates in image */
      var sx = (gx/GRID_X)*iw, sy = (gy/GRID_Y)*ih;
      var sw = iw/GRID_X, sh = ih/GRID_Y;

      /* Draw using clipping + transform for each cell */
      ctx.save();
      ctx.beginPath();
      ctx.moveTo(tl.x, tl.y);
      ctx.lineTo(tr.x, tr.y);
      ctx.lineTo(br.x, br.y);
      ctx.lineTo(bl.x, bl.y);
      ctx.closePath();
      ctx.clip();

      /* Affine transform mapping source rect to destination quad (approximation using top-left triangle) */
      var dxTL = tr.x - tl.x, dyTL = tr.y - tl.y;
      var dxBL = bl.x - tl.x, dyBL = bl.y - tl.y;
      var cellW = sw, cellH = sh;
      /* Transform: maps (sx,sy)→tl, (sx+sw,sy)→tr, (sx,sy+sh)→bl */
      ctx.setTransform(
        dxTL/cellW, dyTL/cellW,
        dxBL/cellH, dyBL/cellH,
        tl.x - (dxTL/cellW)*sx - (dxBL/cellH)*sy,
        tl.y - (dyTL/cellW)*sx - (dyBL/cellH)*sy
      );
      ctx.drawImage(img, 0, 0, iw, ih, 0, 0, iw, ih);
      ctx.restore();
    }
  }
  ctx.restore();

  /* Draw wrinkle/crease shadows over the image */
  if(wrinkleAmt > 0 && progress < 0.95){
    var wrinkleOpacity = (1 - progress) * wrinkleAmt * 0.6;
    ctx.save();
    ctx.globalAlpha = wrinkleOpacity;
    var nCreases = 18;
    for(var i=0; i<nCreases; i++){
      var cx1 = hN3(i,0,seed+200) * W;
      var cy1 = hN3(i,1,seed+200) * H;
      var cx2 = hN3(i,2,seed+200) * W;
      var cy2 = hN3(i,3,seed+200) * H;
      /* Dark crease line */
      ctx.beginPath();
      ctx.moveTo(cx1, cy1);
      var cpx = hN3(i,4,seed+200) * W;
      var cpy = hN3(i,5,seed+200) * H;
      ctx.quadraticCurveTo(cpx, cpy, cx2, cy2);
      ctx.strokeStyle = 'rgba(0,0,0,0.4)';
      ctx.lineWidth = (1.5 + hN(i,seed)*2) * (1-progress);
      ctx.stroke();
      /* Light highlight next to it */
      ctx.beginPath();
      ctx.moveTo(cx1+1, cy1+1);
      ctx.quadraticCurveTo(cpx+1, cpy+1, cx2+1, cy2+1);
      ctx.strokeStyle = 'rgba(255,255,255,0.15)';
      ctx.lineWidth = (0.8 + hN(i,seed)*1) * (1-progress);
      ctx.stroke();
    }
    ctx.restore();
  }
}

/* Draw elliptical drop shadow under the paper ball/sheet */
function paperShadow(ctx, progress, W, H, shadowAmt){
  if(shadowAmt <= 0) return;
  var t = easeSpring(progress);
  /* Shadow grows from small circle (ball) to wide ellipse (flat sheet) */
  var sw = lerp(W*0.12, W*0.85, t);
  var sh = lerp(H*0.08, H*0.06, t);
  var sy = lerp(H*0.58, H*0.92, t);
  var opacity = shadowAmt * lerp(0.4, 0.15, t);
  ctx.save();
  ctx.globalAlpha = opacity;
  ctx.beginPath();
  ctx.ellipse(W/2, sy, sw/2, sh/2, 0, 0, Math.PI*2);
  ctx.fillStyle = 'rgba(0,0,0,0.6)';
  ctx.fill();
  /* Softer outer shadow */
  ctx.globalAlpha = opacity * 0.4;
  ctx.beginPath();
  ctx.ellipse(W/2, sy, sw/2 + 15, sh/2 + 8, 0, 0, Math.PI*2);
  ctx.fillStyle = 'rgba(0,0,0,0.3)';
  ctx.fill();
  ctx.restore();
}

/* Draw paper clip mask: morphs from irregular blob to rectangle */
function clipPaperShape(ctx, progress, W, H, seed){
  var t = easeSpring(progress);
  var nPts = 32;
  var cx = W/2, cy = H/2;
  /* Target rectangle bounds */
  var rx = W*0.02, ry = H*0.02, rw = W*0.96, rh = H*0.96;
  ctx.beginPath();
  for(var i=0; i<nPts; i++){
    var angle = (i/nPts) * Math.PI * 2;
    /* Blob radius when crumpled */
    var blobR = (W*0.07 + hN3(i,0,seed+500) * W*0.04);
    var blobX = cx + Math.cos(angle) * blobR;
    var blobY = cy + Math.sin(angle) * blobR;
    /* Rectangle point (ray from centre to rectangle edge) */
    var cosA = Math.cos(angle), sinA = Math.sin(angle);
    var rectR = Math.min(
      Math.abs((cosA !== 0) ? ((cosA > 0 ? rx+rw-cx : rx-cx)/cosA) : 1e9),
      Math.abs((sinA !== 0) ? ((sinA > 0 ? ry+rh-cy : ry-cy)/sinA) : 1e9)
    );
    var rectX = cx + cosA * rectR;
    var rectY = cy + sinA * rectR;
    var px = lerp(blobX, rectX, t);
    var py = lerp(blobY, rectY, t);
    if(i===0) ctx.moveTo(px, py);
    else ctx.lineTo(px, py);
  }
  ctx.closePath();
  ctx.clip();
}

/* Background renderer */
function drawBg(ctx, bgType, W, H, u){
  if(bgType==='clear') return; /* transparent overlay */
  if(bgType==='clean'){
    /* Dark studio background */
    var g = ctx.createRadialGradient(W/2, H/2, 0, W/2, H/2, W*0.7);
    g.addColorStop(0, '#1a1a1a');
    g.addColorStop(1, '#0a0a0a');
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, W, H);
  } else {
    /* Brand background (dark green gradient) */
    var g = ctx.createRadialGradient(W/2, H*0.4, 0, W/2, H*0.5, W*0.75);
    g.addColorStop(0, '#1a2e1a');
    g.addColorStop(0.5, '#0f1f0f');
    g.addColorStop(1, '#080e08');
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, W, H);
  }
}

/* Generate a placeholder poster if no image is uploaded */
function drawPlaceholder(ctx, W, H, u){
  ctx.save();
  ctx.fillStyle = '#1a1a1a';
  ctx.fillRect(W*0.1, H*0.1, W*0.8, H*0.8);
  ctx.fillStyle = 'rgba(200,242,58,0.3)';
  ctx.font = (20*u)+'px sans-serif';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillText('Upload an image to reveal', W/2, H/2 - 12*u);
  ctx.fillText('📄 ➜ 📜 ➜ 🖼️', W/2, H/2 + 20*u);
  ctx.restore();
}

/* ---- Template definition ---- */
TPL.crumple = {
  n: 'Crumpled paper image reveal',
  dur: 5.0,
  f: 'photo',
  bg: 'clear',
  s: { speed:'normal', wrinkle:70, shadow:60, paperBg:'brand' },
  d: 'Upload a photo and watch it uncrumple from a wadded paper ball into a flat image.',
  cl: {}
};

/* ---- Render function ---- */
SC.crumple = function(t, D){
  var progress = clamp01(t / D);
  var p = P;
  var imgEl = p.img || null;
  var wrinkle = (p.wrinkle !== undefined ? p.wrinkle : 70) / 100;
  var shadow = (p.shadow !== undefined ? p.shadow : 60) / 100;
  var bgType = p.paperBg || 'brand';
  var seed = 42;

  /* Background */
  drawBg(x, bgType, W, H, u);

  /* Drop shadow */
  paperShadow(x, progress, W, H, shadow);

  /* Clip to paper shape (blob→rectangle morph) */
  x.save();
  clipPaperShape(x, progress, W, H, seed);

  /* Render mesh-deformed image or placeholder */
  if(imgEl){
    renderMesh(x, imgEl, progress, W, H, seed, wrinkle);
  } else {
    drawPlaceholder(x, W, H, u);
  }

  x.restore();

  /* During early phase (ball), draw a subtle paper texture overlay */
  if(progress < 0.4){
    var ballOpacity = (1 - progress/0.4) * 0.35;
    x.save();
    x.globalAlpha = ballOpacity;
    clipPaperShape(x, progress, W, H, seed);
    /* Light beige overlay to simulate paper colour */
    x.fillStyle = '#f5f0e8';
    x.fillRect(0, 0, W, H);
    x.restore();
  }
};

ORD.push('crumple');

})();
"""

# Find the unfold IIFE closing and insert after it
UNFOLD_IIFE_END = "ORD.push('unfold');\n\n})();\n"
if UNFOLD_IIFE_END not in src:
    # Try with \r\n
    UNFOLD_IIFE_END = "ORD.push('unfold');\r\n\r\n})();\r\n"
if UNFOLD_IIFE_END not in src:
    print("ERROR: Could not find unfold IIFE closing marker")
    sys.exit(1)

src = src.replace(UNFOLD_IIFE_END, UNFOLD_IIFE_END + CRUMPLE_IIFE, 1)
print("✅ A) Inserted crumple IIFE after unfold IIFE")

# ═══════════════════════════════════════════════════════════════════
# B) INSPECTOR CONTROLS — insert after the unfold controls block closing `}`
# ═══════════════════════════════════════════════════════════════════
# The unfold controls end with a closing `}` on line 1439 (after shadow slider)
# followed by `if(F2('preset'))` on line 1440

UNFOLD_CONTROLS_END = "h+='<label>Drop shadow intensity ('+(c.P.shadow||75)+'%)<input type=\"range\" data-a=\"P.shadow\" data-n=\"1\" min=\"0\" max=\"100\" value=\"'+(c.P.shadow||75)+'\"></label>';\n}"
if UNFOLD_CONTROLS_END not in src:
    UNFOLD_CONTROLS_END = "h+='<label>Drop shadow intensity ('+(c.P.shadow||75)+'%)<input type=\"range\" data-a=\"P.shadow\" data-n=\"1\" min=\"0\" max=\"100\" value=\"'+(c.P.shadow||75)+'\"></label>';\r\n}"

CRUMPLE_CONTROLS = """
if(c.P.tpl==='crumple'){
  h+='<label>Animation pace<select data-a="P.speed"><option value="normal"'+(c.P.speed==='normal'?' selected':'')+'>Normal (5.0s)</option><option value="cinematic"'+(c.P.speed==='cinematic'?' selected':'')+'>Cinematic (Slow 7.0s)</option><option value="snappy"'+(c.P.speed==='snappy'?' selected':'')+'>Snappy (Fast 3.5s)</option></select></label>';
  h+='<label>Wrinkle intensity ('+(c.P.wrinkle!==undefined?c.P.wrinkle:70)+'%)<input type="range" data-a="P.wrinkle" data-n="1" min="0" max="100" value="'+(c.P.wrinkle!==undefined?c.P.wrinkle:70)+'"></label>';
  h+='<label>Drop shadow ('+(c.P.shadow!==undefined?c.P.shadow:60)+'%)<input type="range" data-a="P.shadow" data-n="1" min="0" max="100" value="'+(c.P.shadow!==undefined?c.P.shadow:60)+'"></label>';
  h+='<label>Background<select data-a="P.paperBg"><option value="brand"'+(c.P.paperBg==='brand'?' selected':'')+'>Tech Unwind Brand</option><option value="clean"'+(c.P.paperBg==='clean'?' selected':'')+'>Studio Dark</option><option value="clear"'+(c.P.paperBg==='clear'?' selected':'')+'>Transparent (Overlay)</option></select></label>';
}"""

if UNFOLD_CONTROLS_END in src:
    src = src.replace(UNFOLD_CONTROLS_END, UNFOLD_CONTROLS_END + CRUMPLE_CONTROLS, 1)
    print("✅ B) Inserted crumple inspector controls")
else:
    print("⚠️ B) Could not find unfold controls end marker — trying alternate approach")
    # Fallback: search for the closing brace of the unfold block before `if(F2('preset'))`
    alt_marker = "}\nif(F2('preset'))"
    if alt_marker not in src:
        alt_marker = "}\r\nif(F2('preset'))"
    if alt_marker in src:
        src = src.replace(alt_marker, "}" + CRUMPLE_CONTROLS + "\nif(F2('preset'))", 1)
        print("✅ B) Inserted crumple inspector controls (alt method)")
    else:
        print("ERROR: Could not find insertion point for crumple inspector controls")
        sys.exit(1)

# ═══════════════════════════════════════════════════════════════════
# C) CONVERT BUTTON — add crumple convert button after the unfold convert button
# ═══════════════════════════════════════════════════════════════════
UNFOLD_BTN = "Convert to Folded Paper Unfold</button></div>'"
CRUMPLE_BTN_HTML = """;if(c.kind==='image')h+='<div style="margin-top:8px"><button type="button" id="btn-convert-crumple" class="hdr-btn" style="width:100%;background:rgba(200,242,58,0.15);border:1px solid var(--lime);color:var(--lime);font-weight:700;padding:8px 10px;border-radius:6px;cursor:pointer;display:flex;align-items:center;justify-content:center;gap:6px" title="Convert this photo into a crumpled paper ball reveal animation"><span>📄</span> Convert to Crumpled Paper Reveal</button></div>'"""

if UNFOLD_BTN in src:
    src = src.replace(UNFOLD_BTN, UNFOLD_BTN + CRUMPLE_BTN_HTML, 1)
    print("✅ C) Inserted crumple convert button")
else:
    print("ERROR: Could not find unfold convert button marker")
    sys.exit(1)

# ═══════════════════════════════════════════════════════════════════
# D) CLICK HANDLER — add crumple convert handler after unfold click handler
# ═══════════════════════════════════════════════════════════════════
UNFOLD_CLICK = "say('Converted photo to Folded Paper Unfold reveal animation!');return;}}"
CRUMPLE_CLICK = """
if(b.id==='btn-convert-crumple'){if(c.kind==='image'&&c.el){var imgEl2=c.el;c.kind='anim';c.name='Crumpled: '+c.name;c.P=newP('crumple');c.P.img=imgEl2;c.dur=Math.max(c.dur,5.0);DIRTY=true;layout();renderProps();say('Converted photo to Crumpled Paper Reveal animation!');return;}}"""

if UNFOLD_CLICK in src:
    src = src.replace(UNFOLD_CLICK, UNFOLD_CLICK + CRUMPLE_CLICK, 1)
    print("✅ D) Inserted crumple click handler")
else:
    print("ERROR: Could not find unfold click handler marker")
    sys.exit(1)

# ═══════════════════════════════════════════════════════════════════
# E) CHANGE HANDLER — extend speed handling to also cover crumple
# ═══════════════════════════════════════════════════════════════════
OLD_SPEED = "c.P.tpl==='unfold'){if(t.value==='cinematic')c.dur=Math.max(c.dur,6.0);else if(t.value==='snappy')c.dur=3.2;else if(t.value==='normal')c.dur=4.8;layout();renderProps();}"
NEW_SPEED = "(c.P.tpl==='unfold'||c.P.tpl==='crumple'){if(c.P.tpl==='unfold'){if(t.value==='cinematic')c.dur=Math.max(c.dur,6.0);else if(t.value==='snappy')c.dur=3.2;else if(t.value==='normal')c.dur=4.8;}else{if(t.value==='cinematic')c.dur=Math.max(c.dur,7.0);else if(t.value==='snappy')c.dur=3.5;else if(t.value==='normal')c.dur=5.0;}layout();renderProps();}"

if OLD_SPEED in src:
    src = src.replace(OLD_SPEED, NEW_SPEED, 1)
    print("✅ E) Extended speed change handler for crumple")
else:
    print("ERROR: Could not find speed change handler marker")
    sys.exit(1)

# ═══════════════════════════════════════════════════════════════════
# Write the patched file
# ═══════════════════════════════════════════════════════════════════
with open(HTML_PATH, 'w', encoding='utf-8') as f:
    f.write(src)

print("\n✅ All patches applied successfully!")
print(f"File written: {HTML_PATH}")

