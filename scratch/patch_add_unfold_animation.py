import re
import sys

HTML_FILE = "Tech Unwind – Editor (3).html"

with open(HTML_FILE, "r", encoding="utf-8") as f:
    content = f.read()

# 1. Target for TPL.unfold and SC.unfold
# Right before ORD.push('storytitle','weeklyintro','divider','chapter','sourcetag','endcard','callouts','quotecard')})();
target_ord = "ORD.push('storytitle','weeklyintro','divider','chapter','sourcetag','endcard','callouts','quotecard')})();"

if target_ord not in content:
    print("ERROR: target_ord not found in HTML file!")
    sys.exit(1)

unfold_code = """
/* ===== 3D FOLDED PAPER UNFOLD REVEAL ANIMATION ENGINE ===== */
(function(){

var cachedPoster = null;

function getUnfoldFallbackPoster(){
  if(cachedPoster) return cachedPoster;
  try {
    // Check if an existing image clip is available
    if(window.PRJ && PRJ.clips){
      for(var i=0; i<PRJ.clips.length; i++){
        if(PRJ.clips[i].kind === 'image' && PRJ.clips[i].el && (PRJ.clips[i].el.naturalWidth || PRJ.clips[i].el.width)){
          return PRJ.clips[i].el;
        }
      }
    }
    // Check if NVIDIA_ASSETS has an image
    if(window.NVIDIA_ASSETS && NVIDIA_ASSETS.images){
      var keys = Object.keys(NVIDIA_ASSETS.images);
      if(keys.length > 0 && window._nvidiaImgCache && window._nvidiaImgCache[keys[0]]){
        return window._nvidiaImgCache[keys[0]];
      }
    }
  } catch(e){}

  // Generate a beautiful, crisp editorial Tech Unwind poster on offscreen canvas
  var pc = document.createElement('canvas');
  pc.width = 1600;
  pc.height = 1000;
  var pg = pc.getContext('2d');
  
  // Paper stock background
  pg.fillStyle = '#F4F2E6';
  pg.fillRect(0, 0, 1600, 1000);
  
  // Outer border & frame
  pg.strokeStyle = '#0D2B1D';
  pg.lineWidth = 14;
  pg.strokeRect(36, 36, 1600 - 72, 1000 - 72);
  pg.lineWidth = 2;
  pg.strokeRect(48, 48, 1600 - 96, 1000 - 96);
  
  // Top masthead
  pg.fillStyle = '#0D2B1D';
  pg.font = '900 24px Archivo, "Arial Black", sans-serif';
  pg.fillText('TECH UNWIND  •  SPECIAL EDITION ARCHIVE  •  VOL. 24', 68, 92);
  pg.font = '700 18px Archivo, sans-serif';
  pg.textAlign = 'right';
  pg.fillText('FIELD REPORT № 408', 1600 - 68, 92);
  pg.textAlign = 'left';
  
  // Separator rule
  pg.strokeStyle = '#0D2B1D';
  pg.lineWidth = 3;
  pg.beginPath();
  pg.moveTo(68, 114);
  pg.lineTo(1600 - 68, 114);
  pg.stroke();
  
  // Giant main title
  pg.fillStyle = '#0D2B1D';
  pg.font = '900 134px Archivo, "Arial Black", sans-serif';
  pg.fillText('UNWOUND', 68, 250);
  
  // Accent badge
  pg.fillStyle = '#C8F23A';
  pg.fillRect(820, 150, 240, 56);
  pg.fillStyle = '#0D2B1D';
  pg.font = '900 22px Archivo, sans-serif';
  pg.fillText('HARDWARE // AI', 840, 186);
  
  // Subtitle
  pg.font = 'italic 400 36px Newsreader, Georgia, serif';
  pg.fillStyle = '#1E6046';
  pg.fillText('The architecture of next-generation silicon, deconstructed and explained.', 68, 310);
  
  // Central graphic block
  pg.fillStyle = '#0D2B1D';
  pg.fillRect(68, 350, 1600 - 136, 480);
  
  // Circuit diagram / geometric illustration
  pg.strokeStyle = '#C8F23A';
  pg.lineWidth = 4;
  pg.strokeRect(120, 395, 340, 390);
  pg.strokeRect(520, 395, 520, 390);
  pg.strokeRect(1100, 395, 380, 390);
  
  // Glowing silicon core
  var gr = pg.createRadialGradient(780, 590, 20, 780, 590, 220);
  gr.addColorStop(0, 'rgba(200, 242, 58, 0.9)');
  gr.addColorStop(0.5, 'rgba(47, 138, 99, 0.4)');
  gr.addColorStop(1, 'rgba(13, 43, 29, 0)');
  pg.fillStyle = gr;
  pg.beginPath();
  pg.arc(780, 590, 220, 0, Math.PI * 2);
  pg.fill();
  
  pg.strokeStyle = '#F2F5EA';
  pg.lineWidth = 2;
  pg.beginPath();
  pg.arc(780, 590, 120, 0, Math.PI * 2);
  pg.stroke();
  pg.beginPath();
  pg.arc(780, 590, 60, 0, Math.PI * 2);
  pg.stroke();
  
  pg.fillStyle = '#C8F23A';
  pg.font = '900 28px Archivo, sans-serif';
  pg.textAlign = 'center';
  pg.fillText('4nm NEURAL ENGINE', 780, 598);
  pg.textAlign = 'left';
  
  // Bottom footer: barcode & labels
  pg.fillStyle = '#0D2B1D';
  pg.fillRect(68, 856, 1600 - 136, 4);
  pg.font = '700 18px Archivo, monospace';
  pg.fillText('CLASSIFICATION: OPEN RELEASE', 68, 900);
  pg.fillText('SPECIFICATION: DIN-A4 PROPORTIONAL POSTER', 68, 928);
  
  // Barcode
  pg.fillStyle = '#0D2B1D';
  for(var b=0; b<44; b++){
    var bw = (b % 3 === 0) ? 7 : (b % 2 === 0) ? 4 : 2;
    var bx = 1350 + b * 5;
    pg.fillRect(bx, 874, bw, 62);
  }
  
  cachedPoster = pc;
  return pc;
}

function easeSpringDamped(p) {
  p = Math.max(0, Math.min(1, p));
  var ep = 1 - Math.pow(1 - p, 3);
  if (ep >= 0.86) {
    var s = (ep - 0.86) / 0.14;
    var bounce = Math.sin(s * Math.PI * 2.5) * Math.exp(-s * 3.6) * 0.045;
    ep = Math.min(1.0, ep + bounce);
  }
  return ep;
}

// 3D Panel projection along vertical hinge (X axis sweep)
function renderStripPanelX(img, sx, sy, sw, sh, hx, hy, pw, ph, ang, hingeDir, depthVal, creaseVal, paperStyle, showCrease) {
  var N = 24;
  var xc = W / 2, yc = H / 2;
  var dcam = 1500 * u;
  var dScale = 0.55 * depthVal;
  var facingBack = ang > (Math.PI / 2);

  for (var i = 0; i < N; i++) {
    var u0 = i / N, u1 = (i + 1) / N;
    var x3d_0 = hx + hingeDir * u0 * pw * Math.cos(ang);
    var z3d_0 = u0 * pw * Math.sin(ang) * dScale;
    var s0 = dcam / Math.max(10, dcam - z3d_0);
    var x2d_0 = xc + (x3d_0 - xc) * s0;
    var yt_0 = yc + (hy - yc) * s0;
    var yb_0 = yc + (hy + ph - yc) * s0;

    var x3d_1 = hx + hingeDir * u1 * pw * Math.cos(ang);
    var z3d_1 = u1 * pw * Math.sin(ang) * dScale;
    var s1 = dcam / Math.max(10, dcam - z3d_1);
    var x2d_1 = xc + (x3d_1 - xc) * s1;
    var yt_1 = yc + (hy - yc) * s1;
    var yb_1 = yc + (hy + ph - yc) * s1;

    var xmin = Math.min(x2d_0, x2d_1);
    var xmax = Math.max(x2d_0, x2d_1);
    var ws = xmax - xmin;
    if (ws < 0.2) continue;
    var yt = (yt_0 + yt_1) / 2;
    var yb = (yb_0 + yb_1) / 2;
    var hs = yb - yt;

    if (!facingBack) {
      var s_x = sx + (hingeDir > 0 ? u0 : (1 - u1)) * sw;
      var s_w = (u1 - u0) * sw;
      x.drawImage(img, s_x, sy, s_w, sh, xmin, yt, ws + 0.5, hs);
    } else {
      var pcol = paperStyle === 'kraft' ? '#CDB696' : paperStyle === 'white' ? '#FAFAFA' : paperStyle === 'dark' ? '#1B241F' : '#F6F4EB';
      x.fillStyle = pcol;
      x.fillRect(xmin, yt, ws + 0.5, hs);
      // Ghost print-through
      var rev_u0 = 1 - u1;
      var s_x_rev = sx + rev_u0 * sw;
      var s_w_rev = (u1 - u0) * sw;
      x.save();
      x.globalAlpha = 0.12;
      x.drawImage(img, s_x_rev, sy, s_w_rev, sh, xmin, yt, ws + 0.5, hs);
      x.restore();
    }

    // Directional shading
    var normX = hingeDir * Math.sin(ang);
    var normZ = Math.cos(ang);
    var dot = normX * (-0.4) + normZ * 0.8;
    if (dot > 0.25) {
      var hlA = Math.min(0.35, (dot - 0.25) * 0.4);
      x.fillStyle = 'rgba(255, 255, 255, ' + hlA + ')';
      x.fillRect(xmin, yt, ws + 0.5, hs);
    } else if (dot < -0.1) {
      var shA = Math.min(0.5, (-dot) * 0.45);
      x.fillStyle = 'rgba(0, 0, 0, ' + shA + ')';
      x.fillRect(xmin, yt, ws + 0.5, hs);
    }
  }

  if (showCrease && creaseVal > 0) {
    x.save();
    x.strokeStyle = 'rgba(0, 0, 0, ' + (0.35 * creaseVal) + ')';
    x.lineWidth = 1.5 * u;
    x.beginPath();
    x.moveTo(hx, hy);
    x.lineTo(hx, hy + ph);
    x.stroke();
    x.strokeStyle = 'rgba(255, 255, 255, ' + (0.25 * creaseVal) + ')';
    x.lineWidth = 1.0 * u;
    x.beginPath();
    x.moveTo(hx + 1.2 * u, hy);
    x.lineTo(hx + 1.2 * u, hy + ph);
    x.stroke();
    x.restore();
  }
}

// 3D Panel projection along horizontal hinge (Y axis sweep)
function renderStripPanelY(img, sx, sy, sw, sh, hx, hy, pw, ph, ang, hingeDir, depthVal, creaseVal, paperStyle, showCrease) {
  var N = 24;
  var xc = W / 2, yc = H / 2;
  var dcam = 1500 * u;
  var dScale = 0.55 * depthVal;
  var facingBack = ang > (Math.PI / 2);

  for (var i = 0; i < N; i++) {
    var v0 = i / N, v1 = (i + 1) / N;
    var y3d_0 = hy + hingeDir * v0 * ph * Math.cos(ang);
    var z3d_0 = v0 * ph * Math.sin(ang) * dScale;
    var s0 = dcam / Math.max(10, dcam - z3d_0);
    var y2d_0 = yc + (y3d_0 - yc) * s0;
    var xl_0 = xc + (hx - xc) * s0;
    var xr_0 = xc + (hx + pw - xc) * s0;

    var y3d_1 = hy + hingeDir * v1 * ph * Math.cos(ang);
    var z3d_1 = v1 * ph * Math.sin(ang) * dScale;
    var s1 = dcam / Math.max(10, dcam - z3d_1);
    var y2d_1 = yc + (y3d_1 - yc) * s1;
    var xl_1 = xc + (hx - xc) * s1;
    var xr_1 = xc + (hx + pw - xc) * s1;

    var ymin = Math.min(y2d_0, y2d_1);
    var ymax = Math.max(y2d_0, y2d_1);
    var hs = ymax - ymin;
    if (hs < 0.2) continue;
    var xl = (xl_0 + xl_1) / 2;
    var xr = (xr_0 + xr_1) / 2;
    var ws = xr - xl;

    if (!facingBack) {
      var s_y = sy + (hingeDir > 0 ? v0 : (1 - v1)) * sh;
      var s_h = (v1 - v0) * sh;
      x.drawImage(img, sx, s_y, sw, s_h, xl, ymin, ws, hs + 0.5);
    } else {
      var pcol = paperStyle === 'kraft' ? '#CDB696' : paperStyle === 'white' ? '#FAFAFA' : paperStyle === 'dark' ? '#1B241F' : '#F6F4EB';
      x.fillStyle = pcol;
      x.fillRect(xl, ymin, ws, hs + 0.5);
      // Ghost print-through
      var rev_v0 = 1 - v1;
      var s_y_rev = sy + rev_v0 * sh;
      var s_h_rev = (v1 - v0) * sh;
      x.save();
      x.globalAlpha = 0.12;
      x.drawImage(img, sx, s_y_rev, sw, s_h_rev, xl, ymin, ws, hs + 0.5);
      x.restore();
    }

    // Directional shading
    var normY = hingeDir * Math.sin(ang);
    var normZ = Math.cos(ang);
    var dot = normY * (-0.5) + normZ * 0.8;
    if (dot > 0.25) {
      var hlA = Math.min(0.35, (dot - 0.25) * 0.4);
      x.fillStyle = 'rgba(255, 255, 255, ' + hlA + ')';
      x.fillRect(xl, ymin, ws, hs + 0.5);
    } else if (dot < -0.1) {
      var shA = Math.min(0.5, (-dot) * 0.45);
      x.fillStyle = 'rgba(0, 0, 0, ' + shA + ')';
      x.fillRect(xl, ymin, ws, hs + 0.5);
    }
  }

  if (showCrease && creaseVal > 0) {
    x.save();
    x.strokeStyle = 'rgba(0, 0, 0, ' + (0.35 * creaseVal) + ')';
    x.lineWidth = 1.5 * u;
    x.beginPath();
    x.moveTo(hx, hy);
    x.lineTo(hx + pw, hy);
    x.stroke();
    x.strokeStyle = 'rgba(255, 255, 255, ' + (0.25 * creaseVal) + ')';
    x.lineWidth = 1.0 * u;
    x.beginPath();
    x.moveTo(hx, hy + 1.2 * u);
    x.lineTo(hx + pw, hy + 1.2 * u);
    x.stroke();
    x.restore();
  }
}

// Inter-flap cast drop shadow
function renderFlapCastShadowX(hx, hy, pw, ph, ang, hingeDir, shadowVal) {
  if (shadowVal <= 0 || ang <= 0.05 || ang >= Math.PI - 0.05) return;
  var sw = Math.min(pw * 0.85, pw * Math.sin(ang) * 0.7 + 12 * u);
  var so = Math.sin(ang) * 0.48 * shadowVal;
  x.save();
  var gr;
  if (hingeDir > 0) {
    // Flap opening to right casts shadow to left of hinge
    gr = x.createLinearGradient(hx, 0, hx - sw, 0);
  } else {
    // Flap opening to left casts shadow to right of hinge
    gr = x.createLinearGradient(hx, 0, hx + sw, 0);
  }
  gr.addColorStop(0, 'rgba(0, 0, 0, ' + so + ')');
  gr.addColorStop(1, 'rgba(0, 0, 0, 0)');
  x.fillStyle = gr;
  if (hingeDir > 0) {
    x.fillRect(hx - sw, hy, sw, ph);
  } else {
    x.fillRect(hx, hy, sw, ph);
  }
  x.restore();
}

function renderFlapCastShadowY(hx, hy, pw, ph, ang, hingeDir, shadowVal) {
  if (shadowVal <= 0 || ang <= 0.05 || ang >= Math.PI - 0.05) return;
  var sh = Math.min(ph * 0.85, ph * Math.sin(ang) * 0.7 + 12 * u);
  var so = Math.sin(ang) * 0.48 * shadowVal;
  x.save();
  var gr;
  if (hingeDir > 0) {
    gr = x.createLinearGradient(0, hy, 0, hy - sh);
  } else {
    gr = x.createLinearGradient(0, hy, 0, hy + sh);
  }
  gr.addColorStop(0, 'rgba(0, 0, 0, ' + so + ')');
  gr.addColorStop(1, 'rgba(0, 0, 0, 0)');
  x.fillStyle = gr;
  if (hingeDir > 0) {
    x.fillRect(hx, hy - sh, pw, sh);
  } else {
    x.fillRect(hx, hy, pw, sh);
  }
  x.restore();
}

// Background desk drop shadow
function renderDeskPaperShadow(fx, fy, fw, fh, prg, shadowVal, style, dir) {
  if (shadowVal <= 0) return;
  x.save();
  var currentW = fw, currentH = fh, currentX = fx, currentY = fy;
  if (style === 'trifold') {
    if (dir === 'horizontal') {
      currentW = (fw / 3) + (2 * fw / 3) * prg;
      currentX = fx + (fw / 3) * (1 - prg);
    } else {
      currentH = (fh / 3) + (2 * fh / 3) * prg;
      currentY = fy + (fh / 3) * (1 - prg);
    }
  } else if (style === 'quad') {
    currentW = (fw / 2) + (fw / 2) * Math.min(1, prg * 2);
    currentH = (fh / 2) + (fh / 2) * Math.max(0, (prg - 0.5) * 2);
  } else if (style === 'gate') {
    currentW = (fw / 2) + (fw / 2) * prg;
    currentX = fx + (fw / 4) * (1 - prg);
  } else if (style === 'accordion') {
    if (dir === 'horizontal') {
      currentW = (fw * 0.35) + (fw * 0.65) * prg;
      currentX = fx + (fw - currentW) / 2;
    } else {
      currentH = (fh * 0.35) + (fh * 0.65) * prg;
      currentY = fy + (fh - currentH) / 2;
    }
  }

  // Tight contact shadow
  x.fillStyle = 'rgba(0, 0, 0, ' + (0.35 * shadowVal) + ')';
  x.beginPath();
  x.roundRect(currentX, currentY + 6 * u, currentW, currentH, 6 * u);
  x.fill();

  // Soft ambient spread shadow
  var blurPad = (18 + 14 * (1 - prg)) * u;
  var offY = (14 + 16 * (1 - prg)) * u;
  x.fillStyle = 'rgba(0, 0, 0, ' + (0.24 * shadowVal) + ')';
  x.beginPath();
  x.roundRect(currentX - blurPad * 0.4, currentY + offY, currentW + blurPad * 0.8, currentH + blurPad * 0.6, 12 * u);
  x.fill();
  x.restore();
}

/* Definition in TPL */
TPL.unfold = {
  n: 'Folded paper unfold reveal',
  dur: 4.8,
  f: 'photo',
  bg: 'brand',
  d: { bg: '#0D2B1D', head: '#F2F5EA', hl: '#C8F23A', sm: '#1E6046' },
  s: {
    style: 'trifold',
    dir: 'horizontal',
    speed: 'normal',
    crease: 65,
    depth: 45,
    shadow: 75,
    paper: 'cream',
    desk: 'brand'
  }
};

/* Render function in SC */
SC.unfold = function(t, D) {
  var s = (P && P.s) ? Object.assign({}, P.s, P) : (P || {});
  var style = s.style || 'trifold';
  var dir = s.dir || 'horizontal';
  var speed = s.speed || 'normal';
  var creaseVal = (s.crease != null ? +s.crease : 65) / 100;
  var depthVal = (s.depth != null ? +s.depth : 45) / 100;
  var shadowVal = (s.shadow != null ? +s.shadow : 75) / 100;
  var paperStyle = s.paper || 'cream';
  var deskStyle = s.desk || 'brand';

  var unfoldDur = D * (speed === 'snappy' ? 0.65 : speed === 'cinematic' ? 0.92 : 0.82);
  var prg = Math.max(0, Math.min(1, t / Math.max(0.2, unfoldDur)));

  // Target image acquisition & true aspect ratio preservation
  var img = (P && P.img) || getUnfoldFallbackPoster();
  var sw = (img && (img.naturalWidth || img.videoWidth || img.width)) || 1600;
  var sh = (img && (img.naturalHeight || img.videoHeight || img.height)) || 1000;
  var ar = sw / sh;

  var maxW = W * 0.82;
  var maxH = H * 0.78;
  var finalW, finalH;
  if (maxW / maxH > ar) {
    finalH = maxH;
    finalW = finalH * ar;
  } else {
    finalW = maxW;
    finalH = finalW / ar;
  }
  var finalX = (W - finalW) / 2;
  var finalY = (H - finalH) / 2;

  // Background surface rendering
  if (deskStyle === 'brand') {
    var bgGrad = x.createRadialGradient(W / 2, H / 2, Math.min(W, H) * 0.2, W / 2, H / 2, Math.max(W, H) * 0.85);
    bgGrad.addColorStop(0, '#103624');
    bgGrad.addColorStop(1, '#06130D');
    x.fillStyle = bgGrad;
    x.fillRect(0, 0, W, H);
  } else if (deskStyle === 'clean') {
    var bgGrad = x.createRadialGradient(W / 2, H / 2, Math.min(W, H) * 0.2, W / 2, H / 2, Math.max(W, H) * 0.85);
    bgGrad.addColorStop(0, '#1F2421');
    bgGrad.addColorStop(1, '#0D100E');
    x.fillStyle = bgGrad;
    x.fillRect(0, 0, W, H);
  }

  // Desk shadow
  renderDeskPaperShadow(finalX, finalY, finalW, finalH, prg, shadowVal, style, dir);

  // STYLE 1: TRI-FOLD (3-Panel Letter / Map fold)
  if (style === 'trifold') {
    if (dir === 'horizontal') {
      var pw = finalW / 3, ph = finalH;
      var sw_p = sw / 3, sh_p = sh;
      
      // Right flap unfolds first (0.06 to 0.50)
      var p1 = easeSpringDamped(sg(prg, 0.06, 0.50));
      var ang1 = (1 - p1) * Math.PI;
      
      // Left flap unfolds second (0.44 to 0.90)
      var p2 = easeSpringDamped(sg(prg, 0.44, 0.90));
      var ang2 = (1 - p2) * Math.PI;

      // 1. Draw stationary Center Panel [finalX + pw, finalY]
      x.drawImage(img, sw_p, 0, sw_p, sh_p, finalX + pw, finalY, pw + 0.5, ph);

      // Cast shadow from Left flap onto Center if Left flap is hovering
      renderFlapCastShadowX(finalX + pw, finalY, pw, ph, ang2, -1, shadowVal);

      // Cast shadow from Right flap onto Center / Left flap
      renderFlapCastShadowX(finalX + 2 * pw, finalY, pw, ph, ang1, 1, shadowVal);

      // 2. Draw Left Flap hinged at finalX + pw (hingeDir = -1, opens left)
      renderStripPanelX(img, 0, 0, sw_p, sh_p, finalX + pw, finalY, pw, ph, ang2, -1, depthVal, creaseVal, paperStyle, true);

      // 3. Draw Right Flap hinged at finalX + 2*pw (hingeDir = +1, opens right)
      renderStripPanelX(img, 2 * sw_p, 0, sw_p, sh_p, finalX + 2 * pw, finalY, pw, ph, ang1, 1, depthVal, creaseVal, paperStyle, true);

    } else {
      // Vertical tri-fold
      var pw = finalW, ph = finalH / 3;
      var sw_p = sw, sh_p = sh / 3;

      var p1 = easeSpringDamped(sg(prg, 0.06, 0.50));
      var ang1 = (1 - p1) * Math.PI;

      var p2 = easeSpringDamped(sg(prg, 0.44, 0.90));
      var ang2 = (1 - p2) * Math.PI;

      // Center middle panel
      x.drawImage(img, 0, sh_p, sw_p, sh_p, finalX, finalY + ph, pw, ph + 0.5);

      renderFlapCastShadowY(finalX, finalY + ph, pw, ph, ang2, -1, shadowVal);
      renderFlapCastShadowY(finalX, finalY + 2 * ph, pw, ph, ang1, 1, shadowVal);

      // Top flap hinged at finalY + ph (opens up, hingeDir = -1)
      renderStripPanelY(img, 0, 0, sw_p, sh_p, finalX, finalY + ph, pw, ph, ang2, -1, depthVal, creaseVal, paperStyle, true);

      // Bottom flap hinged at finalY + 2*ph (opens down, hingeDir = +1)
      renderStripPanelY(img, 0, 2 * sh_p, sw_p, sh_p, finalX, finalY + 2 * ph, pw, ph, ang1, 1, depthVal, creaseVal, paperStyle, true);
    }
  }

  // STYLE 2: QUAD CROSS-FOLD (4-Panel Quarter Map Fold)
  else if (style === 'quad') {
    var pw = finalW / 2, ph = finalH / 2;
    var sw_p = sw / 2, sh_p = sh / 2;

    // Stage 1: Right half unfolds horizontally (0.06 to 0.48)
    var p1 = easeSpringDamped(sg(prg, 0.06, 0.48));
    var ang1 = (1 - p1) * Math.PI;

    // Stage 2: Bottom half unfolds vertically (0.46 to 0.90)
    var p2 = easeSpringDamped(sg(prg, 0.46, 0.90));
    var ang2 = (1 - p2) * Math.PI;

    // 1. Top-Left quadrant (base)
    x.drawImage(img, 0, 0, sw_p, sh_p, finalX, finalY, pw + 0.5, ph + 0.5);

    // 2. Top-Right quadrant unfolds horizontally around center vertical hinge
    renderFlapCastShadowX(finalX + pw, finalY, pw, ph, ang1, 1, shadowVal);
    renderStripPanelX(img, sw_p, 0, sw_p, sh_p, finalX + pw, finalY, pw, ph, ang1, 1, depthVal, creaseVal, paperStyle, true);

    // 3. Bottom-Left quadrant unfolds vertically around center horizontal hinge
    renderFlapCastShadowY(finalX, finalY + ph, pw, ph, ang2, 1, shadowVal);
    renderStripPanelY(img, 0, sh_p, sw_p, sh_p, finalX, finalY + ph, pw, ph, ang2, 1, depthVal, creaseVal, paperStyle, true);

    // 4. Bottom-Right quadrant
    if (ang1 < 0.1) {
      renderStripPanelY(img, sw_p, sh_p, sw_p, sh_p, finalX + pw, finalY + ph, pw, ph, ang2, 1, depthVal, creaseVal, paperStyle, true);
    } else {
      renderStripPanelX(img, sw_p, sh_p, sw_p, sh_p, finalX + pw, finalY + ph, pw, ph, ang1, 1, depthVal, creaseVal, paperStyle, true);
    }

    // Center cross crease lines
    if (creaseVal > 0) {
      x.save();
      x.strokeStyle = 'rgba(0, 0, 0, ' + (0.35 * creaseVal) + ')';
      x.lineWidth = 1.4 * u;
      x.beginPath();
      x.moveTo(finalX + pw, finalY); x.lineTo(finalX + pw, finalY + finalH);
      x.moveTo(finalX, finalY + ph); x.lineTo(finalX + finalW, finalY + ph);
      x.stroke();
      x.restore();
    }
  }

  // STYLE 3: GATE FOLD (French Double Doors)
  else if (style === 'gate') {
    var pwL = finalW * 0.25, pwR = finalW * 0.25, pwC = finalW * 0.50;
    var swL = sw * 0.25, swR = sw * 0.25, swC = sw * 0.50;

    var pL = easeSpringDamped(sg(prg, 0.08, 0.78));
    var angL = (1 - pL) * Math.PI;

    var pR = easeSpringDamped(sg(prg, 0.12, 0.82));
    var angR = (1 - pR) * Math.PI;

    // Center panel
    x.drawImage(img, swL, 0, swC, sh, finalX + pwL, finalY, pwC + 0.5, finalH);

    // Cast shadows
    renderFlapCastShadowX(finalX + pwL, finalY, pwL, finalH, angL, -1, shadowVal);
    renderFlapCastShadowX(finalX + pwL + pwC, finalY, pwR, finalH, angR, 1, shadowVal);

    // Left door (hinge at finalX + pwL, opens left)
    renderStripPanelX(img, 0, 0, swL, sh, finalX + pwL, finalY, pwL, finalH, angL, -1, depthVal, creaseVal, paperStyle, true);

    // Right door (hinge at finalX + pwL + pwC, opens right)
    renderStripPanelX(img, swL + swC, 0, swR, sh, finalX + pwL + pwC, finalY, pwR, finalH, angR, 1, depthVal, creaseVal, paperStyle, true);
  }

  // STYLE 4: ACCORDION (4-Panel Zig-Zag Concertina)
  else if (style === 'accordion') {
    if (dir === 'horizontal') {
      var pw = finalW / 4;
      var sw_p = sw / 4;
      var maxAng = 1.42; // ~81 degrees
      var pA = easeSpringDamped(sg(prg, 0.08, 0.86));
      var currentAng = maxAng * (1 - pA);

      // Panel 0: base
      x.drawImage(img, 0, 0, sw_p, sh, finalX, finalY, pw + 0.5, finalH);

      // Panel 1: hinged at finalX + pw, angle -currentAng
      renderStripPanelX(img, sw_p, 0, sw_p, sh, finalX + pw, finalY, pw, finalH, currentAng, 1, depthVal, creaseVal, paperStyle, true);

      // Panel 2: hinged at finalX + 2*pw
      renderStripPanelX(img, 2 * sw_p, 0, sw_p, sh, finalX + 2 * pw, finalY, pw, finalH, currentAng * 0.9, 1, depthVal, creaseVal, paperStyle, true);

      // Panel 3: hinged at finalX + 3*pw
      renderStripPanelX(img, 3 * sw_p, 0, sw_p, sh, finalX + 3 * pw, finalY, pw, finalH, currentAng * 0.8, 1, depthVal, creaseVal, paperStyle, true);
    } else {
      var ph = finalH / 4;
      var sh_p = sh / 4;
      var maxAng = 1.42;
      var pA = easeSpringDamped(sg(prg, 0.08, 0.86));
      var currentAng = maxAng * (1 - pA);

      x.drawImage(img, 0, 0, sw, sh_p, finalX, finalY, finalW, ph + 0.5);
      renderStripPanelY(img, 0, sh_p, sw, sh_p, finalX, finalY + ph, finalW, ph, currentAng, 1, depthVal, creaseVal, paperStyle, true);
      renderStripPanelY(img, 0, 2 * sh_p, sw, sh_p, finalX, finalY + 2 * ph, finalW, ph, currentAng * 0.9, 1, depthVal, creaseVal, paperStyle, true);
      renderStripPanelY(img, 0, 3 * sh_p, sw, sh_p, finalX, finalY + 3 * ph, finalW, ph, currentAng * 0.8, 1, depthVal, creaseVal, paperStyle, true);
    }
  }

  // Finishing ambient sheen sweep across flat revealed photo
  if (prg >= 0.94) {
    var sheenA = Math.sin((prg - 0.94) / 0.06 * Math.PI) * 0.09;
    if (sheenA > 0) {
      x.save();
      x.fillStyle = 'rgba(255, 255, 255, ' + sheenA + ')';
      x.fillRect(finalX, finalY, finalW, finalH);
      x.restore();
    }
  }
};

ORD.push('unfold');

})();
"""

