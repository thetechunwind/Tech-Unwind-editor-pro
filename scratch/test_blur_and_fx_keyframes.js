#!/usr/bin/env node
/**
 * Integration tests for:
 *  - Request 6: Blur-to-Clear Transition Effect (clip keyframes + backdrop blur transition)
 *  - Request 7: Keyframe Animation for Effects (FX_PROPS, ev, buildFxFilter, drawClip, inspector UI, timeline diamonds)
 */
const fs = require('fs');
const vm = require('vm');
const path = require('path');

const htmlPath = path.join(__dirname, '..', 'Tech Unwind – Editor (3).html');
const src = fs.readFileSync(htmlPath, 'utf-8');
const m = src.match(/<script>([\s\S]*?)<\/script>/);
if (!m) { console.error('No main script found'); process.exit(1); }
const js = m[1];

const elems = {};
const filterCalls = [];
function makeCtx(id) {
  let currentFilter = 'none';
  return {
    save(){}, restore(){}, beginPath(){}, closePath(){},
    moveTo(){}, lineTo(){}, arc(){}, quadraticCurveTo(){}, bezierCurveTo(){},
    fill(){}, stroke(){}, clip(){}, rect(){}, roundRect(){},
    fillRect(){}, strokeRect(){}, clearRect(){},
    drawImage(srcObj){
      filterCalls.push({ id, filter: currentFilter });
    },
    setTransform(){}, resetTransform(){}, translate(){}, rotate(){}, scale(){}, ellipse(){},
    createLinearGradient(){ return { addColorStop(){} }; },
    createRadialGradient(){ return { addColorStop(){} }; },
    createPattern(){ return {}; },
    measureText(){ return { width: 100 }; },
    fillText(){}, strokeText(){},
    getImageData(){ return { data: new Uint8Array(4) }; },
    putImageData(){},
    get filter(){ return currentFilter; },
    set filter(v){ currentFilter = v; },
    globalAlpha: 1, globalCompositeOperation: 'source-over',
    fillStyle: '#000', strokeStyle: '#000', lineWidth: 1,
    font: '10px sans-serif', textAlign: 'start', textBaseline: 'alphabetic',
    canvas: { width: 1920, height: 1080 }
  };
}

