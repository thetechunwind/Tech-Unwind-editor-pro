#!/usr/bin/env python3
"""
Patch script for Request 8:
  Puppet Pin / Mesh Warping Animation (After Effects style 2D Puppet Tool)
  - Moving Least Squares (MLS) rigid + rotation triangular mesh deformation
  - Interactive canvas pin placement, dragging, rotation knob, and wireframe overlay
  - Per-pin Position X, Position Y, Rotation keyframe animation on timeline
  - Body rig quick-starter preset, wave motion preset, speed, loop, stiffness, grid controls
  - One-click Convert button on any uploaded image clip + Animation menu template
"""
import os, sys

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

print("── Applying Puppet Pin / Mesh Warping Patch ──")

# 1. CSS for Puppet toolbar & pin list UI
PUPPET_CSS = """
.kfd.kfd-pin {
  bottom: 28px;
  background: #E879F9;
  border-color: #0A0A0C;
}
#puppet-bar {
  display: none;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
  padding: 6px 10px;
  background: var(--base);
  border: 1px solid rgba(200,242,58,0.3);
  border-radius: var(--radius-sm);
  font-size: 11px;
}
#puppet-bar.active { display: flex; }
#puppet-bar button {
  font-size: 11px;
  padding: 3px 9px;
  border-radius: var(--radius-sm);
}
#puppet-bar button.on {
  background: var(--lime);
  color: var(--ink);
  border-color: var(--lime);
  font-weight: 800;
}
.pin-item {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 5px 8px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 12px;
}
.pin-item.sel {
  border-color: var(--lime);
  background: var(--lime-dim);
}
.pin-dot {
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: #E879F9;
  flex: none;
}
.pin-item.sel .pin-dot { background: var(--lime); }
"""
patch("Add Puppet Pin CSS styles", "</style>", PUPPET_CSS + "\n</style>")

# 2. Floating puppet bar inside .stage right below .stage-hd
patch(
    "Add #puppet-bar to stage HTML",
    '<div class="cw" id="cw"><canvas id="cv"',
    '<div id="puppet-bar" role="toolbar" aria-label="Puppet Pin Controls">'
    '<span style="color:var(--lime);font-weight:700">🎭 Puppet Pin:</span>'
    '<button type="button" id="pp-mode-place" title="Click image to add pins or drag pins to adjust rest position">📌 Place Pins</button>'
    '<button type="button" id="pp-mode-anim" title="Drag pins on image to bend & keyframe animation">🎭 Animate Pins</button>'
    '<button type="button" id="pp-toggle-mesh" title="Show/hide deformable wireframe mesh">🕸 Mesh</button>'
    '<button type="button" id="pp-auto-rig" title="Add starter body pins (Head, Shoulders, Elbows, Hands, Hips)">👤 Body Rig</button>'
    '<button type="button" id="pp-reset-pose" title="Reset pin offsets to rest pose at current frame">↺ Reset Pose</button>'
    '<span style="color:var(--muted);margin-left:auto" id="pp-hint">Click canvas to place pins</span>'
    '</div>\n<div class="cw" id="cw"><canvas id="cv"'
)

# 3. Extend findKfProp, getPropDefault, newP for pin.* keyframe channels
OLD_FINDKF = "function findKfProp(key){for(var i=0;i<PROPS.length;i++)if(PROPS[i][0]===key)return PROPS[i];for(var j=0;j<FX_PROPS.length;j++)if(FX_PROPS[j][0]===key)return FX_PROPS[j];return null}"
NEW_FINDKF = """function findKfProp(key){
  for(var i=0;i<PROPS.length;i++)if(PROPS[i][0]===key)return PROPS[i];
  for(var j=0;j<FX_PROPS.length;j++)if(FX_PROPS[j][0]===key)return FX_PROPS[j];
  if(key&&key.indexOf('pin.')===0){
    var pts=key.split('.'),pid=+pts[1],ax=pts[2];
    var sc=ax==='r'?1:100,unit=ax==='r'?'°':'%',minV=ax==='r'?-180:-50,maxV=ax==='r'?180:150;
    var lbl='Pin '+pid+' '+(ax==='r'?'Rot':ax.toUpperCase());
    var curC=typeof byId==='function'&&typeof PRJ!=='undefined'?byId(PRJ.sel):null;
    if(curC&&curC.P&&curC.P.pins){
      var pObj=curC.P.pins.filter(function(q){return q.id===pid;})[0];
      if(pObj)lbl=pObj.name+' '+(ax==='r'?'Rot':ax.toUpperCase());
    }
    return [key,lbl,unit,sc,minV,maxV,0];
  }
  return null;
}"""
patch("Extend findKfProp for pin.* properties", OLD_FINDKF, NEW_FINDKF)

OLD_GETDEF = """function getPropDefault(c,p){
  if(p.indexOf('fx.')===0){
    var k=p.slice(3);
    if(c.P&&c.P.fx&&c.P.fx[k]!==undefined)return c.P.fx[k];
    var fp=findKfProp(p);return fp?fp[6]:0;
  }
  return c.tf?c.tf[p]:0;
}"""
NEW_GETDEF = """function getPropDefault(c,p){
  if(p.indexOf('fx.')===0){
    var k=p.slice(3);
    if(c.P&&c.P.fx&&c.P.fx[k]!==undefined)return c.P.fx[k];
    var fp=findKfProp(p);return fp?fp[6]:0;
  }
  if(p.indexOf('pin.')===0){
    var pts=p.split('.'),pid=+pts[1],ax=pts[2];
    var pins=(c.P&&c.P.pins)||[];
    for(var i=0;i<pins.length;i++){
      if(pins[i].id===pid){
        if(ax==='x')return pins[i].x!==undefined?pins[i].x:pins[i].rx;
        if(ax==='y')return pins[i].y!==undefined?pins[i].y:pins[i].ry;
        return pins[i].rot||0;
      }
    }
    return 0;
  }
  return c.tf?c.tf[p]:0;
}"""
patch("Extend getPropDefault for pin.* properties", OLD_GETDEF, NEW_GETDEF)