# Replace target_ord with unfold_code + target_ord
content = content.replace(target_ord, unfold_code + "\n" + target_ord)

# 2. Add controls to renderProps() for c.kind === 'anim'
# Target inside renderProps:
target_anim_props = "if(F2('photo'))h+='<label>Subject photo<input type=\"file\" accept=\"image/*\" data-photo=\"1\"><small>A cut-out PNG with a transparent background works best. Without one, the logo is used.</small></label>';"
if target_anim_props not in content:
    print("ERROR: target_anim_props not found!")
    sys.exit(1)

unfold_props_code = """if(F2('photo'))h+='<label>Subject photo<input type="file" accept="image/*" data-photo="1"><small>A cut-out PNG with a transparent background works best. Without one, the logo is used.</small></label>';
if(c.P.tpl==='unfold'){
  h+='<label>Folding style<select data-a="P.style"><option value="trifold"'+(c.P.style==='trifold'?' selected':'')+'>Tri-fold (3-panel letter / map fold)</option><option value="quad"'+(c.P.style==='quad'?' selected':'')+'>Quad cross-fold (4-panel quarter map)</option><option value="gate"'+(c.P.style==='gate'?' selected':'')+'>Gate fold (French double doors)</option><option value="accordion"'+(c.P.style==='accordion'?' selected':'')+'>Accordion (4-panel zig-zag)</option></select></label>';
  h+='<label>Unfold direction<select data-a="P.dir"><option value="horizontal"'+(c.P.dir==='horizontal'?' selected':'')+'>Horizontal (Opens sideways)</option><option value="vertical"'+(c.P.dir==='vertical'?' selected':'')+'>Vertical (Opens up & down)</option></select></label>';
  h+='<label>Animation pace<select data-a="P.speed"><option value="normal"'+(c.P.speed==='normal'?' selected':'')+'>Normal (Natural 4.8s)</option><option value="cinematic"'+(c.P.speed==='cinematic'?' selected':'')+'>Cinematic (Smooth 6.0s)</option><option value="snappy"'+(c.P.speed==='snappy'?' selected':'')+'>Snappy (Fast 3.2s)</option></select></label>';
  h+='<label>Paper back material<select data-a="P.paper"><option value="cream"'+(c.P.paper==='cream'?' selected':'')+'>Cream (Tactile art paper)</option><option value="kraft"'+(c.P.paper==='kraft'?' selected':'')+'>Kraft (Brown packaging cardboard)</option><option value="white"'+(c.P.paper==='white'?' selected':'')+'>Bright White (Crisp matte)</option><option value="dark"'+(c.P.paper==='dark'?' selected':'')+'>Editorial Dark (Matte black)</option></select></label>';
  h+='<label>Desk / background<select data-a="P.desk"><option value="brand"'+(c.P.desk==='brand'?' selected':'')+'>Tech Unwind Brand Desk</option><option value="clean"'+(c.P.desk==='clean'?' selected':'')+'>Studio Dark</option><option value="clear"'+(c.P.desk==='clear'?' selected':'')+'>Transparent (Overlay on other tracks)</option></select></label>';
  h+='<label>Crease line intensity ('+(c.P.crease||65)+'%)<input type="range" data-a="P.crease" data-n="1" min="0" max="100" value="'+(c.P.crease||65)+'"></label>';
  h+='<label>3D folding depth ('+(c.P.depth||45)+'%)<input type="range" data-a="P.depth" data-n="1" min="10" max="80" value="'+(c.P.depth||45)+'"></label>';
  h+='<label>Drop shadow intensity ('+(c.P.shadow||75)+'%)<input type="range" data-a="P.shadow" data-n="1" min="0" max="100" value="'+(c.P.shadow||75)+'"></label>';
}"""

