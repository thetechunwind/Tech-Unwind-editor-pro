#!/usr/bin/env python3
"""
Master patch: applies all 5 feature requests in one pass.

1. Remove NVIDIA auto-load on startup (editor opens blank)
2. Transitions system (fade, wipe, dissolve, zoom, slide)
3. Page-Turn animation
4. Newspaper headline improvements (custom image, editable body text)
5. Effect Layers (opacity, blur, brightness, contrast, hue-rotate per clip)
"""
import re, os, sys

HTML_PATH = os.path.join(os.path.dirname(__file__), '..', 'Tech Unwind – Editor (3).html')
with open(HTML_PATH, 'r', encoding='utf-8') as f:
    src = f.read()
orig_len = len(src)

errors = []

def patch(description, old, new, count=1):
    global src
    n = src.count(old)
    if n == 0:
        errors.append(f'  NOT FOUND: {description}')
        return False
    src = src.replace(old, new, count)
    print(f'  ✅ {description}  ({n}x)')
    return True

# ═══════════════════════════════════════════════════════════════════
# 1. REMOVE NVIDIA AUTO-LOAD
#    Line: setTimeout(function(){ if(!PRJ.clips.length) loadNvidiaProject40(); }, 150);
# ═══════════════════════════════════════════════════════════════════
print('\n── 1. Remove NVIDIA auto-load ──')
patch(
    'Remove auto-load on startup',
    "setTimeout(function(){ if(!PRJ.clips.length) loadNvidiaProject40(); }, 150);",
    "/* Editor opens blank — use ⚡ Nvidia 40s Story button to load demo */"
)

# ═══════════════════════════════════════════════════════════════════
# 2. TRANSITIONS — full system
#    A) Update TPL.trans definition with styles/params
#    B) Add SC.trans render function (after the SC object, as an IIFE)
#    C) Add inspector controls for transition clips
#    D) Add "Add Transition" button in the toolbar
# ═══════════════════════════════════════════════════════════════════
print('\n── 2. Transitions system ──')

# A) Enhance the TPL.trans definition (currently just a placeholder)
patch(
    'Enhance TPL.trans definition',
    "trans:{n:'Wipe transition',dur:1.6,f:'',bg:'clear',s:{}}",
    "trans:{n:'Scene transition',dur:1.2,f:'',bg:'clear',s:{style:'fade',dir:'center',color:'#000000',easing:'smooth'}}"
)