function dummyElem(tag, id) {
  if (id && elems[id]) return elems[id];
  const listeners = {};
  const ctxObj = makeCtx(id || tag);
  const e = {
    tagName: tag || 'DIV', id: id || '', innerHTML: '', textContent: '',
    style: {}, dataset: {}, children: [], childNodes: [], parentElement: null,
    className: '',
    classList: { add(){}, remove(){}, toggle(){}, contains(){ return false; } },
    addEventListener(ev, fn){ (listeners[ev] = listeners[ev] || []).push(fn); },
    removeEventListener(){},
    dispatchEvent(ev){ (listeners[ev.type] || []).forEach(fn => fn(ev)); },
    _listeners: listeners,
    setAttribute(){}, getAttribute(){ return null; }, removeAttribute(){},
    appendChild(c){ this.children.push(c); return c; },
    removeChild(c){ return c; }, insertBefore(n){ return n; },
    querySelector(){ return null; },
    querySelectorAll(){ return []; },
    closest(){ return null; },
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

const mockDocument = {
  getElementById(id){ return dummyElem('DIV', id); },
  createElement(tag){ return dummyElem(tag); },
  createElementNS(ns, tag){ return dummyElem(tag); },
  querySelector(){ return null; },
  querySelectorAll(){ return []; },
  body: dummyElem('BODY', 'body'),
  head: dummyElem('HEAD', 'head'),
  documentElement: dummyElem('HTML'),
  fonts: { load(){ return Promise.resolve(); } },
  addEventListener(){},
  createTextNode(t){ return { textContent: t }; },
  createComment(){ return {}; },
  fullscreenElement: null, exitFullscreen(){ return Promise.resolve(); }
};

const sandbox = {
  document: mockDocument,
  window: {}, navigator: { userAgent: 'test', clipboard: { writeText(){ return Promise.resolve(); } } },
  localStorage: { getItem(){ return null; }, setItem(){}, removeItem(){} },
  location: { href:'', search:'', hash:'' },
  history: { pushState(){}, replaceState(){} },
  console, parseInt, parseFloat, isFinite, isNaN, Math, Date, JSON, Array, Object, String, Number, RegExp, Error, Promise, Map, Set, Uint8Array, Float32Array, ArrayBuffer,
  Blob: function(){}, File: function(){}, URL: { createObjectURL(){ return 'blob:test'; }, revokeObjectURL(){} },
  FileReader: function(){},
  Image: function(){ this.width=100; this.height=100; this.naturalWidth=100; this.naturalHeight=100; },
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

console.log('\n🎬 Blur-to-Clear & Effect Keyframes Tests\n');

test('Editor starts blank (no NVIDIA auto-load)', () => {
  assert(ctx.PRJ.clips.length === 0, 'Expected 0 clips on startup, got ' + ctx.PRJ.clips.length);
});

test('FX_PROPS defines all 5 effect properties', () => {
  assert(ctx.FX_PROPS.length === 5, 'Expected 5 FX_PROPS');
  const keys = ctx.FX_PROPS.map(p => p[0]);
  ['fx.blur', 'fx.brightness', 'fx.contrast', 'fx.hue', 'fx.saturate'].forEach(k => {
    assert(keys.includes(k), 'Missing ' + k);
  });
});

test('ev() evaluates static effect defaults and keyframed effect interpolation', () => {
  const clip = ctx.addClip({
    kind: 'image', name: 'Test.png', track: 2, start: 0, dur: 4,
    el: { width: 800, height: 600, naturalWidth: 800, naturalHeight: 600 }, fit: 'cover'
  });
  assert(ctx.ev(clip, 'fx.blur', 0) === 0, 'Default blur should be 0');
  assert(ctx.ev(clip, 'fx.brightness', 0) === 100, 'Default brightness should be 100');
  assert(ctx.ev(clip, 'fx.saturate', 0) === 100, 'Default saturate should be 100');

  // Add linear blur-to-clear keyframes
  ctx.addKey(clip, 'fx.blur', 0, 40, 'lin');
  ctx.addKey(clip, 'fx.blur', 1.0, 0, 'lin');
  assert(Math.abs(ctx.ev(clip, 'fx.blur', 0) - 40) < 0.01, 'Blur at t=0 should be 40');
  assert(Math.abs(ctx.ev(clip, 'fx.blur', 0.5) - 20) < 0.01, 'Blur at t=0.5 linear should be 20');
  assert(Math.abs(ctx.ev(clip, 'fx.blur', 1.0) - 0) < 0.01, 'Blur at t=1.0 should be 0');

  // Animate brightness, contrast, saturate
  ctx.addKey(clip, 'fx.brightness', 0, 50, 'lin');
  ctx.addKey(clip, 'fx.brightness', 2, 150, 'lin');
  assert(Math.abs(ctx.ev(clip, 'fx.brightness', 1) - 100) < 0.01, 'Brightness midpoint should be 100');
});

test('buildFxFilter() formats animated CSS filter string accurately', () => {
  const clip = ctx.PRJ.clips[0];
  const f0 = ctx.buildFxFilter(clip, 0, 1);
  assert(f0.includes('blur(40.00px)'), 'Expected blur(40.00px), got: ' + f0);
  assert(f0.includes('brightness(50.0%)'), 'Expected brightness(50.0%), got: ' + f0);
  const fEnd = ctx.buildFxFilter(clip, 2, 1);
  assert(!fEnd.includes('blur('), 'Blur should be cleared at t=2: ' + fEnd);
  assert(fEnd.includes('brightness(150.0%)'), 'Expected brightness(150.0%) at t=2: ' + fEnd);
});

test('drawClip applies keyframed blur filter on image clip and clears filter after', () => {
  filterCalls.length = 0;
  const clip = ctx.PRJ.clips[0];
  const targetCtx = makeCtx('main');
  ctx.drawClip(targetCtx, clip, 0, 1920, 1080);
  assert(filterCalls.length > 0, 'drawImage should be called');
  assert(filterCalls[0].filter.includes('blur(40.00px)'), 'Expected animated blur filter on drawImage, got ' + filterCalls[0].filter);
  assert(targetCtx.filter === 'none', 'Context filter should be reset to none');
});

test('drawClip renders backdrop blur-to-clear transition clip (trans with style=blur)', () => {
  filterCalls.length = 0;
  const transClip = ctx.addClip({
    kind: 'anim', name: 'Blur transition', track: 1, start: 0, dur: 1.0,
    P: Object.assign(ctx.newP('trans'), { style: 'blur', dir: 'in', blurMax: 30, easing: 'lin' })
  });
  const targetCtx = makeCtx('main');
  ctx.u = 1;
  ctx.drawClip(targetCtx, transClip, 0.0, 1920, 1080);
  assert(filterCalls.some(c => c.filter.includes('blur(30.00px)')), 'Expected backdrop blur 30px at t=0');
  filterCalls.length = 0;
  ctx.drawClip(targetCtx, transClip, 1.0, 1920, 1080);
  assert(filterCalls.length === 0, 'At end of blur->clear reveal, no blur pass needed');
});

test('renderProps renders Blur-to-Clear panel and all 5 Effect keyframe rows', () => {
  const clip = ctx.PRJ.clips[0];
  ctx.PRJ.sel = clip.id;
  ctx.renderProps();
  const html = elems['props'].innerHTML;
  assert(html.includes('Blur-to-Clear Transition'), 'Missing Blur-to-Clear Transition section');
  assert(html.includes('btn-apply-btc'), 'Missing Apply Blur-to-Clear button');
  assert(html.includes('data-pre="blurtoclear"'), 'Missing Quick Effects Blur to Clear button');
  assert(html.includes('Effect Layers & Keyframes'), 'Missing Effect Layers & Keyframes section');
  ['fx.blur', 'fx.brightness', 'fx.contrast', 'fx.hue', 'fx.saturate'].forEach(k => {
    assert(html.includes('data-fxs="' + k + '"'), 'Missing slider for ' + k);
    assert(html.includes('data-tf="' + k + '"'), 'Missing number input for ' + k);
    assert(html.includes('data-kf="' + k + '"'), 'Missing keyframe toggle ◆ for ' + k);
    assert(html.includes('data-kn="' + k + ':-1"'), 'Missing prev kf ◀ for ' + k);
    assert(html.includes('data-kn="' + k + ':1"'), 'Missing next kf ▶ for ' + k);
  });
});

test('layout() renders interactive keyframe diamonds with metadata & kfd-fx class', () => {
  ctx.layout();
  const tlHtml = elems['tlin'].innerHTML;
  assert(tlHtml.includes('data-kfd="1"'), 'Missing data-kfd on diamond');
  assert(tlHtml.includes('kfd-fx'), 'Missing kfd-fx class for effect keyframe diamond');
  assert(tlHtml.includes('data-kp="fx.blur"'), 'Missing data-kp="fx.blur" on diamond');
});

console.log(`\nResults: ${passed} passed, ${failed} failed\n`);
process.exit(failed > 0 ? 1 : 0);