content = content.replace(target_anim_props, unfold_props_code)

# 3. Add Convert to Folded Paper button for c.kind === 'image'
target_img_section = "if(c.kind==='video')h+='<div class=\"row2\"><label>Start inside clip (s)'+inp('trim',c.trim.toFixed(2),1)+'</label><label>Volume'+inp('vol',c.vol,1,.1)+'</label></div><label><span><input type=\"checkbox\" data-a=\"mute\"'+(c.mute?' checked':'')+'> Mute this clip’s sound</span></label>';h+='</section>'}"
if target_img_section not in content:
    print("ERROR: target_img_section not found!")
    sys.exit(1)

img_replacement = "if(c.kind==='video')h+='<div class=\"row2\"><label>Start inside clip (s)'+inp('trim',c.trim.toFixed(2),1)+'</label><label>Volume'+inp('vol',c.vol,1,.1)+'</label></div><label><span><input type=\"checkbox\" data-a=\"mute\"'+(c.mute?' checked':'')+'> Mute this clip’s sound</span></label>';if(c.kind==='image')h+='<div style=\"margin-top:12px;padding-top:10px;border-top:1px solid rgba(255,255,255,0.12)\"><button type=\"button\" id=\"btn-convert-unfold\" class=\"hdr-btn\" style=\"width:100%;background:rgba(200,242,58,0.15);border:1px solid var(--lime);color:var(--lime);font-weight:700;padding:8px 10px;border-radius:6px;cursor:pointer;display:flex;align-items:center;justify-content:center;gap:6px\" title=\"Convert this photo into a 3D folded paper unfold reveal animation\"><span>📜</span> Convert to Folded Paper Unfold</button></div>';h+='</section>'}"
content = content.replace(target_img_section, img_replacement)

