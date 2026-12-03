#!/usr/bin/env node
/**
 * Integration tests for Request 8: Puppet Pin / Mesh Warping Animation
 */
const fs = require('fs');
const vm = require('vm');
const path = require('path');

const htmlPath = path.join(__dirname, '..', 'Tech Unwind – Editor (3).html');
const src = fs.readFileSync(htmlPath, 'utf-8');
const m = src.match(/<script>([\s\S]*?)<\/script>/);
if (!m) { console.error('No script tag found'); process.exit(1); }
const js = m[1];

const elems = {};
const drawStats = { arcCalls: 0, triClips: 0, imgDraws: 0 };

function makeCtx() {
  let f = 'none';
  return {
    save(){}, restore(){}, beginPath(){}, closePath(){},
    moveTo(){}, lineTo(){},
    arc(){ drawStats.arcCalls++; },
    quadraticCurveTo(){}, bezierCurveTo(){},
    fill(){}, stroke(){},
    clip(){ drawStats.triClips++; },
    rect(){}, roundRect(){},
    fillRect(){}, strokeRect(){}, clearRect(){},
    drawImage(){ drawStats.imgDraws++; },
    setTransform(){}, transform(){}, resetTransform(){},
    translate(){}, rotate(){}, scale(){}, ellipse(){},
    setLineDash(){},
    createLinearGradient(){ return { addColorStop(){} }; },
    createRadialGradient(){ return { addColorStop(){} }; },
    createPattern(){ return {}; },
    measureText(){ return { width: 50 }; },
    fillText(){}, strokeText(){},
    getImageData(){ return { data: new Uint8Array(4) }; },
    putImageData(){},
    get filter(){ return f; }, set filter(v){ f = v; },
    globalAlpha: 1, globalCompositeOperation: 'source-over',
    fillStyle: '#000', strokeStyle: '#000', lineWidth: 1,
    font: '10px sans-serif', textAlign: 'start', textBaseline: 'alphabetic',
    canvas: { width: 1920, height: 1080 }
  };
}

function dummyElem(tag, id) {
  if (id && elems[id]) return elems[id];
  const ctxObj = makeCtx();
  const classes = new Set();
  const e = {
    tagName: tag || 'DIV', id: id || '', innerHTML: '', textContent: '',
    style: {}, dataset: {}, children: [], childNodes: [], parentElement: null,
    className: '',
    classList: {
      add(c){ classes.add(c); }, remove(c){ classes.delete(c); },
      toggle(c, force){ if(force===undefined) classes.has(c)?classes.delete(c):classes.add(c); else force?classes.add(c):classes.delete(c); },
      contains(c){ return classes.has(c); }
    },
    addEventListener(){}, removeEventListener(){},
    setAttribute(){}, getAttribute(){ return null; }, removeAttribute(){},
    appendChild(c){ this.children.push(c); return c; },
    removeChild(c){ return c; }, insertBefore(n){ return n; },
    querySelector(){ return null; }, querySelectorAll(){ return []; }, closest(){ return null; },
    getBoundingClientRect(){ return { left:0, top:0, right:1920, bottom:1080, width:1920, height:1080 }; },
    getContext(){ return ctxObj; },
    cloneNode(){ return dummyElem(tag, ''); },
    focus(){}, click(){}, scrollTo(){},
    scrollLeft:0, scrollTop:0, offsetWidth:1920, offsetHeight:1080,
    value:'', checked:false, files:[],
    play(){ return Promise.resolve(); }, pause(){},
    width:1920, height:1080
  };
  if (id) elems[id] = e;
  return e;
}