# B) Add full SC.trans IIFE after the last existing animation IIFE
#    Insert BEFORE the /* ---- start ---- */ comment
TRANS_IIFE = r"""
/* ═══════════════ Transitions Render System ═══════════════ */
(function(){
  /* Easing helpers */
  function easeInOut(t){ return t<0.5 ? 2*t*t : -1+(4-2*t)*t; }
  function easeIn(t){ return t*t; }
  function easeOut(t){ return t*(2-t); }

  function getEase(name, t){
    if(name==='ease-in') return easeIn(t);
    if(name==='ease-out') return easeOut(t);
    return easeInOut(t);  /* smooth default */
  }

  SC.trans = function(t, D){
    var p = t/D;  /* 0→1 */
    var style = P.style || 'fade';
    var dir   = P.dir   || 'center';
    var col   = P.color || '#000000';
    var ease  = getEase(P.easing || 'smooth', p);

    x.save();

    if(style === 'fade'){
      /* Pure crossfade — fade to/from black (or chosen color) */
      var alpha = p < 0.5 ? p*2 : (1-p)*2;
      x.globalAlpha = alpha;
      x.fillStyle = col;
      x.fillRect(0,0,W,H);

    } else if(style === 'wipe'){
      /* Hard wipe — a colored bar sweeps across */
      var barW = ease * W * 2;
      var offsetX = (dir === 'right' ? -W : (dir === 'center' ? -(W/2) : 0));
      x.fillStyle = col;
      x.fillRect(offsetX + (dir==='left'?W-barW:0), 0, Math.min(barW, W), H);

    } else if(style === 'dissolve'){
      /* Pixel dissolve — random block reveal */
      var bsize = Math.max(4, Math.round(16*(1-ease)));
      x.fillStyle = col;
      for(var by=0; by<H; by+=bsize){
        for(var bx=0; bx<W; bx+=bsize){
          var seed = (bx/bsize * 1.3 + by/bsize * 7.9 + 0.001);
          var thresh = ((Math.sin(seed)*43758.5453)%1+1)%1;
          if(thresh > ease) x.fillRect(bx,by,bsize,bsize);
        }
      }

    } else if(style === 'zoom'){
      /* Zoom out/in with color background */
      var sc = p < 0.5 ? (1 - ease*0.4) : (0.6 + ease*0.4);
      x.fillStyle = col;
      x.fillRect(0,0,W,H);
      /* Show a scaled-down frame hint (just the bg color for now) */
      var alpha2 = p < 0.5 ? (1-p*2)*0.6 : 0;
      x.globalAlpha = alpha2;
      x.fillStyle = col;
      x.fillRect(W/2*(1-sc), H/2*(1-sc), W*sc, H*sc);

    } else if(style === 'slide'){
      /* Color panel slides in from the chosen direction */
      var dist = ease * W;
      var distH = ease * H;
      x.fillStyle = col;
      if(dir === 'left')  x.fillRect(W-dist, 0, dist, H);
      else if(dir === 'right') x.fillRect(0, 0, dist, H);
      else if(dir === 'up')   x.fillRect(0, H-distH, W, distH);
      else if(dir === 'down') x.fillRect(0, 0, W, distH);
      else                    x.fillRect(0, 0, W*ease, H);  /* default: left */

    } else if(style === 'flash'){
      /* White/color flash */
      var alpha3 = p < 0.5 ? ease : (1-ease);
      x.globalAlpha = Math.pow(alpha3, 0.4);
      x.fillStyle = col;
      x.fillRect(0,0,W,H);

    } else if(style === 'circle'){
      /* Iris/circle wipe — expands from centre or contracts */
      var maxR = Math.sqrt(W*W + H*H)/2;
      var r = ease * maxR;
      x.fillStyle = col;
      x.fillRect(0,0,W,H);
      x.save();
      x.globalCompositeOperation = 'destination-out';
      x.beginPath();
      x.arc(W/2, H/2, r, 0, Math.PI*2);
      x.fill();
      x.restore();
    }

    x.restore();
  };

  ORD.push('trans');
})();
"""

TRANS_INSERT_BEFORE = "/* ---- start ---- */"
if TRANS_INSERT_BEFORE in src:
    src = src.replace(TRANS_INSERT_BEFORE, TRANS_IIFE + TRANS_INSERT_BEFORE, 1)
    print('  ✅ SC.trans IIFE inserted')
else:
    errors.append('  NOT FOUND: SC.trans insertion point')

# C) Add inspector controls for the transition clip
#    Insert after the crumple inspector block closing `}`
TRANS_INSPECTOR = """
if(c.P.tpl==='trans'){
  h+='<label>Transition style<select data-a="P.style"><option value="fade"'+(c.P.style==='fade'?' selected':'')+'>Fade (to colour)</option><option value="wipe"'+(c.P.style==='wipe'?' selected':'')+'>Wipe</option><option value="dissolve"'+(c.P.style==='dissolve'?' selected':'')+'>Dissolve (pixel)</option><option value="slide"'+(c.P.style==='slide'?' selected':'')+'>Slide</option><option value="flash"'+(c.P.style==='flash'?' selected':'')+'>Flash</option><option value="circle"'+(c.P.style==='circle'?' selected':'')+'>Circle iris</option><option value="zoom"'+(c.P.style==='zoom'?' selected':'')+'>Zoom</option></select></label>';
  h+='<label>Direction / origin<select data-a="P.dir"><option value="center"'+(c.P.dir==='center'?' selected':'')+'>Centre</option><option value="left"'+(c.P.dir==='left'?' selected':'')+'>Left</option><option value="right"'+(c.P.dir==='right'?' selected':'')+'>Right</option><option value="up"'+(c.P.dir==='up'?' selected':'')+'>Up</option><option value="down"'+(c.P.dir==='down'?' selected':'')+'>Down</option></select></label>';
  h+='<label>Transition colour<input type="color" data-a="P.color" value="'+(c.P.color||'#000000')+'"></label>';
  h+='<label>Easing<select data-a="P.easing"><option value="smooth"'+(c.P.easing==='smooth'?' selected':'')+'>Smooth (ease-in-out)</option><option value="ease-in"'+(c.P.easing==='ease-in'?' selected':'')+'>Ease in</option><option value="ease-out"'+(c.P.easing==='ease-out'?' selected':'')+'>Ease out</option></select></label>';
}"""