OLD_NEWP_LINE = "function newP(id){var p=Object.assign({tpl:id,tag:'',num:'',head:'',sub:'',data:'',col:{},fx:{blur:0,brightness:100,contrast:100,hue:0,saturate:100},bgm:TPL[id].bg,fmt:'1920x1080'},TPL[id].s);return p}"
NEW_NEWP_LINE = "function newP(id){var p=Object.assign({tpl:id,tag:'',num:'',head:'',sub:'',data:'',col:{},fx:{blur:0,brightness:100,contrast:100,hue:0,saturate:100},bgm:TPL[id].bg,fmt:'1920x1080'},TPL[id].s);if(Array.isArray(p.pins))p.pins=JSON.parse(JSON.stringify(p.pins));return p}"
patch("Clone pins array in newP()", OLD_NEWP_LINE, NEW_NEWP_LINE)

# 4. Puppet Pin timeline diamond styling (.kfd-pin)
OLD_KD_META = "var isFx=p.indexOf('fx.')===0;c.kf[p].forEach(function(k){var isAtPH=Math.abs((c.start+k.t)-PH)<0.03;kd+='<b class=\"kfd'+(isFx?' kfd-fx':'')"
NEW_KD_META = "var isFx=p.indexOf('fx.')===0,isPin=p.indexOf('pin.')===0;c.kf[p].forEach(function(k){var isAtPH=Math.abs((c.start+k.t)-PH)<0.03;kd+='<b class=\"kfd'+(isFx?' kfd-fx':isPin?' kfd-pin':'')"
patch("Mark pin.* diamonds with kfd-pin class", OLD_KD_META, NEW_KD_META)