const sandbox = {
  document: {
    getElementById(id){ return dummyElem('DIV', id); },
    createElement(tag){ return dummyElem(tag); },
    createElementNS(ns, tag){ return dummyElem(tag); },
    querySelector(){ return null; }, querySelectorAll(){ return []; },
    body: dummyElem('BODY', 'body'), head: dummyElem('HEAD', 'head'),
    documentElement: dummyElem('HTML'),
    fonts: { load(){ return Promise.resolve(); } },
    addEventListener(){}, createTextNode(t){ return { textContent:t }; },
    createComment(){ return {}; }, fullscreenElement: null, exitFullscreen(){ return Promise.resolve(); }
  },
  window: {}, navigator: { userAgent:'test', clipboard:{ writeText(){ return Promise.resolve(); } } },
  localStorage: { getItem(){ return null; }, setItem(){}, removeItem(){} },
  location: { href:'', search:'', hash:'' },
  history: { pushState(){}, replaceState(){} },
  console, parseInt, parseFloat, isFinite, isNaN, Math, Date, JSON, Array, Object, String, Number, RegExp, Error, Promise, Map, Set, Uint8Array, Float32Array, ArrayBuffer,
  Blob: function(){}, File: function(){}, URL: { createObjectURL(){ return 'blob:test'; }, revokeObjectURL(){} },
  FileReader: function(){},
  Image: function(){ this.width=800; this.height=1000; this.naturalWidth=800; this.naturalHeight=1000; },
  Audio: function(){ this.play=()=>Promise.resolve(); this.pause=()=>{}; this.addEventListener=()=>{}; },
  AudioContext: function(){ this.createGain=()=>({gain:{value:1},connect(){},disconnect(){}}); this.createMediaElementSource=()=>({connect(){},disconnect(){}}); this.destination={}; },
  MediaRecorder: function(){},
  HTMLCanvasElement: { prototype: { captureStream(){ return { getTracks(){ return []; } }; } } },
  fetch: () => Promise.resolve({ ok:true, json:()=>Promise.resolve({}), text:()=>Promise.resolve(''), blob:()=>Promise.resolve({}) }),
  setTimeout: () => 1, clearTimeout(){}, setInterval: () => 1, clearInterval(){},
  requestAnimationFrame: () => 1, cancelAnimationFrame(){},
  alert(){}, confirm: () => true, prompt: () => '',
  atob: s => Buffer.from(s, 'base64').toString('binary'),
  btoa: s => Buffer.from(s, 'binary').toString('base64'),
  performance: { now: () => Date.now() },
  ResizeObserver: function(){ this.observe=()=>{}; },
  IntersectionObserver: function(){ this.observe=()=>{}; },
  MutationObserver: function(){ this.observe=()=>{}; },
  getComputedStyle: () => ({ getPropertyValue: () => '' }),
  matchMedia: () => ({ matches:false, addEventListener(){} }),
  screen: { width:1920, height:1080 }, innerWidth:1920, innerHeight:1080,
  scrollTo(){}, addEventListener(){}, removeEventListener(){}, dispatchEvent(){},
  open(){}, close(){}, focus(){}, print(){},
  Path2D: function(d){ this._d=d||''; }
};
sandbox.window = sandbox; sandbox.self = sandbox; sandbox.globalThis = sandbox; sandbox.top = sandbox; sandbox.parent = sandbox;

const ctx = vm.createContext(sandbox);
vm.runInContext(js, ctx, { filename: 'editor.js' });

let passed = 0, failed = 0;
function test(name, fn) {
  try { fn(); console.log('  ✅ ' + name); passed++; }
  catch (e) { console.log('  ❌ ' + name + ': ' + e.message); failed++; }
}
function assert(cond, msg) { if (!cond) throw new Error(msg || 'Assertion failed'); }

console.log('\n🎭 Puppet Pin / Mesh Warping Tests\n');

test('TPL.puppet, ORD, and SC.puppet exist', () => {
  assert(ctx.TPL.puppet && ctx.TPL.puppet.n === 'Puppet pin warp', 'TPL.puppet missing');
  assert(ctx.ORD.includes('puppet'), 'puppet missing from ORD');
  assert(typeof ctx.SC.puppet === 'function', 'SC.puppet missing');
  assert(ctx.window.PUPPET && typeof ctx.window.PUPPET.mlsDeform === 'function', 'PUPPET helper missing');
});

test('MLS deformation keeps anchored points steady and moves active pin smoothly', () => {
  const pins = [
    { id:1, name:'Chest', rx:0.5, ry:0.4, x:0.5, y:0.4, rot:0 },
    { id:2, name:'Hip',   rx:0.5, ry:0.7, x:0.5, y:0.7, rot:0 },
    { id:3, name:'Hand',  rx:0.2, ry:0.5, x:0.1, y:0.2, rot:0 }
  ];
  const dChest = ctx.window.PUPPET.mlsDeform(0.5, 0.4, pins, 1.0, 2.2);
  const dHip   = ctx.window.PUPPET.mlsDeform(0.5, 0.7, pins, 1.0, 2.2);
  const dHand  = ctx.window.PUPPET.mlsDeform(0.2, 0.5, pins, 1.0, 2.2);
  assert(Math.hypot(dChest.x - 0.5, dChest.y - 0.4) < 0.01, 'Anchored chest pin drifted: ' + JSON.stringify(dChest));
  assert(Math.hypot(dHip.x - 0.5, dHip.y - 0.7) < 0.01, 'Anchored hip pin drifted: ' + JSON.stringify(dHip));
  assert(Math.hypot(dHand.x - 0.1, dHand.y - 0.2) < 0.01, 'Active hand pin did not track target: ' + JSON.stringify(dHand));
});

test('PUPPET.addBodyRig creates 9 anatomical starter pins and switches to animate mode', () => {
  const clip = ctx.addAnim('puppet');
  clip.P.img = new sandbox.Image();
  ctx.window.PUPPET.addBodyRig(clip);
  assert(clip.P.pins.length === 9, 'Expected 9 body rig pins, got ' + clip.P.pins.length);
  assert(clip.P.mode === 'animate', 'Expected mode=animate');
  const names = clip.P.pins.map(p => p.name);
  assert(names.includes('Head') && names.includes('Elbow L') && names.includes('Hand R'), 'Missing expected rig pin names');
});