# Insert after the crumple inspector block
CRUMPLE_INSPECTOR_END = "h+='<label>Background<select data-a=\"P.paperBg\">"
if CRUMPLE_INSPECTOR_END in src:
    # Find the closing } of the crumple block
    idx = src.find(CRUMPLE_INSPECTOR_END)
    close_idx = src.find('\n}', idx)
    if close_idx > 0:
        src = src[:close_idx+2] + TRANS_INSPECTOR + src[close_idx+2:]
        print('  ✅ Transition inspector controls inserted')
    else:
        errors.append('  NOT FOUND: crumple inspector closing brace')
else:
    errors.append('  NOT FOUND: crumple inspector anchor for trans controls')

# ═══════════════════════════════════════════════════════════════════
# 3. PAGE-TURN ANIMATION
# ═══════════════════════════════════════════════════════════════════
print('\n── 3. Page-Turn animation ──')

PAGE_TURN_TPL = "pageturn:{n:'Page turn reveal',dur:5.0,f:'photo',bg:'brand',s:{speed:'normal',direction:'right',shadow:80,paperColor:'cream'}},"

# Insert into TPL object — right after trans definition
patch(
    'Add TPL.pageturn definition',
    "trans:{n:'Scene transition'",
    "pageturn:{n:'Page turn reveal',dur:5.0,f:'photo',bg:'brand',s:{speed:'normal',direction:'right',shadow:80,paperColor:'cream'}},\ntrans:{n:'Scene transition'"
)