# 5. Puppet Pin Render & MLS Warping Engine + Canvas Interaction IIFE
PUPPET_IIFE = r"""
/* ═══════════════ Puppet Pin / Mesh Warping Engine ═══════════════ */
(function(){
  /* Image fit rectangle inside canvas W x H */
  function puppetImgRect(img, w, h, fitMode){
    if(!img) return {dx:w*0.1, dy:h*0.1, dw:w*0.8, dh:h*0.8, iw:800, ih:800};
    var iw = img.naturalWidth || img.width || 800;
    var ih = img.naturalHeight || img.height || 800;
    var d = vfit(iw, ih, w, h, fitMode || 'contain');
    return {dx:(w-d[0])/2, dy:(h-d[1])/2, dw:d[0], dh:d[1], iw:iw, ih:ih};
  }

  /* Evaluate pin positions & rotations at clip local time lt */
  function evalPins(c, PObj, lt){
    var pins = (PObj && PObj.pins) || [];
    var spd = (PObj && PObj.pinSpeed) ? PObj.pinSpeed : 1;
    var tEval = lt * spd;
    if(PObj && PObj.pinLoop && c && c.kf){
      var maxT = 0;
      Object.keys(c.kf).forEach(function(k){
        if(k.indexOf('pin.')===0 && c.kf[k].length){
          var last = c.kf[k][c.kf[k].length-1].t;
          if(last > maxT) maxT = last;
        }
      });
      if(maxT > 0.05) tEval = tEval % maxT;
    }
    return pins.map(function(pin){
      var x = (c && c.kf && c.kf['pin.'+pin.id+'.x'] && c.kf['pin.'+pin.id+'.x'].length)
        ? ev(c, 'pin.'+pin.id+'.x', tEval) : (pin.x !== undefined ? pin.x : pin.rx);
      var y = (c && c.kf && c.kf['pin.'+pin.id+'.y'] && c.kf['pin.'+pin.id+'.y'].length)
        ? ev(c, 'pin.'+pin.id+'.y', tEval) : (pin.y !== undefined ? pin.y : pin.ry);
      var r = (c && c.kf && c.kf['pin.'+pin.id+'.r'] && c.kf['pin.'+pin.id+'.r'].length)
        ? ev(c, 'pin.'+pin.id+'.r', tEval) : (pin.rot || 0);
      return {id:pin.id, name:pin.name, rx:pin.rx, ry:pin.ry, x:x, y:y, rot:r, pinned:!!pin.pinned};
    });
  }

  /* Moving Least Squares (MLS) Rigid 2D Deformation + Local Pin Rotation */
  function mlsDeform(vx, vy, evald, asp, stiffness){
    var n = evald.length;
    if(n === 0) return {x: vx, y: vy};

    /* Aspect-corrected vertex coordinate so rotations preserve proportions */
    var vxA = vx * asp, vyA = vy;

    if(n === 1){
      var p0 = evald[0];
      var dx = (vxA - p0.rx * asp), dy = (vyA - p0.ry);
      var ang = (p0.rot || 0) * Math.PI / 180;
      var ca = Math.cos(ang), sa = Math.sin(ang);
      var rxA = dx*ca - dy*sa + p0.x * asp;
      var ryA = dx*sa + dy*ca + p0.y;
      return {x: rxA / asp, y: ryA};
    }

    var alpha = stiffness || 2.2;
    var eps = 0.0005;
    var wSum = 0, pxStar = 0, pyStar = 0, qxStar = 0, qyStar = 0;
    var ws = new Array(n);

    for(var i=0; i<n; i++){
      var pi = evald[i];
      var ddx = vxA - pi.rx * asp, ddy = vyA - pi.ry;
      var d2 = ddx*ddx + ddy*ddy + eps;
      var wi = 1 / Math.pow(d2, alpha);
      ws[i] = wi;
      wSum += wi;
      pxStar += wi * (pi.rx * asp);
      pyStar += wi * pi.ry;
      qxStar += wi * (pi.x * asp);
      qyStar += wi * pi.y;
    }

    pxStar /= wSum; pyStar /= wSum;
    qxStar /= wSum; qyStar /= wSum;

    var ux = vxA - pxStar, uy = vyA - pyStar;
    var lenU = Math.hypot(ux, uy);

    var fx = 0, fy = 0;
    for(var j=0; j<n; j++){
      var pj = evald[j], wj = ws[j];
      var phx = pj.rx * asp - pxStar, phy = pj.ry - pyStar;
      var qhx = pj.x * asp - qxStar,  qhy = pj.y - qyStar;
      var c1 = phx * ux + phy * uy;
      var c2 = -phy * ux + phx * uy;
      fx += wj * (qhx * c1 - qhy * c2);
      fy += wj * (qhy * c1 + qhx * c2);
    }

    var lenF = Math.hypot(fx, fy);
    if(lenF > 1e-8 && lenU > 1e-8){
      var s = lenU / lenF;
      fx *= s; fy *= s;
    } else {
      fx = ux; fy = uy;
    }

    var resX = fx + qxStar;
    var resY = fy + qyStar;

    /* Blend any per-pin local rotations smoothly around each rotated pin */
    for(var k=0; k<n; k++){
      var pk = evald[k];
      if(!pk.rot || Math.abs(pk.rot) < 0.01) continue;
      var angK = pk.rot * Math.PI / 180;
      var ck = Math.cos(angK), sk = Math.sin(angK);
      var qkx = pk.x * asp, qky = pk.y;
      var relX = resX - qkx, relY = resY - qky;
      var rotX = qkx + relX*ck - relY*sk;
      var rotY = qky + relX*sk + relY*ck;
      var infl = ws[k] / wSum;
      resX += (rotX - resX) * infl;
      resY += (rotY - resY) * infl;
    }

    return {x: resX / asp, y: resY};
  }

  /* Draw exact affine textured triangle with tiny centroid expansion to eliminate subpixel seams */
  function drawTexTri(ctx, img, sx0, sy0, sx1, sy1, sx2, sy2, dx0, dy0, dx1, dy1, dx2, dy2){
    var ux = sx1 - sx0, uy = sy1 - sy0;
    var vx = sx2 - sx0, vy = sy2 - sy0;
    var det = ux * vy - vx * uy;
    if(Math.abs(det) < 1e-6) return;

    var d1x = dx1 - dx0, d1y = dy1 - dy0;
    var d2x = dx2 - dx0, d2y = dy2 - dy0;

    var a = (d1x * vy - d2x * uy) / det;
    var b = (d1y * vy - d2y * uy) / det;
    var c = (-d1x * vx + d2x * ux) / det;
    var d = (-d1y * vx + d2y * ux) / det;
    var e = dx0 - a * sx0 - c * sy0;
    var f = dy0 - b * sx0 - d * sy0;

    /* Expand clip triangle by 0.65px from centroid to prevent hairline gaps */
    var cx = (dx0 + dx1 + dx2) / 3, cy = (dy0 + dy1 + dy2) / 3;
    function exp(px, py){
      var lx = px - cx, ly = py - cy, l = Math.hypot(lx, ly) || 1;
      return [px + (lx / l) * 0.65, py + (ly / l) * 0.65];
    }
    var e0 = exp(dx0, dy0), e1 = exp(dx1, dy1), e2 = exp(dx2, dy2);

    ctx.save();
    ctx.beginPath();
    ctx.moveTo(e0[0], e0[1]);
    ctx.lineTo(e1[0], e1[1]);
    ctx.lineTo(e2[0], e2[1]);
    ctx.closePath();
    ctx.clip();
    ctx.transform(a, b, c, d, e, f);
    ctx.drawImage(img, 0, 0);
    ctx.restore();
  }

  /* Build deformed grid points for current frame */
  function buildDeformedGrid(PObj, c, lt, rect){
    var G = Math.max(6, Math.min(28, PObj.gridSize || 16));
    var evald = evalPins(c, PObj, lt);
    var asp = rect.dw / (rect.dh || 1);
    var stiff = PObj.stiffness || 2.2;
    var grid = [];
    for(var gy=0; gy<=G; gy++){
      var row = [];
      var ny = gy / G;
      for(var gx=0; gx<=G; gx++){
        var nx = gx / G;
        var def = mlsDeform(nx, ny, evald, asp, stiff);
        row.push({
          sx: nx * rect.iw, sy: ny * rect.ih,
          dx: rect.dx + def.x * rect.dw, dy: rect.dy + def.y * rect.dh
        });
      }
      grid.push(row);
    }
    return {grid:grid, G:G, evald:evald};
  }

  TPL.puppet = {
    n: 'Puppet pin warp',
    dur: 5.0,
    f: 'photo',
    bg: 'clear',
    s: { fit:'contain', gridSize:16, stiffness:2.2, showMesh:true, showPins:true, pinSpeed:1.0, pinLoop:false, autoKey:true, pins:[], nid:1, selPin:null, mode:'place' },
    d: 'Upload any photo, place pins on joints or parts, and animate them smoothly with keyframes.'
  };

  SC.puppet = function(t, D){
    var img = P.img || null;
    if(!img){
      x.save();
      x.fillStyle = '#18181C';
      x.strokeStyle = 'rgba(200,242,58,0.4)';
      x.lineWidth = 2*u;
      x.fillRect(W*0.15, H*0.15, W*0.7, H*0.7);
      x.strokeRect(W*0.15, H*0.15, W*0.7, H*0.7);
      x.fillStyle = '#E879F9';
      x.font = '700 '+(28*u)+'px sans-serif';
      x.textAlign = 'center'; x.textBaseline = 'middle';
      x.fillText('🎭 Puppet Pin Warp', W/2, H/2 - 22*u);
      x.fillStyle = '#9BAD9C';
      x.font = (18*u)+'px sans-serif';
      x.fillText('Upload a photo in Inspector (or convert an Image clip)', W/2, H/2 + 20*u);
      x.restore();
      return;
    }

    var activeClip = null;
    if(typeof PRJ !== 'undefined' && PRJ.clips){
      for(var i=0; i<PRJ.clips.length; i++){
        if(PRJ.clips[i].P === P){ activeClip = PRJ.clips[i]; break; }
      }
    }
    var lt = activeClip ? Math.max(0, t - activeClip.trim) : t;
    var rect = puppetImgRect(img, W, H, P.fit || 'contain');
    var built = buildDeformedGrid(P, activeClip, lt, rect);
    var grid = built.grid, G = built.G;

    for(var gy=0; gy<G; gy++){
      for(var gx=0; gx<G; gx++){
        var tl = grid[gy][gx], tr = grid[gy][gx+1];
        var bl = grid[gy+1][gx], br = grid[gy+1][gx+1];
        drawTexTri(x, img, tl.sx,tl.sy, tr.sx,tr.sy, br.sx,br.sy, tl.dx,tl.dy, tr.dx,tr.dy, br.dx,br.dy);
        drawTexTri(x, img, tl.sx,tl.sy, br.sx,br.sy, bl.sx,bl.sy, tl.dx,tl.dy, br.dx,br.dy, bl.dx,bl.dy);
      }
    }
  };

  ORD.push('puppet');

  /* Expose helpers for interactive overlay & testing */
  window.PUPPET = {
    imgRect: puppetImgRect,
    evalPins: evalPins,
    mlsDeform: mlsDeform,
    buildDeformedGrid: buildDeformedGrid,
    drawOverlay: function(c2, w, h, t){
      var c = typeof byId==='function' ? byId(PRJ.sel) : null;
      if(!c || c.kind!=='anim' || !c.P || c.P.tpl!=='puppet') return;
      if(t < c.start - 1e-6 || t >= c.start + c.dur) return;
      if(c.P.showPins === false && !c.P.showMesh) return;

      var lt = t - c.start;
      var rect = puppetImgRect(c.P.img, w, h, c.P.fit || 'contain');
      var tf = {x:ev(c,'x',lt), y:ev(c,'y',lt), s:ev(c,'s',lt), r:ev(c,'r',lt)};
      var built = buildDeformedGrid(c.P, c, lt, rect);
      var grid = built.grid, G = built.G, evald = built.evald;

      c2.save();
      c2.translate(w/2 + tf.x/100*w, h/2 + tf.y/100*h);
      c2.rotate(tf.r * Math.PI / 180);
      c2.scale(tf.s, tf.s);
      c2.translate(-w/2, -h/2);

      /* Optional wireframe mesh (only in editor preview!) */
      if(c.P.showMesh){
        c2.strokeStyle = 'rgba(56,189,248,0.28)';
        c2.lineWidth = 1;
        c2.beginPath();
        for(var gy=0; gy<=G; gy++){
          for(var gx=0; gx<G; gx++){
            c2.moveTo(grid[gy][gx].dx, grid[gy][gx].dy);
            c2.lineTo(grid[gy][gx+1].dx, grid[gy][gx+1].dy);
          }
        }
        for(var gx2=0; gx2<=G; gx2++){
          for(var gy2=0; gy2<G; gy2++){
            c2.moveTo(grid[gy2][gx2].dx, grid[gy2][gx2].dy);
            c2.lineTo(grid[gy2+1][gx2].dx, grid[gy2+1][gx2].dy);
          }
        }
        c2.stroke();
      }

      /* Draw pins */
      if(c.P.showPins !== false){
        var isPlace = (c.P.mode === 'place');
        evald.forEach(function(p){
          var px = rect.dx + (isPlace ? p.rx : p.x) * rect.dw;
          var py = rect.dy + (isPlace ? p.ry : p.y) * rect.dh;
          var rx = rect.dx + p.rx * rect.dw;
          var ry = rect.dy + p.ry * rect.dh;
          var isSel = (c.P.selPin === p.id);

          /* Rest-to-deformed tether line */
          if(!isPlace && Math.hypot(px-rx, py-ry) > 2){
            c2.save();
            c2.setLineDash([4,4]);
            c2.strokeStyle = 'rgba(232,121,249,0.55)';
            c2.lineWidth = 1.5;
            c2.beginPath(); c2.moveTo(rx, ry); c2.lineTo(px, py); c2.stroke();
            c2.fillStyle = 'rgba(255,255,255,0.4)';
            c2.beginPath(); c2.arc(rx, ry, 3, 0, Math.PI*2); c2.fill();
            c2.restore();
          }

          /* Pin head */
          c2.beginPath();
          c2.arc(px, py, isSel ? 9 : 7, 0, Math.PI*2);
          c2.fillStyle = isSel ? '#C8F23A' : '#E879F9';
          c2.fill();
          c2.lineWidth = 2;
          c2.strokeStyle = '#0A0A0C';
          c2.stroke();

          /* Rotation handle stem when selected in animate mode */
          if(isSel && !isPlace){
            var rRad = ((p.rot||0) - 90) * Math.PI / 180;
            var hx = px + Math.cos(rRad)*26, hy = py + Math.sin(rRad)*26;
            c2.beginPath(); c2.moveTo(px, py); c2.lineTo(hx, hy);
            c2.strokeStyle = '#C8F23A'; c2.lineWidth = 2; c2.stroke();
            c2.beginPath(); c2.arc(hx, hy, 5, 0, Math.PI*2);
            c2.fillStyle = '#38BDF8'; c2.fill();
            c2.strokeStyle = '#0A0A0C'; c2.lineWidth = 1.5; c2.stroke();
          }

          /* Pin label */
          c2.font = '700 11px sans-serif';
          c2.fillStyle = 'rgba(10,10,12,0.8)';
          var tw = c2.measureText(p.name).width + 8;
          c2.fillRect(px + 11, py - 9, tw, 16);
          c2.fillStyle = isSel ? '#C8F23A' : '#F2F5EA';
          c2.textBaseline = 'middle';
          c2.fillText(p.name, px + 15, py - 1);
        });
      }
      c2.restore();
    },
    addBodyRig: function(c){
      if(!c||!c.P)return;
      var rig = [
        {name:'Head',       rx:0.50, ry:0.15},
        {name:'Chest',      rx:0.50, ry:0.35},
        {name:'Shoulder L', rx:0.36, ry:0.32},
        {name:'Elbow L',    rx:0.25, ry:0.48},
        {name:'Hand L',     rx:0.18, ry:0.63},
        {name:'Shoulder R', rx:0.64, ry:0.32},
        {name:'Elbow R',    rx:0.75, ry:0.48},
        {name:'Hand R',     rx:0.82, ry:0.63},
        {name:'Hips',       rx:0.50, ry:0.58}
      ];
      c.P.nid = c.P.nid || 1;
      rig.forEach(function(item){
        var id = c.P.nid++;
        c.P.pins.push({id:id, name:item.name, rx:item.rx, ry:item.ry, x:item.rx, y:item.ry, rot:0});
      });
      if(!c.P.selPin && c.P.pins.length) c.P.selPin = c.P.pins[0].id;
      c.P.mode = 'animate';
      DIRTY = true; layout(); renderProps();
    }
  };

  /* ── Canvas pointer interaction for placing & dragging puppet pins ── */
  var pinDrag = null;
  function canvasToImgCoords(e, c, lt){
    var r = cv.getBoundingClientRect();
    var cx = (e.clientX - r.left) * (cv.width / r.width);
    var cy = (e.clientY - r.top)  * (cv.height / r.height);
    var tf = {x:ev(c,'x',lt), y:ev(c,'y',lt), s:ev(c,'s',lt)||1, r:ev(c,'r',lt)};
    var px = cx - (cv.width/2 + tf.x/100*cv.width);
    var py = cy - (cv.height/2 + tf.y/100*cv.height);
    var ang = -tf.r * Math.PI / 180;
    var ux = (px*Math.cos(ang) - py*Math.sin(ang)) / tf.s + cv.width/2;
    var uy = (px*Math.sin(ang) + py*Math.cos(ang)) / tf.s + cv.height/2;
    var rect = puppetImgRect(c.P.img, cv.width, cv.height, c.P.fit || 'contain');
    return {
      cx: cx, cy: cy, ux: ux, uy: uy, rect: rect,
      nx: (ux - rect.dx) / rect.dw,
      ny: (uy - rect.dy) / rect.dh
    };
  }

  cv.addEventListener('pointerdown', function(e){
    var c = typeof byId==='function' ? byId(PRJ.sel) : null;
    if(!c || c.kind!=='anim' || !c.P || c.P.tpl!=='puppet') return;
    if(PH < c.start - 1e-6 || PH >= c.start + c.dur) return;
    var lt = PH - c.start;
    var pt = canvasToImgCoords(e, c, lt);
    var evald = evalPins(c, c.P, lt);
    var isPlace = (c.P.mode === 'place');

    /* Check rotation handle on selected pin first */
    if(!isPlace && c.P.selPin){
      var sp = evald.filter(function(q){return q.id===c.P.selPin;})[0];
      if(sp){
        var spx = pt.rect.dx + sp.x * pt.rect.dw, spy = pt.rect.dy + sp.y * pt.rect.dh;
        var rRad = ((sp.rot||0) - 90) * Math.PI / 180;
        var hx = spx + Math.cos(rRad)*26, hy = spy + Math.sin(rRad)*26;
        if(Math.hypot(pt.ux - hx, pt.uy - hy) <= 12){
          pinDrag = {mode:'rot', id:c.id, pinId:sp.id};
          cv.setPointerCapture(e.pointerId);
          return;
        }
      }
    }

    /* Check existing pin hit */
    for(var i=evald.length-1; i>=0; i--){
      var p = evald[i];
      var ppx = pt.rect.dx + (isPlace ? p.rx : p.x) * pt.rect.dw;
      var ppy = pt.rect.dy + (isPlace ? p.ry : p.y) * pt.rect.dh;
      if(Math.hypot(pt.ux - ppx, pt.uy - ppy) <= 15){
        c.P.selPin = p.id;
        pinDrag = {mode: isPlace ? 'rest' : 'move', id:c.id, pinId:p.id};
        cv.setPointerCapture(e.pointerId);
        renderProps(); DIRTY = true;
        return;
      }
    }

    /* Place new pin if in Place mode */
    if(isPlace){
      c.P.nid = c.P.nid || 1;
      var newId = c.P.nid++;
      var nx = Math.max(-0.05, Math.min(1.05, pt.nx));
      var ny = Math.max(-0.05, Math.min(1.05, pt.ny));
      c.P.pins.push({id:newId, name:'Pin '+newId, rx:nx, ry:ny, x:nx, y:ny, rot:0});
      c.P.selPin = newId;
      pinDrag = {mode:'rest', id:c.id, pinId:newId};
      cv.setPointerCapture(e.pointerId);
      DIRTY = true; renderProps();
      say('Placed Pin '+newId+'. Switch to "Animate Pins" mode to bend & keyframe.');
    }
  });

  cv.addEventListener('pointermove', function(e){
    if(!pinDrag) return;
    var c = byId(pinDrag.id); if(!c||!c.P) return;
    var lt = Math.max(0, Math.min(c.dur, PH - c.start));
    var pt = canvasToImgCoords(e, c, lt);
    var pObj = c.P.pins.filter(function(q){return q.id===pinDrag.pinId;})[0];
    if(!pObj) return;

    if(pinDrag.mode === 'rest'){
      var nx = Math.max(-0.05, Math.min(1.05, pt.nx));
      var ny = Math.max(-0.05, Math.min(1.05, pt.ny));
      pObj.rx = nx; pObj.ry = ny;
      var kx = 'pin.'+pObj.id+'.x', ky = 'pin.'+pObj.id+'.y';
      if(!(c.kf[kx]&&c.kf[kx].length)) pObj.x = nx;
      if(!(c.kf[ky]&&c.kf[ky].length)) pObj.y = ny;
      DIRTY = true;
    } else if(pinDrag.mode === 'move'){
      var mx = Math.max(-0.3, Math.min(1.3, pt.nx));
      var my = Math.max(-0.3, Math.min(1.3, pt.ny));
      pObj.x = mx; pObj.y = my;
      var kx2 = 'pin.'+pObj.id+'.x', ky2 = 'pin.'+pObj.id+'.y';
      if(c.P.autoKey !== false || (c.kf[kx2]&&c.kf[kx2].length)){
        if(!(c.kf[kx2]&&c.kf[kx2].length) && lt > 0.03) addKey(c, kx2, 0, pObj.rx);
        if(!(c.kf[ky2]&&c.kf[ky2].length) && lt > 0.03) addKey(c, ky2, 0, pObj.ry);
        addKey(c, kx2, lt, mx);
        addKey(c, ky2, lt, my);
        layout();
      }
      DIRTY = true; refreshTF();
    } else if(pinDrag.mode === 'rot'){
      var curX = pt.rect.dx + ev(c,'pin.'+pObj.id+'.x',lt)*pt.rect.dw;
      var curY = pt.rect.dy + ev(c,'pin.'+pObj.id+'.y',lt)*pt.rect.dh;
      var deg = Math.atan2(pt.uy - curY, pt.ux - curX) * 180 / Math.PI + 90;
      while(deg > 180) deg -= 360;
      while(deg < -180) deg += 360;
      pObj.rot = deg;
      var kr = 'pin.'+pObj.id+'.r';
      if(c.P.autoKey !== false || (c.kf[kr]&&c.kf[kr].length)){
        if(!(c.kf[kr]&&c.kf[kr].length) && lt > 0.03) addKey(c, kr, 0, 0);
        addKey(c, kr, lt, deg);
        layout();
      }
      DIRTY = true; refreshTF();
    }
  });

  cv.addEventListener('pointerup', function(){
    if(pinDrag){ pinDrag = null; renderProps(); }
  });

  /* Wire #puppet-bar buttons */
  function wireBar(){
    var bar = $('puppet-bar'); if(!bar) return;
    $('pp-mode-place').onclick = function(){ var c=byId(PRJ.sel); if(c&&c.P&&c.P.tpl==='puppet'){c.P.mode='place';renderProps();DIRTY=true;} };
    $('pp-mode-anim').onclick  = function(){ var c=byId(PRJ.sel); if(c&&c.P&&c.P.tpl==='puppet'){c.P.mode='animate';renderProps();DIRTY=true;} };
    $('pp-toggle-mesh').onclick = function(){ var c=byId(PRJ.sel); if(c&&c.P&&c.P.tpl==='puppet'){c.P.showMesh=!c.P.showMesh;renderProps();DIRTY=true;} };
    $('pp-auto-rig').onclick   = function(){ var c=byId(PRJ.sel); if(c&&c.P&&c.P.tpl==='puppet'){window.PUPPET.addBodyRig(c);say('Added anatomical body pins! Drag any pin to animate.');} };
    $('pp-reset-pose').onclick = function(){
      var c=byId(PRJ.sel); if(!c||!c.P||c.P.tpl!=='puppet') return;
      var lt=Math.max(0,Math.min(c.dur,PH-c.start));
      c.P.pins.forEach(function(p){
        p.x=p.rx; p.y=p.ry; p.rot=0;
        var kx='pin.'+p.id+'.x', ky='pin.'+p.id+'.y', kr='pin.'+p.id+'.r';
        if(c.kf[kx]&&c.kf[kx].length) addKey(c,kx,lt,p.rx);
        if(c.kf[ky]&&c.kf[ky].length) addKey(c,ky,lt,p.ry);
        if(c.kf[kr]&&c.kf[kr].length) addKey(c,kr,lt,0);
      });
      layout(); renderProps(); DIRTY=true; say('Reset pose to rest position.');
    };
  }
  wireBar();
})();
"""

