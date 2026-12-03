#!/usr/bin/env python3
"""
Patch script for Requests 6 & 7:
  6. Blur-to-Clear Transition Effect (for images, text, video, and transitions)
  7. Keyframe Animation for Effects (blur, brightness, contrast, hue, saturate)
     + Interactive timeline keyframes (add, remove, move, adjust on timeline)
"""
import os, sys, re

HTML_PATH = os.path.join(os.path.dirname(__file__), '..', 'Tech Unwind – Editor (3).html')
with open(HTML_PATH, 'r', encoding='utf-8') as f:
    src = f.read()

orig_len = len(src)
errors = []

def patch(desc, old, new, count=1):
    global src
    n = src.count(old)
    if n == 0:
        errors.append(f"NOT FOUND: {desc}")
        return False
    src = src.replace(old, new, count)
    print(f"  ✅ {desc} ({n}x)")
    return True

print("── Applying Blur-to-Clear & Effect Keyframes Patch ──")

# 1. CSS updates for interactive timeline keyframes & fx rows
OLD_KFD_CSS = """/* Keyframe diamond */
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
}"""

NEW_KFD_CSS = """/* Keyframe diamond (interactive on timeline) */
.kfd {
  position: absolute;
  bottom: 4px;
  width: 10px;
  height: 10px;
  background: var(--ink);
  transform: translateX(-5px) rotate(45deg);
  border: 1.5px solid var(--paper);
  z-index: 5;
  pointer-events: auto;
  cursor: ew-resize;
  transition: transform .1s, background .1s, border-color .1s;
}
.kfd.kfd-fx {
  bottom: 16px;
  background: #38BDF8;
  border-color: #0A0A0C;
}
.kfd:hover, .kfd.kfd-active {
  transform: translateX(-5px) rotate(45deg) scale(1.35);
  background: var(--lime);
  border-color: var(--ink);
  z-index: 8;
}
.kr-fx {
  display: grid;
  gap: 6px;
  padding: 8px 10px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
}
.kr-fx-hd {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 12px;
  font-weight: 600;
}
.kf-pill {
  font-size: 10px;
  font-weight: 700;
  color: #38BDF8;
  background: rgba(56,189,248,0.14);
  padding: 1px 6px;
  border-radius: 99px;
}
.kr-fx-ctrl {
  display: grid;
  grid-template-columns: 1fr 62px auto auto auto;
  gap: 6px;
  align-items: center;
}
.kr-fx-ctrl button {
  padding: 3px 7px;
  font-size: 11px;
  border-radius: var(--radius-sm);
}
.kr-fx-ctrl button.on {
  background: var(--lime);
  color: var(--ink);
  border-color: var(--lime);
}
#kf-popover {
  position: fixed;
  z-index: 9999;
  background: var(--base);
  border: 1px solid var(--lime);
  border-radius: var(--radius-md);
  padding: 10px 12px;
  box-shadow: 0 12px 36px rgba(0,0,0,0.8);
  display: grid;
  gap: 8px;
  min-width: 220px;
  font-size: 12px;
}"""

patch("Interactive keyframe CSS", OLD_KFD_CSS, NEW_KFD_CSS)

# 2. Add FX_PROPS alongside PROPS and upgrade ev() / addKey() / buildFxFilter()
OLD_PROPS = "var LH=64,GUT=128,RUL=26,PROPS=[['x','Position X','%',1,1],['y','Position Y','%',1,1],['s','Scale','%',100,1],['r','Rotation','°',1,1],['o','Opacity','%',100,1]];"
NEW_PROPS = """var LH=64,GUT=128,RUL=26,PROPS=[['x','Position X','%',1,1],['y','Position Y','%',1,1],['s','Scale','%',100,1],['r','Rotation','°',1,1],['o','Opacity','%',100,1]];
var FX_PROPS=[['fx.blur','Blur','px',1,0,60,0],['fx.brightness','Brightness','%',1,0,200,100],['fx.contrast','Contrast','%',1,0,200,100],['fx.hue','Hue rotate','°',1,-180,180,0],['fx.saturate','Saturate','%',1,0,300,100]];
function findKfProp(key){for(var i=0;i<PROPS.length;i++)if(PROPS[i][0]===key)return PROPS[i];for(var j=0;j<FX_PROPS.length;j++)if(FX_PROPS[j][0]===key)return FX_PROPS[j];return null}"""
patch("Add FX_PROPS and findKfProp helper", OLD_PROPS, NEW_PROPS)

OLD_KF_FNS = """function ev(c,p,lt){var a=c.kf[p];if(!a||!a.length)return c.tf[p];if(lt<=a[0].t)return a[0].v;for(var i=1;i<a.length;i++)if(lt<=a[i].t){var A=a[i-1],B=a[i],f=(lt-A.t)/((B.t-A.t)||1);if(c.ease!=='lin')f=eio(f);return A.v+(B.v-A.v)*f}return a[a.length-1].v}
function addKey(c,p,t,v){var a=c.kf[p]=c.kf[p]||[],i=a.findIndex(function(k){return Math.abs(k.t-t)<.02});if(i>-1)a[i].v=v;else{a.push({t:t,v:v});a.sort(function(m,n){return m.t-n.t})}}"""

NEW_KF_FNS = """function getPropDefault(c,p){
  if(p.indexOf('fx.')===0){
    var k=p.slice(3);
    if(c.P&&c.P.fx&&c.P.fx[k]!==undefined)return c.P.fx[k];
    var fp=findKfProp(p);return fp?fp[6]:0;
  }
  return c.tf?c.tf[p]:0;
}
function ev(c,p,lt){
  var a=c.kf&&c.kf[p];
  if(!a||!a.length)return getPropDefault(c,p);
  if(lt<=a[0].t)return a[0].v;
  for(var i=1;i<a.length;i++)if(lt<=a[i].t){
    var A=a[i-1],B=a[i],f=(lt-A.t)/((B.t-A.t)||1);
    var em=A.ease||c.ease||'smooth';
    if(em==='in')f=f*f;
    else if(em==='out')f=1-(1-f)*(1-f);
    else if(em!=='lin')f=eio(f);
    return A.v+(B.v-A.v)*f;
  }
  return a[a.length-1].v;
}
function addKey(c,p,t,v,ease){
  if(!c.kf)c.kf={};
  var a=c.kf[p]=c.kf[p]||[],i=a.findIndex(function(k){return Math.abs(k.t-t)<.02});
  if(i>-1){a[i].v=v;if(ease!==undefined){if(ease)a[i].ease=ease;else delete a[i].ease;}}
  else{var item={t:t,v:v};if(ease)item.ease=ease;a.push(item);a.sort(function(m,n){return m.t-n.t})}
}
function buildFxFilter(c,lt,uScale){
  var sc=uScale||1;
  var blur=Math.max(0,ev(c,'fx.blur',lt));
  var br=ev(c,'fx.brightness',lt);
  var ct=ev(c,'fx.contrast',lt);
  var hue=ev(c,'fx.hue',lt);
  var sat=ev(c,'fx.saturate',lt);
  var fp=[];
  if(blur>0.05)fp.push('blur('+(blur*sc).toFixed(2)+'px)');
  if(Math.abs(br-100)>0.1)fp.push('brightness('+br.toFixed(1)+'%)');
  if(Math.abs(ct-100)>0.1)fp.push('contrast('+ct.toFixed(1)+'%)');
  if(Math.abs(hue)>0.1)fp.push('hue-rotate('+hue.toFixed(1)+'deg)');
  if(Math.abs(sat-100)>0.1)fp.push('saturate('+sat.toFixed(1)+'%)');
  return fp.length?fp.join(' '):'none';
}"""
patch("Upgrade ev(), addKey(), and add buildFxFilter()", OLD_KF_FNS, NEW_KF_FNS)