PAGE_TURN_IIFE = r"""
/* ═══════════════ Page-Turn Reveal Animation ═══════════════ */
(function(){
  function easeInOut(t){ return t<0.5?2*t*t:-1+(4-2*t)*t; }
  function clamp01(v){ return v<0?0:v>1?1:v; }

  /* Get paper colour as RGBA string */
  function paperCol(name){
    var cols={cream:'#F5EDD6',white:'#FAFAFA',kraft:'#C8A97A',dark:'#2A2520'};
    return cols[name]||cols.cream;
  }

  TPL.pageturn = {
    n:'Page turn reveal',dur:5.0,f:'photo',bg:'brand',
    s:{speed:'normal',direction:'right',shadow:80,paperColor:'cream'}
  };

  SC.pageturn = function(t, D){
    var progress = clamp01(t/D);
    var ease = easeInOut(progress);
    var dir = P.direction || 'right';
    var shadowAmt = (P.shadow !== undefined ? P.shadow : 80) / 100;
    var pCol = paperCol(P.paperColor || 'cream');
    var img = P.img || null;
    var iw = img ? (img.naturalWidth||img.width||100) : 1;
    var ih = img ? (img.naturalHeight||img.height||100) : 1;

    /* Background */
    var bgType = P.bgm || 'brand';
    if(bgType !== 'clear'){
      x.save();
      if(bgType === 'brand'){
        var g=x.createRadialGradient(W/2,H*0.4,0,W/2,H*0.5,W*0.75);
        g.addColorStop(0,'#1A1A1E'); g.addColorStop(1,'#0F0F11');
        x.fillStyle=g;
      } else {
        x.fillStyle='#0A0A0A';
      }
      x.fillRect(0,0,W,H); x.restore();
    }

    /* Determine page fold position */
    var pageW = W * 0.9, pageH = H * 0.88;
    var pageX = (W - pageW)/2, pageY = (H - pageH)/2;

    /* The fold line moves from one edge to the other */
    var foldX, foldDir;
    if(dir === 'right'){
      /* Fold from right: starts folded (narrow), opens to full left page */
      foldX = pageX + pageW * ease;
      foldDir = 1; /* fold face is on the left */
    } else {
      foldX = pageX + pageW * (1 - ease);
      foldDir = -1;
    }

    x.save();

    /* ── Drawn page (back half — already revealed) ── */
    x.save();
    x.beginPath();
    if(dir==='right'){
      x.rect(pageX, pageY, foldX - pageX, pageH);
    } else {
      x.rect(foldX, pageY, pageX+pageW-foldX, pageH);
    }
    x.clip();
    if(img){
      /* Draw the image to cover the page */
      var sc=Math.max(pageW/iw, pageH/ih);
      var dw=iw*sc, dh=ih*sc;
      x.drawImage(img, pageX+(pageW-dw)/2, pageY+(pageH-dh)/2, dw, dh);
    } else {
      x.fillStyle=pCol; x.fillRect(pageX,pageY,pageW,pageH);
      x.fillStyle='rgba(0,0,0,0.08)'; x.fillRect(pageX,pageY,pageW,pageH);
      x.fillStyle='#333'; x.font=(14*u)+'px sans-serif';
      x.textAlign='center'; x.textBaseline='middle';
      x.fillText('Upload an image to reveal', W/2, H/2);
    }
    x.restore();

    /* ── Folding page face (the curl) ── */
    var curlW = Math.max(4, (1 - ease) * pageW * 0.5);
    var curlX = dir==='right' ? foldX - curlW : foldX;

    x.save();
    /* Slight perspective: make top narrower than bottom */
    var skew = curlW * 0.1 * (1-ease);
    x.beginPath();
    x.moveTo(curlX + skew,       pageY);
    x.lineTo(curlX + curlW - skew, pageY);
    x.lineTo(curlX + curlW,     pageY + pageH);
    x.lineTo(curlX,             pageY + pageH);
    x.closePath();
    x.clip();

    /* Paper back colour (lighter/desaturated version of image on back) */
    x.fillStyle = pCol;
    x.fillRect(curlX, pageY, curlW, pageH);

    /* Crease line gradient */
    var crG = x.createLinearGradient(dir==='right'?curlX:curlX+curlW, 0, dir==='right'?curlX+curlW:curlX, 0);
    crG.addColorStop(0,'rgba(0,0,0,0.25)');
    crG.addColorStop(0.3,'rgba(255,255,255,0.08)');
    crG.addColorStop(1,'rgba(0,0,0,0.0)');
    x.fillStyle = crG;
    x.fillRect(curlX, pageY, curlW, pageH);
    x.restore();

    /* ── Drop shadow under curl ── */
    if(shadowAmt > 0){
      var shX = dir==='right' ? foldX - curlW*1.5 : foldX + curlW*0.5;
      x.save();
      x.globalAlpha = shadowAmt * 0.45 * (1-ease);
      x.filter = 'blur('+(12*u)+'px)';
      x.fillStyle = 'rgba(0,0,0,0.9)';
      x.fillRect(shX, pageY+pageH*0.1, curlW*2, pageH*0.85);
      x.restore();
    }

    /* ── Page outline / subtle border ── */
    x.save();
    x.strokeStyle='rgba(0,0,0,0.25)';
    x.lineWidth=1.5*u;
    x.strokeRect(pageX, pageY, pageW, pageH);
    x.restore();

    x.restore();
  };

  ORD.push('pageturn');
})();
"""

# Insert after the crumple IIFE (before the /* ---- start ---- */ section)
if TRANS_INSERT_BEFORE in src:
    src = src.replace(TRANS_INSERT_BEFORE, PAGE_TURN_IIFE + TRANS_INSERT_BEFORE, 1)
    print('  ✅ SC.pageturn IIFE inserted')
else:
    errors.append('  NOT FOUND: pageturn insertion point')