patch(
    "Inject Puppet Pin Warping Engine IIFE",
    "/* ---- start ---- */",
    PUPPET_IIFE + "\n/* ---- start ---- */"
)

# 6. Draw Puppet Pin overlay in compose() ONLY when rendering to preview canvas cv (never on export) and update #puppet-bar visibility
OLD_COMPOSE_FINALLY = "}finally{x=sx;W=sw;H=sh;u=su;P=sP}}"
NEW_COMPOSE_FINALLY = "}finally{if(oc===cv&&typeof window!=='undefined'&&window.PUPPET&&!PLAY){try{window.PUPPET.drawOverlay(c2,w,h,t)}catch(e){}}x=sx;W=sw;H=sh;u=su;P=sP}}"
patch("Draw puppet overlay on preview canvas only", OLD_COMPOSE_FINALLY, NEW_COMPOSE_FINALLY)

# 7. Puppet Pin Inspector Controls + Convert button on image clips + #puppet-bar sync in renderProps()
PUPPET_INSP = """
if(c.P.tpl==='puppet'){
  if(!c.P.pins)c.P.pins=[];
  var modeNow=c.P.mode||'place';
  h+='<div class="row2"><button type="button" id="pp-insp-place" class="'+(modeNow==='place'?'go':'')+'" style="padding:6px">📌 Place Pins</button><button type="button" id="pp-insp-anim" class="'+(modeNow==='animate'?'go':'')+'" style="padding:6px">🎭 Animate Pins</button></div>';
  h+='<div class="row2"><button type="button" id="pp-insp-rig">👤 Starter Body Rig</button><button type="button" id="pp-insp-wave">👋 Wave Selected Pin</button></div>';
  h+='<label style="display:flex;align-items:center;gap:8px;font-weight:500"><input type="checkbox" data-a="P.autoKey"'+(c.P.autoKey!==false?' checked':'')+'> Auto-keyframe pins when dragged</label>';
  h+='<div class="row2"><label style="display:flex;align-items:center;gap:6px;font-weight:500"><input type="checkbox" data-a="P.showMesh"'+(c.P.showMesh?' checked':'')+'> Show mesh</label><label style="display:flex;align-items:center;gap:6px;font-weight:500"><input type="checkbox" data-a="P.showPins"'+(c.P.showPins!==false?' checked':'')+'> Show pins</label></div>';
  h+='<div class="row2"><label>Fit<select data-a="P.fit"><option value="contain"'+(c.P.fit!=='cover'?' selected':'')+'>Contain (full)</option><option value="cover"'+(c.P.fit==='cover'?' selected':'')+'>Cover</option></select></label><label>Mesh density<select data-a="P.gridSize"><option value="12"'+(c.P.gridSize==12?' selected':'')+'>12×12 (Fast)</option><option value="16"'+(!c.P.gridSize||c.P.gridSize==16?' selected':'')+'>16×16 (Smooth)</option><option value="22"'+(c.P.gridSize==22?' selected':'')+'>22×22 (Ultra)</option></select></label></div>';
  h+='<div class="row2"><label>Rigidity ('+(c.P.stiffness||2.2)+')<input type="range" data-a="P.stiffness" data-n="1" min="1.2" max="4.0" step="0.1" value="'+(c.P.stiffness||2.2)+'"></label><label>Pin speed ('+(c.P.pinSpeed||1).toFixed(2)+'x)<input type="range" data-a="P.pinSpeed" data-n="1" min="0.25" max="3" step="0.05" value="'+(c.P.pinSpeed||1)+'"></label></div>';
  h+='<label style="display:flex;align-items:center;gap:8px;font-weight:500"><input type="checkbox" data-a="P.pinLoop"'+(c.P.pinLoop?' checked':'')+'> Loop pin keyframe cycle</label>';

  h+='<h2>Pins ('+c.P.pins.length+')</h2>';
  if(!c.P.pins.length){
    h+='<small class="hint">Click anywhere on the image preview to place pins (e.g. Shoulder, Elbow, Wrist, Hand, Head), or click <b>Starter Body Rig</b>.</small>';
  }else{
    h+='<div style="display:grid;gap:4px;max-height:140px;overflow:auto">';
    c.P.pins.forEach(function(p){
      var isS=(c.P.selPin===p.id);
      h+='<div class="pin-item'+(isS?' sel':'')+'" data-sel-pin="'+p.id+'"><span class="pin-dot"></span><span style="flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">'+esc(p.name)+'</span><button type="button" data-del-pin="'+p.id+'" style="padding:1px 6px;font-size:10px;border-color:var(--border)" title="Remove pin">✕</button></div>';
    });
    h+='</div>';
    var selP=c.P.pins.filter(function(p){return p.id===c.P.selPin;})[0]||c.P.pins[0];
    if(selP){
      c.P.selPin=selP.id;
      var ltPin=Math.max(0,Math.min(c.dur,PH-c.start));
      h+='<label>Selected pin name<input type="text" id="pp-pin-name" value="'+esc(selP.name)+'"></label>';
      [['x','Pin X (%)',100,-50,150],['y','Pin Y (%)',100,-50,150],['r','Pin Rot (°)',1,-180,180]].forEach(function(ax){
        var k='pin.'+selP.id+'.'+ax[0];
        var val=+(ev(c,k,ltPin)*ax[1]).toFixed(1);
        h+='<div class="kr"><span>'+ax[1===0?1:1]+'</span><input type="number" data-tf="'+k+'" min="'+ax[3]+'" max="'+ax[4]+'" step="1" value="'+val+'"><button data-kn="'+k+':-1">◀</button><button data-kf="'+k+'" title="Toggle keyframe">◆</button><button data-kn="'+k+':1">▶</button></div>';
      });
    }
  }
}"""