# 3. Update drawClip & compose to evaluate keyframed effects AND support backdrop blur transition
OLD_DRAWCLIP = """if(c.kind==='image'||c.kind==='video'){var el=c.kind==='image'?c.el:c.el,sw=c.kind==='image'?c.el.naturalWidth:c.el.videoWidth,sh=c.kind==='image'?c.el.naturalHeight:c.el.videoHeight;if(!sw||!sh)return;var d=vfit(sw,sh,w,h,c.fit);(function(){var fx=c.P&&c.P.fx,fxStr='none';if(fx){var fp=[];if(fx.blur>0)fp.push('blur('+fx.blur+'px)');if(fx.brightness!==undefined&&fx.brightness!==100)fp.push('brightness('+fx.brightness+'%)');if(fx.contrast!==undefined&&fx.contrast!==100)fp.push('contrast('+fx.contrast+'%)');if(fx.hue)fp.push('hue-rotate('+fx.hue+'deg)');if(fx.saturate!==undefined&&fx.saturate!==100)fp.push('saturate('+fx.saturate+'%)');if(fp.length)fxStr=fp.join(' ');}
c2.save();c2.globalAlpha=tf.o;c2.translate(w/2+tf.x/100*w,h/2+tf.y/100*h);c2.rotate(tf.r*Math.PI/180);c2.scale(tf.s,tf.s);if(fxStr!=='none')c2.filter=fxStr;try{c2.drawImage(c.el,-d[0]/2,-d[1]/2,d[0],d[1])}catch(e){}c2.filter='none';c2.restore();if(c.dim>0){c2.save();c2.globalAlpha=tf.o;c2.fillStyle='rgba(0,0,0,'+c.dim+')';c2.fillRect(0,0,w,h);c2.restore()}})();return}
var sx=x,sP=P;x=sctx;sctx.setTransform(1,0,0,1,0,0);sctx.clearRect(0,0,w,h);sctx.globalAlpha=1;
try{if(c.kind==='anim'){P=c.P;bgFill(sctx,w,h,P.bgm==='brand'?'deep':P.bgm==='chroma'?'chroma':null);if(P.bgm==='brand'){sctx.fillStyle=theme().bg;sctx.fillRect(0,0,w,h)}SC[P.tpl](lt+c.trim,c.trim+c.dur)}else if(c.kind==='text')drawText(c,lt)}catch(e){}
x=sx;P=sP;c2.save();c2.globalAlpha=tf.o;c2.translate(w/2+tf.x/100*w,h/2+tf.y/100*h);c2.rotate(tf.r*Math.PI/180);c2.scale(tf.s,tf.s);c2.translate(-w/2,-h/2);var fxArr=c.P&&c.P.fx;
if(fxArr&&(fxArr.blur||fxArr.brightness!==100||fxArr.contrast!==100||fxArr.hue||fxArr.saturate!==100)){
  var fxParts=[];
  if(fxArr.blur>0) fxParts.push('blur('+fxArr.blur+'px)');
  if(fxArr.brightness!==undefined&&fxArr.brightness!==100) fxParts.push('brightness('+fxArr.brightness+'%)');
  if(fxArr.contrast!==undefined&&fxArr.contrast!==100) fxParts.push('contrast('+fxArr.contrast+'%)');
  if(fxArr.hue) fxParts.push('hue-rotate('+fxArr.hue+'deg)');
  if(fxArr.saturate!==undefined&&fxArr.saturate!==100) fxParts.push('saturate('+fxArr.saturate+'%)');
  if(fxParts.length) c2.filter=fxParts.join(' ');
}
c2.drawImage(scratch,0,0);c2.filter='none';c2.restore()}"""

NEW_DRAWCLIP = """if(c.kind==='anim'&&c.P&&c.P.tpl==='trans'&&c.P.style==='blur'){
  var pB=Math.max(0,Math.min(1,lt/Math.max(.05,c.dur)));
  var emB=c.P.easing||'smooth';
  var eB=emB==='ease-in'?pB*pB:emB==='ease-out'?1-(1-pB)*(1-pB):eio(pB);
  var dirB=c.P.dir||'in';
  var bAmt=dirB==='out'?eB:dirB==='pulse'?Math.sin(pB*Math.PI):(1-eB);
  var maxPx=(c.P.blurMax!==undefined?c.P.blurMax:32)*bAmt*u;
  if(maxPx>0.1&&c2.canvas){
    sctx.setTransform(1,0,0,1,0,0);sctx.clearRect(0,0,w,h);
    sctx.filter='blur('+maxPx.toFixed(2)+'px)';
    sctx.drawImage(c2.canvas,0,0,w,h);
    sctx.filter='none';
    c2.save();c2.setTransform(1,0,0,1,0,0);c2.globalAlpha=tf.o;c2.clearRect(0,0,w,h);c2.drawImage(scratch,0,0);c2.restore();
  }
  return;
}
if(c.kind==='image'||c.kind==='video'){var el=c.kind==='image'?c.el:c.el,sw=c.kind==='image'?c.el.naturalWidth:c.el.videoWidth,sh=c.kind==='image'?c.el.naturalHeight:c.el.videoHeight;if(!sw||!sh)return;var d=vfit(sw,sh,w,h,c.fit),fxStr=buildFxFilter(c,lt,u);
c2.save();c2.globalAlpha=tf.o;c2.translate(w/2+tf.x/100*w,h/2+tf.y/100*h);c2.rotate(tf.r*Math.PI/180);c2.scale(tf.s,tf.s);if(fxStr!=='none')c2.filter=fxStr;try{c2.drawImage(c.el,-d[0]/2,-d[1]/2,d[0],d[1])}catch(e){}c2.filter='none';c2.restore();if(c.dim>0){c2.save();c2.globalAlpha=tf.o;c2.fillStyle='rgba(0,0,0,'+c.dim+')';c2.fillRect(0,0,w,h);c2.restore()}return}
var sx=x,sP=P;x=sctx;sctx.setTransform(1,0,0,1,0,0);sctx.clearRect(0,0,w,h);sctx.globalAlpha=1;
try{if(c.kind==='anim'){P=c.P;bgFill(sctx,w,h,P.bgm==='brand'?'deep':P.bgm==='chroma'?'chroma':null);if(P.bgm==='brand'){sctx.fillStyle=theme().bg;sctx.fillRect(0,0,w,h)}SC[P.tpl](lt+c.trim,c.trim+c.dur)}else if(c.kind==='text')drawText(c,lt)}catch(e){}
x=sx;P=sP;var fxStr2=buildFxFilter(c,lt,u);c2.save();c2.globalAlpha=tf.o;c2.translate(w/2+tf.x/100*w,h/2+tf.y/100*h);c2.rotate(tf.r*Math.PI/180);c2.scale(tf.s,tf.s);c2.translate(-w/2,-h/2);if(fxStr2!=='none')c2.filter=fxStr2;c2.drawImage(scratch,0,0);c2.filter='none';c2.restore()}"""
patch("Update drawClip for keyframed fx & backdrop blur transition", OLD_DRAWCLIP, NEW_DRAWCLIP)