# Page-turn inspector controls — insert after trans inspector
PAGE_TURN_INSPECTOR = """
if(c.P.tpl==='pageturn'){
  h+='<label>Turn direction<select data-a="P.direction"><option value="right"'+(c.P.direction==='right'?' selected':'')+'>Right to left (opens right)</option><option value="left"'+(c.P.direction==='left'?' selected':'')+'>Left to right (opens left)</option></select></label>';
  h+='<label>Speed<select data-a="P.speed"><option value="normal"'+(c.P.speed==='normal'?' selected':'')+'>Normal (5s)</option><option value="slow"'+(c.P.speed==='slow'?' selected':'')+'>Slow (7s)</option><option value="fast"'+(c.P.speed==='fast'?' selected':'')+'>Fast (3s)</option></select></label>';
  h+='<label>Paper colour<select data-a="P.paperColor"><option value="cream"'+(c.P.paperColor==='cream'?' selected':'')+'>Cream</option><option value="white"'+(c.P.paperColor==='white'?' selected':'')+'>White</option><option value="kraft"'+(c.P.paperColor==='kraft'?' selected':'')+'>Kraft / brown</option><option value="dark"'+(c.P.paperColor==='dark'?' selected':'')+'>Dark</option></select></label>';
  h+='<label>Shadow ('+(c.P.shadow!==undefined?c.P.shadow:80)+'%)<input type="range" data-a="P.shadow" data-n="1" min="0" max="100" value="'+(c.P.shadow!==undefined?c.P.shadow:80)+'"></label>';
}"""

# Insert after the trans inspector block
if TRANS_INSPECTOR in src:
    src = src.replace(TRANS_INSPECTOR, TRANS_INSPECTOR + PAGE_TURN_INSPECTOR, 1)
    print('  ✅ Page-turn inspector controls inserted')
else:
    errors.append('  NOT FOUND: page-turn inspector insertion anchor')

# Page-turn speed change handler
OLD_SPEED = "else if(t.dataset.a==='P.speed'&&c.kind==='anim'&&(c.P.tpl==='unfold'||c.P.tpl==='crumple')){"
NEW_SPEED = "else if(t.dataset.a==='P.speed'&&c.kind==='anim'&&(c.P.tpl==='unfold'||c.P.tpl==='crumple'||c.P.tpl==='pageturn')){"
if patch('Extend speed handler for pageturn', OLD_SPEED, NEW_SPEED):
    # Also add pageturn durations in the speed block
    patch(
        'Add pageturn duration cases',
        "else if(t.value==='normal')c.dur=5.0;}layout();renderProps();}",
        "else if(t.value==='normal')c.dur=5.0;}else if(c.P.tpl==='pageturn'){if(t.value==='slow')c.dur=7.0;else if(t.value==='fast')c.dur=3.0;else c.dur=5.0;}layout();renderProps();}"
    )

# Add convert button on image clips for pageturn
patch(
    'Add pageturn convert click handler',
    "say('Converted photo to Crumpled Paper Reveal animation!');return;}}",
    "say('Converted photo to Crumpled Paper Reveal animation!');return;}}\nif(b.id==='btn-convert-pageturn'){if(c.kind==='image'&&c.el){var imgEl3=c.el;c.kind='anim';c.name='PageTurn: '+c.name;c.P=newP('pageturn');c.P.img=imgEl3;c.dur=Math.max(c.dur,5.0);DIRTY=true;layout();renderProps();say('Converted to Page Turn Reveal!');return;}}"
)


# Actually add the button HTML after the crumple button
# Just add the button after crumple div
patch(
    'Add pageturn convert button HTML',
    "Convert to Crumpled Paper Reveal</button></div>'",
    "Convert to Crumpled Paper Reveal</button></div>';if(c.kind==='image')h+='<div style=\"margin-top:8px\"><button type=\"button\" id=\"btn-convert-pageturn\" class=\"hdr-btn\" style=\"width:100%;background:rgba(200,242,58,0.15);border:1px solid var(--lime);color:var(--lime);font-weight:700;padding:8px 10px;border-radius:6px;cursor:pointer;display:flex;align-items:center;justify-content:center;gap:6px\" title=\"Convert to page-turn reveal\"><span>📖</span> Convert to Page Turn Reveal</button></div>'"
)