# Wait: notice `ax[1===0?1:1]` in the snippet above is simply `ax[1]` — let's keep it clean!
PUPPET_INSP = PUPPET_INSP.replace("ax[1===0?1:1]", "ax[1]")

patch(
    "Add Puppet Pin inspector section",
    "if(c.P.tpl==='pageturn'){",
    PUPPET_INSP + "\nif(c.P.tpl==='pageturn'){"
)

# Sync #puppet-bar inside renderProps()
patch(
    "Sync #puppet-bar visibility inside renderProps()",
    "el.innerHTML=h;refreshTF()}",
    """el.innerHTML=h;refreshTF();
  var ppBar=$('puppet-bar');
  if(ppBar){
    var isPP=!!(c&&c.kind==='anim'&&c.P&&c.P.tpl==='puppet');
    ppBar.classList.toggle('active',isPP);
    if(isPP){
      var mPl=$('pp-mode-place'),mAn=$('pp-mode-anim'),mMh=$('pp-toggle-mesh'),mHt=$('pp-hint');
      if(mPl)mPl.classList.toggle('on',(c.P.mode||'place')==='place');
      if(mAn)mAn.classList.toggle('on',c.P.mode==='animate');
      if(mMh)mMh.classList.toggle('on',!!c.P.showMesh);
      if(mHt)mHt.textContent=(c.P.mode==='animate'?'Drag pins to warp & animate • Drag blue dot to rotate':'Click image to place pins • Drag pins to position');
    }
  }
}"""
)

