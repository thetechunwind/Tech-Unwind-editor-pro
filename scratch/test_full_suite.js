var fs = require('fs');

// Create mock canvas and context
var W = 1920, H = 1080, u = 1;
var calls = [];
var x = {
  save: function(){ calls.push('save'); },
  restore: function(){ calls.push('restore'); },
  beginPath: function(){ calls.push('beginPath'); },
  closePath: function(){ calls.push('closePath'); },
  moveTo: function(a, b){ calls.push('moveTo'); },
  lineTo: function(a, b){ calls.push('lineTo'); },
  arc: function(){ calls.push('arc'); },
  roundRect: function(){ calls.push('roundRect'); },
  rect: function(){ calls.push('rect'); },
  clip: function(){ calls.push('clip'); },
  fill: function(){ calls.push('fill'); },
  stroke: function(){ calls.push('stroke'); },
  fillRect: function(){ calls.push('fillRect'); },
  drawImage: function(){ calls.push('drawImage'); },
  fillText: function(){ calls.push('fillText'); },
  measureText: function(s){ return { width: (s||'').length * 10 }; },
  createLinearGradient: function(){
    return { addColorStop: function(){} };
  },
  createRadialGradient: function(){
    return { addColorStop: function(){} };
  },
  setLineDash: function(){},
  translate: function(){},
  scale: function(){},
  rotate: function(){},
  filter: 'none',
  fillStyle: '#000',
  strokeStyle: '#000',
  lineWidth: 1,
  globalAlpha: 1,
  textAlign: 'left',
  lineCap: 'butt',
  lineJoin: 'miter'
};

var mockImg = {
  naturalWidth: 1600,
  naturalHeight: 900,
  width: 1600,
  height: 900
};

// Paste and test the full SC.unfold implementation
function clamp(v, a, b){ return Math.max(a, Math.min(b, v)); }
function sg(t, a, b){ return clamp((t - a) / (b - a), 0, 1); }

function easeSpring(p) {
  p = clamp(p, 0, 1);
  var ep = 1 - Math.pow(1 - p, 3);
  if (ep >= 0.86) {
    var s = (ep - 0.86) / 0.14;
    var bounce = Math.sin(s * Math.PI * 2.5) * Math.exp(-s * 3.6) * 0.045;
    ep = Math.min(1.0, ep + bounce);
  }
  return ep;
}

function renderPanelStripX(img, sx, sy, sw, sh, hx, hy, pw, ph, ang, hingeDir, depthVal, creaseVal, paperStyle, showCrease) {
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

// Test call
renderPanelStripX(mockImg, 0, 0, 500, 900, 1200, 100, 500, 800, Math.PI * 0.5, 1, 0.45, 0.65, 'cream', true);
console.log("Strips rendered successfully. Total canvas operations:", calls.length);

function renderPanelStripY(img, sx, sy, sw, sh, hx, hy, pw, ph, ang, hingeDir, depthVal, creaseVal, paperStyle, showCrease) {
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

renderPanelStripY(mockImg, 0, 0, 1600, 300, 200, 100, 1500, 300, Math.PI * 0.3, 1, 0.45, 0.65, 'cream', true);
console.log("renderPanelStripY tested OK. Total calls:", calls.length);