# 4. Update Scene Transition inspector to include Blur-to-Clear option
OLD_TRANS_INSP = """if(c.P.tpl==='trans'){
  h+='<label>Transition style<select data-a="P.style"><option value="fade"'+(c.P.style==='fade'?' selected':'')+'>Fade (to colour)</option><option value="wipe"'+(c.P.style==='wipe'?' selected':'')+'>Wipe</option><option value="dissolve"'+(c.P.style==='dissolve'?' selected':'')+'>Dissolve (pixel)</option><option value="slide"'+(c.P.style==='slide'?' selected':'')+'>Slide</option><option value="flash"'+(c.P.style==='flash'?' selected':'')+'>Flash</option><option value="circle"'+(c.P.style==='circle'?' selected':'')+'>Circle iris</option><option value="zoom"'+(c.P.style==='zoom'?' selected':'')+'>Zoom</option></select></label>';
  h+='<label>Direction / origin<select data-a="P.dir"><option value="center"'+(c.P.dir==='center'?' selected':'')+'>Centre</option><option value="left"'+(c.P.dir==='left'?' selected':'')+'>Left</option><option value="right"'+(c.P.dir==='right'?' selected':'')+'>Right</option><option value="up"'+(c.P.dir==='up'?' selected':'')+'>Up</option><option value="down"'+(c.P.dir==='down'?' selected':'')+'>Down</option></select></label>';
  h+='<label>Transition colour<input type="color" data-a="P.color" value="'+(c.P.color||'#000000')+'"></label>';
  h+='<label>Easing<select data-a="P.easing"><option value="smooth"'+(c.P.easing==='smooth'?' selected':'')+'>Smooth (ease-in-out)</option><option value="ease-in"'+(c.P.easing==='ease-in'?' selected':'')+'>Ease in</option><option value="ease-out"'+(c.P.easing==='ease-out'?' selected':'')+'>Ease out</option></select></label>';
}"""

NEW_TRANS_INSP = """if(c.P.tpl==='trans'){
  h+='<label>Transition style<select data-a="P.style"><option value="blur"'+(c.P.style==='blur'?' selected':'')+'>Blur to Clear (TikTok / Reels)</option><option value="fade"'+(c.P.style==='fade'?' selected':'')+'>Fade (to colour)</option><option value="wipe"'+(c.P.style==='wipe'?' selected':'')+'>Wipe</option><option value="dissolve"'+(c.P.style==='dissolve'?' selected':'')+'>Dissolve (pixel)</option><option value="slide"'+(c.P.style==='slide'?' selected':'')+'>Slide</option><option value="flash"'+(c.P.style==='flash'?' selected':'')+'>Flash</option><option value="circle"'+(c.P.style==='circle'?' selected':'')+'>Circle iris</option><option value="zoom"'+(c.P.style==='zoom'?' selected':'')+'>Zoom</option></select></label>';
  if(c.P.style==='blur'){
    h+='<label>Blur direction<select data-a="P.dir"><option value="in"'+(c.P.dir!=='out'&&c.P.dir!=='pulse'?' selected':'')+'>Blur → Clear (Reveal)</option><option value="out"'+(c.P.dir==='out'?' selected':'')+'>Clear → Blur (Exit)</option><option value="pulse"'+(c.P.dir==='pulse'?' selected':'')+'>Clear → Blur → Clear (Cut bridge)</option></select></label>';
    h+='<label>Max blur intensity ('+(c.P.blurMax!==undefined?c.P.blurMax:32)+' px)<input type="range" data-a="P.blurMax" data-n="1" min="4" max="60" value="'+(c.P.blurMax!==undefined?c.P.blurMax:32)+'"></label>';
  }else{
    h+='<label>Direction / origin<select data-a="P.dir"><option value="center"'+(c.P.dir==='center'?' selected':'')+'>Centre</option><option value="left"'+(c.P.dir==='left'?' selected':'')+'>Left</option><option value="right"'+(c.P.dir==='right'?' selected':'')+'>Right</option><option value="up"'+(c.P.dir==='up'?' selected':'')+'>Up</option><option value="down"'+(c.P.dir==='down'?' selected':'')+'>Down</option></select></label>';
    h+='<label>Transition colour<input type="color" data-a="P.color" value="'+(c.P.color||'#000000')+'"></label>';
  }
  h+='<label>Easing<select data-a="P.easing"><option value="smooth"'+(c.P.easing==='smooth'?' selected':'')+'>Smooth (ease-in-out)</option><option value="ease-in"'+(c.P.easing==='ease-in'?' selected':'')+'>Ease in</option><option value="ease-out"'+(c.P.easing==='ease-out'?' selected':'')+'>Ease out</option></select></label>';
}"""
patch("Add Blur-to-Clear options to Scene Transition inspector", OLD_TRANS_INSP, NEW_TRANS_INSP)

# Also trigger renderProps when P.style changes on trans clip
patch(
    "Refresh inspector when trans style changes",
    "else if(t.value==='normal')c.dur=5.0;}layout();renderProps();}",
    "else if(t.value==='normal')c.dur=5.0;}layout();renderProps();}if(t.dataset.a==='P.style'&&c.kind==='anim'&&c.P.tpl==='trans'){renderProps();}"
)