# ═══════════════════════════════════════════════════════════════════
# 4. NEWSPAPER IMPROVEMENTS
#    A) Add image upload field for newspaper/newshl inspector
#    B) Make body text editable in newshl (data field re-labelled)
#    C) Update fillCols to actually draw the uploaded image in the last column
# ═══════════════════════════════════════════════════════════════════
print('\n── 4. Newspaper headline improvements ──')

# A) Update TPL.newspaper to include photo field
patch(
    'Add photo field to newspaper template',
    "newspaper:{n:'Newspaper headline highlight',dur:7,f:'tag head sub',bg:'brand'",
    "newspaper:{n:'Newspaper headline highlight',dur:7,f:'tag head sub photo',bg:'brand'"
)

# B) Update TPL.newshl to include photo field + better data label
patch(
    'Add photo field to newshl template',
    "newshl:{n:'Newspaper text highlight',dur:8,f:'tag head data',bg:'brand',dl:'Article text'",
    "newshl:{n:'Newspaper text highlight',dur:8,f:'tag head data photo',bg:'brand',dl:'Article body text'"
)

# C) Update fillCols to actually draw the user's uploaded image in the photo slot
# The current code just draws a grey rectangle when photo=true for the last column
# We'll make it use P.img when available
OLD_FILLCOLS = "if(photo&&c===nc-1){x.fillStyle=rgba(T.sm,.14*eo(sg(t,1,1.6)));x.fillRect(cx,top,cw,h*.4);top+=h*.4+22*u}"
NEW_FILLCOLS = """if(photo&&c===nc-1){var imgAlpha=eo(sg(t,1,1.6));if(P&&P.img){x.save();x.globalAlpha=imgAlpha;var imgH=h*.45,imgSc=Math.max(cw/(P.img.naturalWidth||P.img.width||1),imgH/(P.img.naturalHeight||P.img.height||1));var iw2=(P.img.naturalWidth||P.img.width||1)*imgSc,ih2=(P.img.naturalHeight||P.img.height||1)*imgSc;x.drawImage(P.img,cx+(cw-iw2)/2,top+(imgH-ih2)/2,iw2,ih2);x.globalAlpha=imgAlpha*0.08;x.fillStyle=rgba(T.sm,1);x.fillRect(cx,top,cw,imgH);x.restore()}else{x.fillStyle=rgba(T.sm,.14*imgAlpha);x.fillRect(cx,top,cw,h*.4)}top+=h*.4+22*u}"""
patch('Update fillCols to draw uploaded image', OLD_FILLCOLS, NEW_FILLCOLS)

# ═══════════════════════════════════════════════════════════════════
# 5. EFFECT LAYERS — per-clip opacity/blur/brightness/contrast/hue
#    A) Add effect properties to newP()
#    B) Add inspector controls for effects on every visible clip
#    C) Apply effects in drawClip() using CSS filters on a scratch canvas
# ═══════════════════════════════════════════════════════════════════
print('\n── 5. Effect Layers ──')

# A) Add fx defaults to newP()
OLD_NEWP = "function newP(id){var p=Object.assign({tpl:id,tag:'',num:'',head:'',sub:'',data:'',col:{},"
NEW_NEWP = "function newP(id){var p=Object.assign({tpl:id,tag:'',num:'',head:'',sub:'',data:'',col:{},fx:{blur:0,brightness:100,contrast:100,hue:0,saturate:100},"
patch('Add fx defaults to newP()', OLD_NEWP, NEW_NEWP)