# Also hide #puppet-bar if no clip selected at top of renderProps
patch(
    "Hide #puppet-bar when no clip or non-puppet clip selected",
    "if(!c){el.innerHTML='<p class=\"hint\">Select a clip on the timeline",
    "if($('puppet-bar'))$('puppet-bar').classList.remove('active');if(!c){el.innerHTML='<p class=\"hint\">Select a clip on the timeline"
)

# Add "Convert to Puppet Pin Warp" button on image clips + click handler
patch(
    "Add Puppet Pin convert button on image clips",
    "Convert to Page Turn Reveal</button></div>'",
    "Convert to Page Turn Reveal</button></div>';if(c.kind==='image')h+='<div style=\"margin-top:8px\"><button type=\"button\" id=\"btn-convert-puppet\" class=\"hdr-btn\" style=\"width:100%;background:rgba(232,121,249,0.14);border:1px solid #E879F9;color:#E879F9;font-weight:700;padding:8px 10px;border-radius:6px;cursor:pointer;display:flex;align-items:center;justify-content:center;gap:6px\" title=\"Rig this image with Puppet Pins and animate parts independently\"><span>🎭</span> Convert to Puppet Pin Warp</button></div>'"
)

# Add handlers in $('props') input/change/click for pin controls
patch(
    "Extend refreshTF() for selected puppet pin channels",
    "  PROPS.concat(FX_PROPS).forEach(function(p){",
    "  var ppList=[];if(c.kind==='anim'&&c.P&&c.P.tpl==='puppet'&&c.P.selPin){ppList=[['pin.'+c.P.selPin+'.x','',100],['pin.'+c.P.selPin+'.y','',100],['pin.'+c.P.selPin+'.r','',1]];}\n  PROPS.concat(FX_PROPS).concat(ppList).forEach(function(p){"
)