# 5. Update Quick Effects + Easing options + Effects Section with per-effect Keyframe Controls + Blur-to-Clear Tool
OLD_KF_AND_FX_UI = """if(isVis(c)){h+='<section><h2>Position, scale and keyframes</h2>'+PROPS.map(function(p){return'<div class="kr"><span>'+p[1]+'</span><input type="number" data-tf="'+p[0]+'" step="'+(p[3]>1?1:1)+'"><button data-kn="'+p[0]+':-1" aria-label="Previous keyframe">◀</button><button data-kf="'+p[0]+'" title="Add or remove a keyframe at the playhead">◆</button><button data-kn="'+p[0]+':1" aria-label="Next keyframe">▶</button></div>'}).join('')+'<label>Easing between keyframes'+sel('ease',c.ease,[['smooth','Smooth'],['lin','Linear']])+'</label><small class="hint">Move the playhead, change a value and press ◆ to keep it as a keyframe. Once a property has keyframes, editing it at a new time adds another.</small><h2>Quick effects</h2><div class="acts"><button data-pre="fadein">Fade in</button><button data-pre="fadeout">Fade out</button><button data-pre="zoomin">Slow zoom in</button><button data-pre="zoomout">Slow zoom out</button><button data-pre="slide">Slide in</button><button data-pre="pop">Pop in</button><button data-pre="clear">Clear keyframes</button></div></section>'}

if(isVis(c)){(function(){var fx=(c.P&&c.P.fx)||{blur:0,brightness:100,contrast:100,hue:0,saturate:100};h+='<section><h2>Effects</h2>';h+='<label>Blur (px) ('+fx.blur+')<input type="range" data-a="P.fx.blur" data-n="1" min="0" max="40" value="'+fx.blur+'"></label>';h+='<label>Brightness ('+fx.brightness+'%)<input type="range" data-a="P.fx.brightness" data-n="1" min="0" max="200" value="'+fx.brightness+'"></label>';h+='<label>Contrast ('+fx.contrast+'%)<input type="range" data-a="P.fx.contrast" data-n="1" min="0" max="200" value="'+fx.contrast+'"></label>';h+='<label>Hue rotate ('+fx.hue+'deg)<input type="range" data-a="P.fx.hue" data-n="1" min="-180" max="180" value="'+fx.hue+'"></label>';h+='<label>Saturate ('+fx.saturate+'%)<input type="range" data-a="P.fx.saturate" data-n="1" min="0" max="300" value="'+fx.saturate+'"></label>';h+='</section>';})();}"""

NEW_KF_AND_FX_UI = """if(isVis(c)){
  h+='<section><h2>Position, scale and keyframes</h2>'+PROPS.map(function(p){
    var kcnt=(c.kf&&c.kf[p[0]]&&c.kf[p[0]].length)||0;
    return'<div class="kr"><span>'+p[1]+(kcnt?' <small style="color:var(--lime)">('+kcnt+')</small>':'')+'</span><input type="number" data-tf="'+p[0]+'" step="1"><button data-kn="'+p[0]+':-1" aria-label="Previous keyframe">◀</button><button data-kf="'+p[0]+'" title="Add or remove a keyframe at the playhead">◆</button><button data-kn="'+p[0]+':1" aria-label="Next keyframe">▶</button></div>';
  }).join('')
  +'<label>Easing between keyframes'+sel('ease',c.ease,[['smooth','Smooth (Ease in-out)'],['out','Snap (Ease out)'],['in','Build (Ease in)'],['lin','Linear']])+'</label>'
  +'<small class="hint">Move the playhead, adjust any value or drag diamonds directly on the timeline. Double-click a diamond on the timeline to edit it.</small>'
  +'<h2>Quick effects</h2><div class="acts">'
  +'<button data-pre="blurtoclear" style="border-color:rgba(200,242,58,0.45);color:var(--lime)">🌫️ Blur to Clear</button>'
  +'<button data-pre="fadein">Fade in</button><button data-pre="fadeout">Fade out</button>'
  +'<button data-pre="zoomin">Slow zoom in</button><button data-pre="zoomout">Slow zoom out</button>'
  +'<button data-pre="slide">Slide in</button><button data-pre="pop">Pop in</button>'
  +'<button data-pre="clear">Clear keyframes</button></div></section>';

  (function(){
    var btc=(c.P&&c.P.btc)||{intensity:32,dur:Math.min(0.8,c.dur),timing:'in',startOffset:0,ease:'out',fade:false};
    h+='<section><h2>Blur-to-Clear Transition</h2>';
    h+='<div class="kr-fx"><div class="kr-fx-hd"><span>Customize Blur-to-Clear</span><span class="kf-pill">'+(btc.timing==='out'?'Exit':'Reveal')+'</span></div>';
    h+='<label>Blur intensity ('+btc.intensity+' px)<input type="range" id="btc-intensity" min="4" max="60" value="'+btc.intensity+'"></label>';
    h+='<div class="row2"><label>Duration (s)<input type="number" id="btc-dur" step="0.1" min="0.1" max="'+c.dur.toFixed(2)+'" value="'+Math.min(c.dur,btc.dur).toFixed(2)+'"></label><label>Start offset (s)<input type="number" id="btc-start" step="0.1" min="0" max="'+Math.max(0,c.dur-0.1).toFixed(2)+'" value="'+(btc.startOffset||0).toFixed(2)+'"></label></div>';
    h+='<div class="row2"><label>Timing<select id="btc-timing"><option value="in"'+(btc.timing==='in'?' selected':'')+'>Blur → Clear (In)</option><option value="out"'+(btc.timing==='out'?' selected':'')+'>Clear → Blur (Out)</option><option value="both"'+(btc.timing==='both'?' selected':'')+'>Blur In + Blur Out</option><option value="playhead"'+(btc.timing==='playhead'?' selected':'')+'>At Playhead → Clear</option></select></label><label>Curve<select id="btc-ease"><option value="out"'+(btc.ease==='out'?' selected':'')+'>Ease Out (Reels/TikTok)</option><option value="smooth"'+(btc.ease==='smooth'?' selected':'')+'>Smooth</option><option value="in"'+(btc.ease==='in'?' selected':'')+'>Ease In</option><option value="lin"'+(btc.ease==='lin'?' selected':'')+'>Linear</option></select></label></div>';
    h+='<label style="display:flex;align-items:center;gap:8px;font-weight:500"><input type="checkbox" id="btc-fade"'+(btc.fade?' checked':'')+'> Also fade opacity in/out</label>';
    h+='<div class="row2"><button type="button" id="btn-apply-btc" style="background:var(--lime-dim);border-color:var(--lime);color:var(--lime)">✨ Apply Blur-to-Clear</button><button type="button" id="btn-clear-btc">Clear Blur KF</button></div>';
    h+='</div></section>';

    var ltNow=Math.max(0,Math.min(c.dur,PH-c.start));
    h+='<section><h2>Effect Layers & Keyframes</h2>';
    FX_PROPS.forEach(function(fp){
      var key=fp[0],lbl=fp[1],unit=fp[2],minV=fp[4],maxV=fp[5];
      var curVal=+ev(c,key,ltNow).toFixed(1);
      var kcnt=(c.kf&&c.kf[key]&&c.kf[key].length)||0;
      h+='<div class="kr-fx"><div class="kr-fx-hd"><span>'+lbl+' ('+unit+')</span>'+(kcnt?'<span class="kf-pill">'+kcnt+' keyframe'+(kcnt>1?'s':'')+'</span>':'<span style="font-size:10px;color:var(--muted)">Static</span>')+'</div>';
      h+='<div class="kr-fx-ctrl"><input type="range" data-fxs="'+key+'" min="'+minV+'" max="'+maxV+'" value="'+curVal+'"><input type="number" data-tf="'+key+'" min="'+minV+'" max="'+maxV+'" step="1" value="'+curVal+'"><button data-kn="'+key+':-1" aria-label="Previous effect keyframe">◀</button><button data-kf="'+key+'" title="Toggle effect keyframe at playhead">◆</button><button data-kn="'+key+':1" aria-label="Next effect keyframe">▶</button></div></div>';
    });
    h+='<div class="acts"><button type="button" id="btn-fx-reset">Reset all effects</button></div></section>';
  })();
}"""
patch("Upgrade Inspector with Keyframeable Effects & Blur-to-Clear controls", OLD_KF_AND_FX_UI, NEW_KF_AND_FX_UI)