# B) Apply fx in drawClip — add filter to the scratch canvas before compositing
# After the anim is drawn on sctx, before compositing onto c2, apply filters
OLD_DRAWCLIP_COMPOSITE = "var tf2=ev(c,'o',lt);c2.save();c2.globalAlpha=tf2;c2.drawImage(scratch,0,0,w,h);c2.restore()"
NEW_DRAWCLIP_COMPOSITE = """var tf2=ev(c,'o',lt);c2.save();c2.globalAlpha=tf2;
var fx=c.P&&c.P.fx;
if(fx&&(fx.blur||fx.brightness!==100||fx.contrast!==100||fx.hue||fx.saturate!==100)){
  var parts=[];
  if(fx.blur>0) parts.push('blur('+fx.blur+'px)');
  if(fx.brightness!==undefined&&fx.brightness!==100) parts.push('brightness('+fx.brightness+'%)');
  if(fx.contrast!==undefined&&fx.contrast!==100) parts.push('contrast('+fx.contrast+'%)');
  if(fx.hue) parts.push('hue-rotate('+fx.hue+'deg)');
  if(fx.saturate!==undefined&&fx.saturate!==100) parts.push('saturate('+fx.saturate+'%)');
  if(parts.length) c2.filter=parts.join(' ');
}
c2.drawImage(scratch,0,0,w,h);c2.restore()"""
patch('Apply fx filters in drawClip composite step', OLD_DRAWCLIP_COMPOSITE, NEW_DRAWCLIP_COMPOSITE)

# C) Add fx inspector controls — insert after the keyframes section
FX_INSPECTOR = """
if(isVis(c)){h+='<section><h2>Effects</h2><label>Blur (px) ('+(c.P&&c.P.fx?c.P.fx.blur:0)+')<input type="range" data-a="P.fx.blur" data-n="1" min="0" max="40" value="'+(c.P&&c.P.fx?c.P.fx.blur:0)+'"></label><label>Brightness ('+(c.P&&c.P.fx?c.P.fx.brightness:100)+'%)<input type="range" data-a="P.fx.brightness" data-n="1" min="0" max="200" value="'+(c.P&&c.P.fx?c.P.fx.brightness:100)+'"></label><label>Contrast ('+(c.P&&c.P.fx?c.P.fx.contrast:100)+'%)<input type="range" data-a="P.fx.contrast" data-n="1" min="0" max="200" value="'+(c.P&&c.P.fx?c.P.fx.contrast:100)+'"></label><label>Hue rotate ('+(c.P&&c.P.fx?c.P.fx.hue:0)+'°)<input type="range" data-a="P.fx.hue" data-n="1" min="-180" max="180" value="'+(c.P&&c.P.fx?c.P.fx.hue:0)+'"></label><label>Saturate ('+(c.P&&c.P.fx?c.P.fx.saturate:100)+'%)<input type="range" data-a="P.fx.saturate" data-n="1" min="0" max="300" value="'+(c.P&&c.P.fx?c.P.fx.saturate:100)+'"></label></section>'}"""

# Find the closing of the keyframes/quick effects section and insert after it
OLD_EFFECTS_ANCHOR = "if(isVis(c)){h+='<section><h2>Position, scale and keyframes</h2>"
NEW_EFFECTS_ANCHOR = OLD_EFFECTS_ANCHOR  # will be inserted AFTER the section close
# Find el.innerHTML=h and insert before it
patch(
    'Add fx inspector section',
    'el.innerHTML=h;refreshTF()}',
    FX_INSPECTOR + '\nel.innerHTML=h;refreshTF()}'
)

# D) Handle setPath for nested fx properties (P.fx.blur etc)
OLD_SETPATH = "function setPath(c,path,v){var a=path.split('.');if(a.length===2)c[a[0]][a[1]]=v;else c[a[0]]=v}"
NEW_SETPATH = "function setPath(c,path,v){var a=path.split('.');if(a.length===3){if(!c[a[0]])c[a[0]]={};if(!c[a[0]][a[1]])c[a[0]][a[1]]={};c[a[0]][a[1]][a[2]]=v}else if(a.length===2)c[a[0]][a[1]]=v;else c[a[0]]=v}"
patch('Support 3-level path in setPath() for fx', OLD_SETPATH, NEW_SETPATH)

# ═══════════════════════════════════════════════════════════════════
# WRITE OUTPUT
# ═══════════════════════════════════════════════════════════════════
print('\n── Writing file ──')
with open(HTML_PATH, 'w', encoding='utf-8') as f:
    f.write(src)

print(f'\n  Before: {orig_len:,} bytes')
print(f'  After:  {len(src):,} bytes')

if errors:
    print('\n⚠️ Issues:')
    for e in errors: print(e)
else:
    print('\n✅ All patches applied successfully!')