OLD_PROPS_TF_EL = """  if(key.indexOf('fx.')===0){
    if(c.kf&&c.kf[key]&&c.kf[key].length){addKey(c,key,lt,v2/p2[3]);layout();}"""
NEW_PROPS_TF_EL = """  if(key.indexOf('pin.')===0){
    var ptsP=key.split('.'),pidP=+ptsP[1],axP=ptsP[2];
    var pObjP=(c.P&&c.P.pins||[]).filter(function(q){return q.id===pidP;})[0];
    if(pObjP){
      var valNorm=v2/p2[3];
      if(axP==='r')pObjP.rot=valNorm; else pObjP[axP]=valNorm;
      if((c.P.autoKey!==false)||(c.kf[key]&&c.kf[key].length)){
        if(!(c.kf[key]&&c.kf[key].length)&&lt>0.03)addKey(c,key,0,axP==='r'?0:pObjP['r'+axP]);
        addKey(c,key,lt,valNorm);layout();
      }
    }
  }else if(key.indexOf('fx.')===0){
    if(c.kf&&c.kf[key]&&c.kf[key].length){addKey(c,key,lt,v2/p2[3]);layout();}"""
patch("Handle pin.* numeric inputs in props input handler", OLD_PROPS_TF_EL, NEW_PROPS_TF_EL)