# 6. Update refreshTF() to sync both PROPS and FX_PROPS (both number input + range slider + ◆ button)
OLD_REFRESHTF = "function refreshTF(){var c=byId(PRJ.sel);if(!c||!isVis(c))return;var lt=PH-c.start;PROPS.forEach(function(p){var i=document.querySelector('[data-tf=\"'+p[0]+'\"]');if(!i)return;if(document.activeElement!==i)i.value=+(ev(c,p[0],lt)*p[3]).toFixed(1);var b=document.querySelector('[data-kf=\"'+p[0]+'\"]');if(b){var on=(c.kf[p[0]]||[]).some(function(k){return Math.abs(k.t-lt)<.02});b.classList.toggle('on',on)}})}"
NEW_REFRESHTF = """function refreshTF(){
  var c=byId(PRJ.sel);if(!c||!isVis(c))return;
  var lt=PH-c.start;
  PROPS.concat(FX_PROPS).forEach(function(p){
    var key=p[0],sc=p[3],val=+(ev(c,key,lt)*sc).toFixed(1);
    var i=document.querySelector('[data-tf="'+key+'"]');
    if(i&&document.activeElement!==i)i.value=val;
    var sld=document.querySelector('[data-fxs="'+key+'"]');
    if(sld&&document.activeElement!==sld)sld.value=val;
    var b=document.querySelector('[data-kf="'+key+'"]');
    if(b){var on=(c.kf&&c.kf[key]||[]).some(function(k){return Math.abs(k.t-lt)<.02});b.classList.toggle('on',on)}
  });
  document.querySelectorAll('.kfd[data-cid="'+c.id+'"]').forEach(function(el){
    var kt=parseFloat(el.dataset.kt);
    el.classList.toggle('kfd-active',Math.abs(kt-lt)<0.03);
  });
}"""
patch("Upgrade refreshTF() to handle PROPS + FX_PROPS + active diamonds", OLD_REFRESHTF, NEW_REFRESHTF)

# 7. Update $('props') input & click handlers for fx sliders, fx number inputs, Blur-to-Clear, Reset Effects
OLD_TF_INPUT = "else if(t.dataset.tf){var p2=PROPS.filter(function(q){return q[0]===t.dataset.tf})[0],v2=parseFloat(t.value);if(!isFinite(v2))return;var lt=PH-c.start;if(c.kf[p2[0]]&&c.kf[p2[0]].length){addKey(c,p2[0],Math.max(0,Math.min(c.dur,lt)),v2/p2[3]);layout()}else c.tf[p2[0]]=v2/p2[3];DIRTY=true}"
NEW_TF_INPUT = """else if(t.dataset.tf||t.dataset.fxs){
  var key=t.dataset.tf||t.dataset.fxs,p2=findKfProp(key),v2=parseFloat(t.value);
  if(!p2||!isFinite(v2))return;
  var lt=Math.max(0,Math.min(c.dur,PH-c.start));
  if(key.indexOf('fx.')===0){
    if(c.kf&&c.kf[key]&&c.kf[key].length){addKey(c,key,lt,v2/p2[3]);layout();}
    else{if(!c.P)c.P={};if(!c.P.fx)c.P.fx={blur:0,brightness:100,contrast:100,hue:0,saturate:100};c.P.fx[key.slice(3)]=v2/p2[3];}
    var peer=t.dataset.fxs?document.querySelector('[data-tf="'+key+'"]'):document.querySelector('[data-fxs="'+key+'"]');
    if(peer)peer.value=v2;
  }else{
    if(c.kf[p2[0]]&&c.kf[p2[0]].length){addKey(c,p2[0],lt,v2/p2[3]);layout();}
    else c.tf[p2[0]]=v2/p2[3];
  }
  DIRTY=true;
}"""
patch("Upgrade props input handler for FX_PROPS sliders and keyframes", OLD_TF_INPUT, NEW_TF_INPUT)

OLD_PRE_CLICK = "else if(b.dataset.pre){var d=c.dur,pre=b.dataset.pre;if(pre==='clear'){c.kf={}}else if(pre==='fadein'){addKey(c,'o',0,0);addKey(c,'o',.6,1)}else if(pre==='fadeout'){if(!c.kf.o)addKey(c,'o',Math.max(0,d-.6),1);addKey(c,'o',Math.max(.1,d-.6),1);addKey(c,'o',d,0)}else if(pre==='zoomin'){addKey(c,'s',0,1);addKey(c,'s',d,1.14)}else if(pre==='zoomout'){addKey(c,'s',0,1.14);addKey(c,'s',d,1)}else if(pre==='slide'){addKey(c,'x',0,-30);addKey(c,'x',.6,0);addKey(c,'o',0,0);addKey(c,'o',.4,1)}else if(pre==='pop'){addKey(c,'s',0,.6);addKey(c,'s',.35,1.06);addKey(c,'s',.55,1);addKey(c,'o',0,0);addKey(c,'o',.2,1)}layout();refreshTF()}});"