# 4. Handle btn-convert-unfold in props click listener
target_click_listener = "$('props').addEventListener('click',function(e){var c=byId(PRJ.sel),b=e.target.closest('button');if(!c||!b)return;var lt=Math.max(0,Math.min(c.dur,PH-c.start));"
if target_click_listener not in content:
    print("ERROR: target_click_listener not found!")
    sys.exit(1)

click_replacement = target_click_listener + "\nif(b.id==='btn-convert-unfold'){if(c.kind==='image'&&c.el){var imgEl=c.el;c.kind='anim';c.name='Folded: '+c.name;c.P=newP('unfold');c.P.img=imgEl;c.dur=Math.max(c.dur,4.8);DIRTY=true;layout();renderProps();say('Converted photo to Folded Paper Unfold reveal animation!');return;}}"
content = content.replace(target_click_listener, click_replacement)

# 5. Handle speed pace change in props change listener to adjust clip duration
target_change_listener = "if(t.dataset.a==='P.bgm'||t.dataset.a==='ease'||t.dataset.a==='fit'||t.dataset.a==='mute'||t.dataset.a==='txt.style'||t.dataset.a==='txt.align'||t.dataset.a==='txt.inA'||t.dataset.a==='txt.outA'){DIRTY=true;if(t.dataset.a==='mute'&&PLAY)startAudio(PH)}"
if target_change_listener not in content:
    print("ERROR: target_change_listener not found!")
    sys.exit(1)

change_replacement = target_change_listener + "if(t.dataset.a&&t.dataset.a.indexOf('P.')===0){DIRTY=true;if(t.dataset.a==='P.speed'&&c.kind==='anim'&&c.P.tpl==='unfold'){if(t.value==='cinematic')c.dur=Math.max(c.dur,6.0);else if(t.value==='snappy')c.dur=3.2;else if(t.value==='normal')c.dur=4.8;layout();renderProps();}}"
content = content.replace(target_change_listener, change_replacement)

with open(HTML_FILE, "w", encoding="utf-8") as f:
    f.write(content)

print("Patch successfully applied to", HTML_FILE)