patch(
    "Handle pp-pin-name editing & P.gridSize/P.pinLoop/P.autoKey/P.showMesh/P.showPins",
    "if(t.id==='btc-intensity'){var lbl=$('btc-int-lbl');if(lbl)lbl.textContent=t.value;return;}",
    "if(t.id==='btc-intensity'){var lbl=$('btc-int-lbl');if(lbl)lbl.textContent=t.value;return;}\nif(t.id==='pp-pin-name'&&c.P&&c.P.pins){var spN=c.P.pins.filter(function(q){return q.id===c.P.selPin;})[0];if(spN){spN.name=t.value||'Pin '+spN.id;DIRTY=true;}return;}"
)

patch(
    "Convert gridSize to number on change",
    "if(t.dataset.a&&t.dataset.a.indexOf('P.')===0){DIRTY=true;",
    "if(t.dataset.a==='P.gridSize'||t.dataset.a==='P.pinLoop'||t.dataset.a==='P.autoKey'||t.dataset.a==='P.showMesh'||t.dataset.a==='P.showPins'||t.dataset.a==='P.fit'){if(t.dataset.a==='P.gridSize')c.P.gridSize=+t.value;if(t.type==='checkbox')setPath(c,t.dataset.a,t.checked);DIRTY=true;renderProps();return;}\nif(t.dataset.a&&t.dataset.a.indexOf('P.')===0){DIRTY=true;"
)

OLD_PT_CLICK = "if(b.id==='btn-convert-pageturn'){if(c.kind==='image'&&c.el){var imgEl3=c.el;c.kind='anim';c.name='PageTurn: '+c.name;c.P=newP('pageturn');c.P.img=imgEl3;c.dur=Math.max(c.dur,5.0);DIRTY=true;layout();renderProps();say('Converted to Page Turn Reveal!');return;}}"
NEW_PT_CLICK = OLD_PT_CLICK + """
if(b.id==='btn-convert-puppet'){if(c.kind==='image'&&c.el){var imgEl4=c.el;var oldFit=c.fit;c.kind='anim';c.name='Puppet: '+c.name;c.P=newP('puppet');c.P.img=imgEl4;c.P.fit=oldFit||'contain';c.dur=Math.max(c.dur,4.0);DIRTY=true;layout();renderProps();say('Converted to Puppet Pin Warp! Click the canvas to place pins.');return;}}
if(b.id==='pp-insp-place'){c.P.mode='place';renderProps();DIRTY=true;return;}
if(b.id==='pp-insp-anim'){c.P.mode='animate';renderProps();DIRTY=true;return;}
if(b.id==='pp-insp-rig'){window.PUPPET.addBodyRig(c);say('Added starter body pins! Switch to Animate Pins and drag any pin.');return;}
if(b.id==='pp-insp-wave'){
  var wp=(c.P.pins||[]).filter(function(q){return q.id===c.P.selPin;})[0]||c.P.pins[0];
  if(!wp){say('Place or select a pin first to add a wave motion.');return;}
  var kxW='pin.'+wp.id+'.x', kyW='pin.'+wp.id+'.y';
  delete c.kf[kxW]; delete c.kf[kyW];
  var cyc=Math.min(1.6,c.dur), d0=0.06;
  addKey(c,kxW,0,wp.rx,'smooth');addKey(c,kyW,0,wp.ry,'smooth');
  addKey(c,kxW,cyc*0.25,wp.rx-d0,'smooth');addKey(c,kyW,cyc*0.25,wp.ry-0.06,'smooth');
  addKey(c,kxW,cyc*0.50,wp.rx+d0,'smooth');addKey(c,kyW,cyc*0.50,wp.ry-0.09,'smooth');
  addKey(c,kxW,cyc*0.75,wp.rx-d0,'smooth');addKey(c,kyW,cyc*0.75,wp.ry-0.05,'smooth');
  addKey(c,kxW,cyc,wp.rx,'smooth');addKey(c,kyW,cyc,wp.ry,'smooth');
  c.P.pinLoop=true; c.P.mode='animate';
  layout();renderProps();DIRTY=true;say('Added looping wave animation to '+wp.name+'!');return;
}
if(b.dataset.delPin){
  e.stopPropagation();
  var delId=+b.dataset.delPin;
  c.P.pins=(c.P.pins||[]).filter(function(q){return q.id!==delId;});
  if(c.kf){delete c.kf['pin.'+delId+'.x'];delete c.kf['pin.'+delId+'.y'];delete c.kf['pin.'+delId+'.r'];}
  if(c.P.selPin===delId)c.P.selPin=c.P.pins[0]?c.P.pins[0].id:null;
  layout();renderProps();DIRTY=true;say('Deleted pin.');return;
}"""
patch("Add Puppet Pin click handlers in props", OLD_PT_CLICK, NEW_PT_CLICK)

# Also allow clicking a .pin-item div in props to select that pin
patch(
    "Allow clicking pin list items to select pin",
    "var c=byId(PRJ.sel),b=e.target.closest('button');if(!c||!b)return;",
    "var c=byId(PRJ.sel);if(!c)return;var pinEl=e.target.closest('[data-sel-pin]');if(pinEl&&!e.target.closest('[data-del-pin]')&&c.P&&c.P.tpl==='puppet'){c.P.selPin=+pinEl.dataset.selPin;renderProps();DIRTY=true;return;}var b=e.target.closest('button');if(!b)return;"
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
    print("\n✅ All Puppet Pin patches applied cleanly!")