NEW_PRE_CLICK = """else if(b.id==='btn-fx-reset'){
  if(!c.P)c.P={};
  c.P.fx={blur:0,brightness:100,contrast:100,hue:0,saturate:100};
  if(c.kf)FX_PROPS.forEach(function(fp){delete c.kf[fp[0]];});
  layout();renderProps();DIRTY=true;say('Reset all effect layers.');return;
}
else if(b.id==='btn-clear-btc'){
  if(c.kf)delete c.kf['fx.blur'];
  if(c.P&&c.P.fx)c.P.fx.blur=0;
  layout();renderProps();DIRTY=true;say('Cleared blur keyframes.');return;
}
else if(b.id==='btn-apply-btc'){
  var inten=parseFloat(($('btc-intensity')||{}).value);if(!isFinite(inten))inten=32;
  var bdur=parseFloat(($('btc-dur')||{}).value);if(!isFinite(bdur))bdur=0.8;
  var bstart=parseFloat(($('btc-start')||{}).value);if(!isFinite(bstart))bstart=0;
  var timing=($('btc-timing')||{}).value||'in';
  var bease=($('btc-ease')||{}).value||'out';
  var bfade=!!(($('btc-fade')||{}).checked);
  if(!c.P)c.P={};
  c.P.btc={intensity:inten,dur:bdur,timing:timing,startOffset:bstart,ease:bease,fade:bfade};
  if(!c.kf)c.kf={};
  delete c.kf['fx.blur'];
  var t0=Math.max(0,Math.min(c.dur-0.05,timing==='playhead'?Math.max(0,PH-c.start):bstart));
  var dSpan=Math.max(0.1,Math.min(c.dur,bdur));
  if(timing==='out'){
    var ts=Math.max(0,c.dur-dSpan);
    addKey(c,'fx.blur',ts,0,bease);addKey(c,'fx.blur',c.dur,inten,bease);
    if(bfade){addKey(c,'o',ts,1,bease);addKey(c,'o',c.dur,0,bease);}
  }else if(timing==='both'){
    var hSpan=Math.min(dSpan,c.dur*0.45);
    addKey(c,'fx.blur',0,inten,bease);addKey(c,'fx.blur',hSpan,0,bease);
    addKey(c,'fx.blur',Math.max(hSpan+0.05,c.dur-hSpan),0,bease);addKey(c,'fx.blur',c.dur,inten,bease);
    if(bfade){addKey(c,'o',0,0,bease);addKey(c,'o',Math.min(0.4,hSpan),1,bease);addKey(c,'o',Math.max(hSpan,c.dur-Math.min(0.4,hSpan)),1,bease);addKey(c,'o',c.dur,0,bease);}
  }else{
    var te=Math.min(c.dur,t0+dSpan);
    addKey(c,'fx.blur',t0,inten,bease);addKey(c,'fx.blur',te,0,bease);
    if(bfade){addKey(c,'o',t0,0,bease);addKey(c,'o',Math.min(c.dur,t0+dSpan*0.65),1,bease);}
  }
  layout();renderProps();DIRTY=true;say('Applied Blur-to-Clear ('+inten+'px over '+dSpan.toFixed(1)+'s)!');return;
}
else if(b.dataset.pre){
  var d=c.dur,pre=b.dataset.pre;
  if(pre==='clear'){c.kf={}}
  else if(pre==='blurtoclear'){
    delete c.kf['fx.blur'];
    var span=Math.min(0.85,Math.max(0.2,d*0.4));
    addKey(c,'fx.blur',0,32,'out');addKey(c,'fx.blur',span,0,'out');
    say('Applied Blur-to-Clear transition!');
  }
  else if(pre==='fadein'){addKey(c,'o',0,0);addKey(c,'o',.6,1)}
  else if(pre==='fadeout'){if(!c.kf.o)addKey(c,'o',Math.max(0,d-.6),1);addKey(c,'o',Math.max(.1,d-.6),1);addKey(c,'o',d,0)}
  else if(pre==='zoomin'){addKey(c,'s',0,1);addKey(c,'s',d,1.14)}
  else if(pre==='zoomout'){addKey(c,'s',0,1.14);addKey(c,'s',d,1)}
  else if(pre==='slide'){addKey(c,'x',0,-30);addKey(c,'x',.6,0);addKey(c,'o',0,0);addKey(c,'o',.4,1)}
  else if(pre==='pop'){addKey(c,'s',0,.6);addKey(c,'s',.35,1.06);addKey(c,'s',.55,1);addKey(c,'o',0,0);addKey(c,'o',.2,1)}
  layout();renderProps();refreshTF();
}});"""
patch("Add Blur-to-Clear & Reset Effects click handlers", OLD_PRE_CLICK, NEW_PRE_CLICK)

# Also update the `◆` toggle button handler so clicking `◆` calls `renderProps()` when an effect keyframe is toggled (updating the keyframe count pill)
OLD_KF_TOGGLE = "else if(b.dataset.kf){var p=b.dataset.kf,a=c.kf[p]||[],i=a.findIndex(function(k){return Math.abs(k.t-lt)<.02});if(i>-1){a.splice(i,1);if(!a.length)delete c.kf[p]}else addKey(c,p,lt,ev(c,p,lt));layout();refreshTF()}"
NEW_KF_TOGGLE = "else if(b.dataset.kf){var p=b.dataset.kf,a=c.kf[p]||[],i=a.findIndex(function(k){return Math.abs(k.t-lt)<.02});if(i>-1){a.splice(i,1);if(!a.length)delete c.kf[p]}else addKey(c,p,lt,ev(c,p,lt));layout();renderProps()}"
patch("Update kf toggle to refresh keyframe badges", OLD_KF_TOGGLE, NEW_KF_TOGGLE)