test('Pin keyframes animate pin positions and rotations over time + support speed/loop', () => {
  const clip = ctx.PRJ.clips[0];
  const handPin = clip.P.pins.find(p => p.name === 'Hand L');
  ctx.addKey(clip, 'pin.' + handPin.id + '.x', 0, 0.18, 'lin');
  ctx.addKey(clip, 'pin.' + handPin.id + '.x', 1.0, 0.38, 'lin');
  ctx.addKey(clip, 'pin.' + handPin.id + '.r', 0, 0, 'lin');
  ctx.addKey(clip, 'pin.' + handPin.id + '.r', 1.0, 40, 'lin');

  const e0 = ctx.window.PUPPET.evalPins(clip, clip.P, 0).find(p => p.id === handPin.id);
  const eMid = ctx.window.PUPPET.evalPins(clip, clip.P, 0.5).find(p => p.id === handPin.id);
  assert(Math.abs(e0.x - 0.18) < 0.005, 'Hand x at t=0 wrong');
  assert(Math.abs(eMid.x - 0.28) < 0.005, 'Hand x at t=0.5 wrong: ' + eMid.x);
  assert(Math.abs(eMid.rot - 20) < 0.1, 'Hand rot at t=0.5 wrong: ' + eMid.rot);

  // Test speed=2x + loop=true at t=0.75 (0.75*2 = 1.5 -> % 1.0 = 0.5)
  clip.P.pinSpeed = 2.0;
  clip.P.pinLoop = true;
  const eLoop = ctx.window.PUPPET.evalPins(clip, clip.P, 0.75).find(p => p.id === handPin.id);
  assert(Math.abs(eLoop.x - 0.28) < 0.005, 'Looped/sped-up Hand x wrong: ' + eLoop.x);
});

test('SC.puppet draws full 16x16x2 = 512 textured triangles', () => {
  drawStats.triClips = 0; drawStats.imgDraws = 0;
  const clip = ctx.PRJ.clips[0];
  ctx.P = clip.P; ctx.W = 1920; ctx.H = 1080; ctx.u = 1;
  ctx.SC.puppet(0.5, clip.dur);
  assert(drawStats.triClips === 512, 'Expected 512 triangles (16x16x2), got ' + drawStats.triClips);
  assert(drawStats.imgDraws === 512, 'Expected 512 drawImage calls, got ' + drawStats.imgDraws);
});

test('compose() renders puppet pin overlay on preview #cv ONLY (never on export canvas)', () => {
  const clip = ctx.PRJ.clips[0];
  ctx.PRJ.sel = clip.id;
  ctx.PLAY = false;

  drawStats.arcCalls = 0;
  ctx.compose(elems['cv'], 1920, 1080, 0.2);
  assert(drawStats.arcCalls >= 9, 'Expected pin arc overlays on preview cv, got ' + drawStats.arcCalls);

  drawStats.arcCalls = 0;
  const exportCanvas = dummyElem('CANVAS', 'export_oc');
  ctx.compose(exportCanvas, 1920, 1080, 0.2);
  assert(drawStats.arcCalls === 0, 'Export canvas must NOT render pin gizmo circles, got ' + drawStats.arcCalls);
});

test('renderProps renders puppet pin controls + per-pin keyframe rows + puppet-bar active', () => {
  const clip = ctx.PRJ.clips[0];
  ctx.PRJ.sel = clip.id;
  ctx.renderProps();
  const html = elems['props'].innerHTML;
  assert(elems['puppet-bar'].classList.contains('active'), '#puppet-bar should be active');
  assert(html.includes('pp-insp-place') && html.includes('pp-insp-anim'), 'Missing mode buttons');
  assert(html.includes('pp-insp-wave'), 'Missing Wave Selected Pin preset');
  assert(html.includes('P.stiffness') && html.includes('P.pinSpeed'), 'Missing rigidity/speed sliders');
  assert(html.includes('data-kf="pin.'), 'Missing pin keyframe toggle button');
});

test('layout() renders violet kfd-pin diamonds on timeline for puppet keyframes', () => {
  ctx.layout();
  const tl = elems['tlin'].innerHTML;
  assert(tl.includes('kfd-pin'), 'Missing kfd-pin diamond class on timeline');
});

test('Image clips show Convert to Puppet Pin Warp button in Inspector', () => {
  const imgClip = ctx.addClip({
    kind:'image', name:'Hero.png', track:2, start:5, dur:3,
    el: new sandbox.Image(), fit:'contain'
  });
  ctx.PRJ.sel = imgClip.id;
  ctx.renderProps();
  assert(elems['props'].innerHTML.includes('btn-convert-puppet'), 'Missing Puppet convert button on image clip');
  assert(!elems['puppet-bar'].classList.contains('active'), '#puppet-bar should hide on non-puppet clip');
});

console.log(`\nResults: ${passed} passed, ${failed} failed\n`);
process.exit(failed > 0 ? 1 : 0);