# 8. Timeline interactive keyframe diamonds: render metadata in layout() + drag/edit/add/remove on $('tlin')
OLD_KD_RENDER = "var kd='';Object.keys(c.kf).forEach(function(p){c.kf[p].forEach(function(k){kd+='<b class=\"kfd\" style=\"left:'+(k.t*pps)+'px\"></b>'})});"
NEW_KD_RENDER = """var kd='';Object.keys(c.kf||{}).forEach(function(p){var fpMeta=findKfProp(p);var pLbl=fpMeta?fpMeta[1]:p;var pUnit=fpMeta?fpMeta[2]:'';var pSc=fpMeta?fpMeta[3]:1;var isFx=p.indexOf('fx.')===0;c.kf[p].forEach(function(k){var isAtPH=Math.abs((c.start+k.t)-PH)<0.03;kd+='<b class="kfd'+(isFx?' kfd-fx':'')+(isAtPH?' kfd-active':'')+'" data-kfd="1" data-cid="'+c.id+'" data-kp="'+esc(p)+'" data-kt="'+k.t+'" style="left:'+(k.t*pps)+'px" title="'+esc(pLbl)+': '+ +(k.v*pSc).toFixed(1)+pUnit+' @ '+k.t.toFixed(2)+'s (Drag to move • Double-click to adjust • Right-click to remove)"></b>'})});"""
patch("Render interactive metadata on timeline keyframe diamonds", OLD_KD_RENDER, NEW_KD_RENDER)

# Add keyframe dragging in pointerdown, pointermove, pointerup + dblclick editor + right-click remove/add
OLD_TL_PDOWN_CLIP = """  // Clip click
  var ce = e.target.closest('.clip');"""

NEW_TL_PDOWN_CLIP = """  // Keyframe diamond interaction (drag to move, Alt+click to delete, click to jump/adjust)
  var kfdEl = e.target.closest('.kfd[data-kfd]');
  if(kfdEl){
    e.stopPropagation();
    var kcId = +kfdEl.dataset.cid, kp = kfdEl.dataset.kp, kt = parseFloat(kfdEl.dataset.kt);
    var kc = byId(kcId);
    if(!kc) return;
    select(kcId);
    if(e.altKey){
      var arrK = kc.kf && kc.kf[kp];
      if(arrK){
        var rmIdx = arrK.findIndex(function(k){ return Math.abs(k.t - kt) < 0.025; });
        if(rmIdx > -1){ arrK.splice(rmIdx, 1); if(!arrK.length) delete kc.kf[kp]; layout(); renderProps(); say('Removed keyframe.'); }
      }
      return;
    }
    drag = { mode: 'kf', id: kcId, prop: kp, t0: kt, x0: e.clientX, moved: false };
    $('tlin').setPointerCapture(e.pointerId);
    return;
  }

  // Clip click
  var ce = e.target.closest('.clip');"""
patch("Handle keyframe diamond pointerdown on timeline", OLD_TL_PDOWN_CLIP, NEW_TL_PDOWN_CLIP)

OLD_TL_PMOVE_GRP = "  if(drag.mode==='move-group'){"
NEW_TL_PMOVE_GRP = """  if(drag.mode==='kf'){
    var kc = byId(drag.id);
    if(!kc) return;
    var dtK = (e.clientX - drag.x0) / PRJ.pps;
    if(Math.abs(e.clientX - drag.x0) > 2) drag.moved = true;
    var arrK = kc.kf && kc.kf[drag.prop];
    if(!arrK) return;
    var kObj = arrK.find(function(k){ return Math.abs(k.t - drag.t0) < 0.025; });
    if(!kObj) return;
    var rawT = Math.max(0, Math.min(kc.dur, drag.t0 + dtK));
    if($('snap').checked){
      var absSnapped = snapT(kc.start + rawT, kc);
      rawT = Math.max(0, Math.min(kc.dur, absSnapped - kc.start));
    }
    kObj.t = rawT;
    drag.x0 = e.clientX;
    drag.t0 = rawT;
    arrK.sort(function(m,n){ return m.t - n.t; });
    seek(kc.start + rawT);
    layout();
    refreshTF();
    return;
  }

  if(drag.mode==='move-group'){"""
patch("Handle keyframe diamond drag in pointermove", OLD_TL_PMOVE_GRP, NEW_TL_PMOVE_GRP)

OLD_TL_PUP_GRP = "  if(drag.mode==='move-group'){"
NEW_TL_PUP_GRP = """  if(drag.mode==='kf'){
    var kc = byId(drag.id);
    if(kc){
      seek(kc.start + drag.t0);
      renderProps();
      layout();
    }
    drag = null;
    return;
  }

  if(drag.mode==='move-group'){"""
patch("Handle keyframe diamond drop in pointerup", OLD_TL_PUP_GRP, NEW_TL_PUP_GRP)

# Add floating keyframe editor & right-click quick add/remove directly on timeline
TIMELINE_KF_POPOVER_JS = r"""
/* ═══════════════ Timeline Interactive Keyframe Popover ═══════════════ */
(function(){
  function closeKfPop(){
    var old=document.getElementById('kf-popover');
    if(old)old.remove();
  }
  document.addEventListener('pointerdown',function(e){
    var pop=document.getElementById('kf-popover');
    if(pop && !pop.contains(e.target) && !e.target.closest('.kfd')) closeKfPop();
  });

  /* Double-click keyframe diamond -> adjust value, time, easing, or delete */
  $('tlin').addEventListener('dblclick',function(e){
    var kfd = e.target.closest('.kfd[data-kfd]');
    if(kfd){
      e.preventDefault(); e.stopPropagation();
      var cid=+kfd.dataset.cid, kp=kfd.dataset.kp, kt=parseFloat(kfd.dataset.kt);
      var c=byId(cid); if(!c||!c.kf||!c.kf[kp]) return;
      var kObj=c.kf[kp].find(function(k){return Math.abs(k.t-kt)<0.03;});
      if(!kObj) return;
      var meta=findKfProp(kp);
      var lbl=meta?meta[1]:kp, unit=meta?meta[2]:'', sc=meta?meta[3]:1;
      var minV=meta&&meta[4]!==undefined?meta[4]:-500, maxV=meta&&meta[5]!==undefined?meta[5]:500;
      closeKfPop();
      var r=kfd.getBoundingClientRect();
      var pop=document.createElement('div');
      pop.id='kf-popover';
      pop.style.left=Math.max(12,Math.min(window.innerWidth-250,r.left-90))+'px';
      pop.style.top=Math.max(12,r.top-175)+'px';
      pop.innerHTML=''
        +'<div style="display:flex;align-items:center;justify-content:space-between;font-weight:700;color:var(--lime)"><span>◆ '+esc(lbl)+'</span><button type="button" id="kfpop-close" style="border:none;background:none;padding:0;color:var(--muted)">✕</button></div>'
        +'<label>Value ('+unit+')<input type="number" id="kfpop-val" step="1" min="'+minV+'" max="'+maxV+'" value="'+ +(kObj.v*sc).toFixed(1)+'"></label>'
        +'<label>Time in clip (s)<input type="number" id="kfpop-time" step="0.05" min="0" max="'+c.dur.toFixed(2)+'" value="'+kObj.t.toFixed(2)+'"></label>'
        +'<label>Interpolation<select id="kfpop-ease"><option value=""'+(!kObj.ease?' selected':'')+'>Clip default</option><option value="smooth"'+(kObj.ease==='smooth'?' selected':'')+'>Smooth</option><option value="out"'+(kObj.ease==='out'?' selected':'')+'>Ease Out (Snap)</option><option value="in"'+(kObj.ease==='in'?' selected':'')+'>Ease In</option><option value="lin"'+(kObj.ease==='lin'?' selected':'')+'>Linear</option></select></label>'
        +'<div class="row2"><button type="button" id="kfpop-del" style="border-color:var(--danger);color:var(--danger)">Delete</button><button type="button" id="kfpop-ok" class="go" style="padding:4px 10px">Done</button></div>';
      document.body.appendChild(pop);
      seek(c.start+kObj.t);
      pop.querySelector('#kfpop-val').oninput=function(ev2){
        var nv=parseFloat(ev2.target.value);
        if(isFinite(nv)){kObj.v=nv/sc;DIRTY=true;refreshTF();}
      };
      pop.querySelector('#kfpop-time').oninput=function(ev2){
        var nt=parseFloat(ev2.target.value);
        if(isFinite(nt)){kObj.t=Math.max(0,Math.min(c.dur,nt));c.kf[kp].sort(function(m,n){return m.t-n.t});seek(c.start+kObj.t);layout();refreshTF();}
      };
      pop.querySelector('#kfpop-ease').onchange=function(ev2){
        if(ev2.target.value)kObj.ease=ev2.target.value; else delete kObj.ease;
        DIRTY=true;
      };
      pop.querySelector('#kfpop-del').onclick=function(){
        var idx=c.kf[kp].indexOf(kObj);
        if(idx>-1)c.kf[kp].splice(idx,1);
        if(!c.kf[kp].length)delete c.kf[kp];
        closeKfPop();layout();renderProps();say('Removed keyframe.');
      };
      pop.querySelector('#kfpop-close').onclick=closeKfPop;
      pop.querySelector('#kfpop-ok').onclick=function(){closeKfPop();renderProps();};
      return;
    }

    /* Double-click clip (outside diamond) -> quick add keyframe at cursor! */
    var ce=e.target.closest('.clip');
    if(ce && !e.target.closest('.hl')){
      var cid2=+ce.dataset.id, c2=byId(cid2);
      if(!c2||!isVis(c2))return;
      select(cid2);
      var clickT=Math.max(0,Math.min(c2.dur,xToT(e)-c2.start));
      seek(c2.start+clickT);
      closeKfPop();
      var pop2=document.createElement('div');
      pop2.id='kf-popover';
      pop2.style.left=Math.max(12,Math.min(window.innerWidth-250,e.clientX-100))+'px';
      pop2.style.top=Math.max(12,e.clientY-160)+'px';
      var opts=PROPS.concat(FX_PROPS).map(function(p){return'<option value="'+p[0]+'">'+esc(p[1])+' ('+p[2]+')</option>';}).join('');
      pop2.innerHTML=''
        +'<div style="display:flex;align-items:center;justify-content:space-between;font-weight:700;color:var(--lime)"><span>➕ Add Keyframe @ '+clickT.toFixed(2)+'s</span><button type="button" id="kfpop-close" style="border:none;background:none;padding:0;color:var(--muted)">✕</button></div>'
        +'<label>Property<select id="kfadd-prop">'+opts+'</select></label>'
        +'<label>Value<input type="number" id="kfadd-val" step="1"></label>'
        +'<div class="row2"><button type="button" id="kfadd-btc">🌫️ Blur→Clear</button><button type="button" id="kfadd-go" class="go" style="padding:4px 10px">Add ◆</button></div>';
      document.body.appendChild(pop2);
      function syncAddVal(){
        var pk=pop2.querySelector('#kfadd-prop').value;
        var pm=findKfProp(pk);
        pop2.querySelector('#kfadd-val').value=+(ev(c2,pk,clickT)*(pm?pm[3]:1)).toFixed(1);
      }
      syncAddVal();
      pop2.querySelector('#kfadd-prop').onchange=syncAddVal;
      pop2.querySelector('#kfadd-go').onclick=function(){
        var pk=pop2.querySelector('#kfadd-prop').value;
        var pm=findKfProp(pk);
        var nv=parseFloat(pop2.querySelector('#kfadd-val').value);
        if(isFinite(nv)){
          addKey(c2,pk,clickT,nv/(pm?pm[3]:1));
          layout();renderProps();DIRTY=true;
          say('Added '+(pm?pm[1]:pk)+' keyframe @ '+clickT.toFixed(2)+'s');
        }
        closeKfPop();
      };
      pop2.querySelector('#kfadd-btc').onclick=function(){
        var span=Math.min(0.85,Math.max(0.15,c2.dur-clickT));
        addKey(c2,'fx.blur',clickT,32,'out');
        addKey(c2,'fx.blur',Math.min(c2.dur,clickT+span),0,'out');
        layout();renderProps();DIRTY=true;closeKfPop();
        say('Added Blur-to-Clear at '+clickT.toFixed(2)+'s');
      };
      pop2.querySelector('#kfpop-close').onclick=closeKfPop;
    }
  });

  /* Right-click keyframe diamond -> quick remove */
  $('tlin').addEventListener('contextmenu',function(e){
    var kfd=e.target.closest('.kfd[data-kfd]');
    if(!kfd)return;
    e.preventDefault(); e.stopPropagation();
    var c=byId(+kfd.dataset.cid), kp=kfd.dataset.kp, kt=parseFloat(kfd.dataset.kt);
    if(!c||!c.kf||!c.kf[kp])return;
    var idx=c.kf[kp].findIndex(function(k){return Math.abs(k.t-kt)<0.03;});
    if(idx>-1){
      c.kf[kp].splice(idx,1);
      if(!c.kf[kp].length)delete c.kf[kp];
      closeKfPop();layout();renderProps();say('Removed keyframe.');
    }
  });
})();
"""

patch(
    "Inject Timeline Interactive Keyframe Popover JS",
    "/* Editor opens blank — use ⚡ Nvidia 40s Story button to load demo */",
    TIMELINE_KF_POPOVER_JS + "\n/* Editor opens blank — use ⚡ Nvidia 40s Story button to load demo */"
)

with open(HTML_PATH, 'w', encoding='utf-8') as f:
    f.write(src)

print(f"\n  Before: {orig_len:,} bytes")
print(f"  After:  {len(src):,} bytes")
if errors:
    print("\n⚠️ Errors:")
    for e in errors: print(" ", e)
    sys.exit(1)
else:
    print("\n✅ All patches applied cleanly!")

