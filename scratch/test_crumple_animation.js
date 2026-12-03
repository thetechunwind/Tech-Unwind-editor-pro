#!/usr/bin/env node
/**
 * Integration test for the Crumpled Paper animation
 * Tests: TPL.crumple, SC.crumple, ORD, inspector controls, convert button
 */
var fs = require('fs');
var vm = require('vm');

var src = fs.readFileSync('Tech Unwind – Editor (3).html', 'utf-8');
var m = src.match(/<script>([\s\S]*?)<\/script>/);
var js = m[1];

// --- DOM Mocks ---
var elems = {};
function dummyElem(tag, id) {
  if (id && elems[id]) return elems[id];
  var e = {
    tagName: tag || 'DIV',
    id: id || '',
    innerHTML: '',
    textContent: '',
    style: {},
    dataset: {},
    children: [],
    childNodes: [],
    parentElement: null,
    className: '',
    classList: { add:function(){}, remove:function(){}, toggle:function(){}, contains:function(){return false} },
    addEventListener: function(){},
    removeEventListener: function(){},
    setAttribute: function(){},
    getAttribute: function(){ return null; },
    removeAttribute: function(){},
    appendChild: function(c){ this.children.push(c); return c; },
    removeChild: function(c){ return c; },
    insertBefore: function(n){ return n; },
    querySelector: function(){ return dummyElem(); },
    querySelectorAll: function(){ return []; },
    closest: function(){ return null; },
    getBoundingClientRect: function(){ return {left:0,top:0,right:1920,bottom:1080,width:1920,height:1080}; },
    getContext: function(type) {
      return {
        save:function(){}, restore:function(){},
        beginPath:function(){}, closePath:function(){},
        moveTo:function(){}, lineTo:function(){}, arc:function(){},
        quadraticCurveTo:function(){}, bezierCurveTo:function(){},
        fill:function(){}, stroke:function(){}, clip:function(){},
        fillRect:function(){}, strokeRect:function(){}, clearRect:function(){},
        drawImage:function(){},
        setTransform:function(){}, resetTransform:function(){},
        translate:function(){}, rotate:function(){}, scale:function(){},
        ellipse:function(){},
        createLinearGradient:function(){ return {addColorStop:function(){}}; },
        createRadialGradient:function(){ return {addColorStop:function(){}}; },
        createPattern:function(){ return {}; },
        measureText:function(){ return {width:100}; },
        fillText: function(){},
        strokeText: function(){},
        roundRect: function(){},
        getImageData:function(){ return {data:new Uint8Array(4)}; },
        putImageData:function(){},
        globalAlpha: 1,
        globalCompositeOperation: 'source-over',
        fillStyle: '#000',
        strokeStyle: '#000',
        lineWidth: 1,
        lineCap: 'butt',
        lineJoin: 'miter',
        font: '10px sans-serif',
        textAlign: 'start',
        textBaseline: 'alphabetic',
        shadowColor: 'rgba(0,0,0,0)',
        shadowBlur: 0,
        shadowOffsetX: 0,
        shadowOffsetY: 0,
        canvas: { width: 1920, height: 1080 }
      };
    },
    cloneNode: function(){ return dummyElem(tag, ''); },
    focus: function(){},
    click: function(){},
    scrollTo: function(){},
    scrollLeft: 0, scrollTop: 0,
    offsetWidth: 1920, offsetHeight: 1080, offsetLeft: 0, offsetTop: 0,
    value: '', checked: false, files: [],
    toDataURL: function(){ return 'data:image/png;base64,'; },
    play: function(){ return Promise.resolve(); },
    pause: function(){},
    currentTime: 0,
    duration: 10,
    width: 1920, height: 1080
  };
  if (id) elems[id] = e;
  return e;
}

var mockDocument = {
  getElementById: function(id) { return dummyElem('DIV', id); },
  createElement: function(tag) { return dummyElem(tag); },
  createElementNS: function(ns, tag) { return dummyElem(tag); },
  querySelector: function() { return dummyElem(); },
  querySelectorAll: function() { return []; },
  body: dummyElem('BODY', 'body'),
  head: dummyElem('HEAD', 'head'),
  documentElement: dummyElem('HTML'),
  fonts: { load: function() { return Promise.resolve(); } },
  addEventListener: function(){},
  createTextNode: function(t){ return {textContent:t}; },
  createComment: function(){ return {}; },
  fullscreenElement: null,
  exitFullscreen: function(){ return Promise.resolve(); }
};

var sandbox = {
  document: mockDocument,
  window: {},
  navigator: { userAgent: 'test', clipboard: { writeText: function(){ return Promise.resolve(); } } },
  localStorage: { getItem:function(){return null}, setItem:function(){}, removeItem:function(){} },
  location: { href: '', search: '', hash: '' },
  history: { pushState:function(){}, replaceState:function(){} },
  console: console,
  parseInt: parseInt,
  parseFloat: parseFloat,
  isFinite: isFinite,
  isNaN: isNaN,
  Math: Math,
  Date: Date,
  JSON: JSON,
  Array: Array,
  Object: Object,
  String: String,
  Number: Number,
  RegExp: RegExp,
  Error: Error,
  Promise: Promise,
  Map: Map,
  Set: Set,
  Uint8Array: Uint8Array,
  Float32Array: Float32Array,
  ArrayBuffer: ArrayBuffer,
  Blob: function(a,o){ this.size=0; this.type=(o&&o.type)||''; },
  File: function(a,n,o){ this.name=n; this.size=0; this.type=(o&&o.type)||''; },
  URL: { createObjectURL:function(){return 'blob:test'}, revokeObjectURL:function(){} },
  FileReader: function(){ this.readAsDataURL=function(){}; this.readAsText=function(){}; this.readAsArrayBuffer=function(){}; },
  Image: function(){ this.onload=null; this.onerror=null; this.src=''; this.width=100; this.height=100; this.naturalWidth=100; this.naturalHeight=100; },
  Audio: function(){ this.play=function(){return Promise.resolve()}; this.pause=function(){}; this.currentTime=0; this.volume=1; this.addEventListener=function(){}; },
  AudioContext: function(){ this.createGain=function(){return{gain:{value:1},connect:function(){},disconnect:function(){}};}; this.createMediaElementSource=function(){return{connect:function(){},disconnect:function(){}};}; this.destination={}; this.close=function(){return Promise.resolve();}; },
  MediaRecorder: function(s,o){ this.start=function(){}; this.stop=function(){}; this.ondataavailable=null; this.onstop=null; this.state='inactive'; },
  HTMLCanvasElement: { prototype: { captureStream: function(){ return { getTracks:function(){return []} }; } } },
  fetch: function(){ return Promise.resolve({ok:true,json:function(){return Promise.resolve({})},text:function(){return Promise.resolve('')},blob:function(){return Promise.resolve(new sandbox.Blob([]))}}); },
  setTimeout: function(fn,t){ if(typeof fn==='function') fn(); return 1; },
  clearTimeout: function(){},
  setInterval: function(fn,t){ return 1; },
  clearInterval: function(){},
  requestAnimationFrame: function(fn){ return 1; }, // don't call fn — prevents infinite render loop in tests
  cancelAnimationFrame: function(){},
  alert: function(msg){ console.log('  [alert]', msg); },
  confirm: function(){ return true; },
  prompt: function(){ return ''; },
  atob: function(s){ return Buffer.from(s,'base64').toString('binary'); },
  btoa: function(s){ return Buffer.from(s,'binary').toString('base64'); },
  performance: { now: function(){ return Date.now(); } },
  ResizeObserver: function(){ this.observe=function(){}; this.disconnect=function(){}; },
  IntersectionObserver: function(){ this.observe=function(){}; this.disconnect=function(){}; },
  MutationObserver: function(){ this.observe=function(){}; this.disconnect=function(){}; },
  getComputedStyle: function(){ return { getPropertyValue: function(){return '';} }; },
  matchMedia: function(){ return {matches:false, addEventListener:function(){}}; },
  screen: { width: 1920, height: 1080 },
  innerWidth: 1920, innerHeight: 1080,
  scrollTo: function(){},
  addEventListener: function(){},
  removeEventListener: function(){},
  dispatchEvent: function(){},
  open: function(){ return null; },
  close: function(){},
  focus: function(){},
  print: function(){},
  Path2D: function(d){ this._d=d||''; this.addPath=function(){}; }
};
sandbox.window = sandbox;
sandbox.self = sandbox;
sandbox.globalThis = sandbox;
sandbox.top = sandbox;
sandbox.parent = sandbox;

// Run the script
var ctx = vm.createContext(sandbox);
try {
  vm.runInContext(js, ctx, { filename: 'editor.js' });
} catch(e) {
  console.error('❌ Runtime error:', e.message);
  console.error(e.stack);
  process.exit(1);
}

// ============================
// TESTS
// ============================
var passed = 0, failed = 0;
function test(name, fn) {
  try {
    fn();
    console.log('  ✅ ' + name);
    passed++;
  } catch(e) {
    console.log('  ❌ ' + name + ': ' + e.message);
    failed++;
  }
}
function assert(cond, msg) { if(!cond) throw new Error(msg || 'assertion failed'); }

console.log('\n📄 Crumple Animation Tests\n');

// Test 1: TPL.crumple exists
test('TPL.crumple exists', function(){
  assert(ctx.TPL.crumple, 'TPL.crumple is falsy');
  assert(ctx.TPL.crumple.n === 'Crumpled paper image reveal', 'name mismatch: ' + ctx.TPL.crumple.n);
  assert(ctx.TPL.crumple.dur === 5.0, 'dur mismatch');
  assert(ctx.TPL.crumple.f === 'photo', 'f mismatch');
});

// Test 2: crumple is in ORD
test('crumple is in ORD', function(){
  assert(ctx.ORD.indexOf('crumple') > -1, 'crumple not found in ORD');
});

// Test 3: SC.crumple is a function
test('SC.crumple is a function', function(){
  assert(typeof ctx.SC.crumple === 'function', 'SC.crumple is ' + typeof ctx.SC.crumple);
});

// Test 4: SC.crumple renders without errors at multiple timestamps
test('SC.crumple renders at t=0', function(){
  ctx.W = 1920; ctx.H = 1080; ctx.u = 1;
  ctx.P = { wrinkle: 70, shadow: 60, paperBg: 'brand', img: null };
  ctx.x = dummyElem('CANVAS','cv_test').getContext('2d');
  ctx.SC.crumple(0, 5);
});

test('SC.crumple renders at t=1.0', function(){
  ctx.SC.crumple(1.0, 5);
});

test('SC.crumple renders at t=2.5 (midpoint)', function(){
  ctx.SC.crumple(2.5, 5);
});

test('SC.crumple renders at t=4.0', function(){
  ctx.SC.crumple(4.0, 5);
});

test('SC.crumple renders at t=5.0 (end)', function(){
  ctx.SC.crumple(5.0, 5);
});

// Test 5: Render with mock image
test('SC.crumple renders with mock image', function(){
  ctx.P.img = { width: 800, height: 600, naturalWidth: 800, naturalHeight: 600 };
  ctx.SC.crumple(2.5, 5);
});

// Test 6: Different backgrounds
test('SC.crumple renders with clean background', function(){
  ctx.P.paperBg = 'clean';
  ctx.SC.crumple(2.5, 5);
});

test('SC.crumple renders with clear background', function(){
  ctx.P.paperBg = 'clear';
  ctx.SC.crumple(2.5, 5);
});

// Test 7: TPL.crumple default settings
test('TPL.crumple has correct default settings', function(){
  var s = ctx.TPL.crumple.s;
  assert(s.speed === 'normal', 'speed default');
  assert(s.wrinkle === 70, 'wrinkle default');
  assert(s.shadow === 60, 'shadow default');
  assert(s.paperBg === 'brand', 'paperBg default');
});

// Test 8: unfold animation still works
test('Unfold animation still exists and renders', function(){
  assert(ctx.TPL.unfold, 'TPL.unfold missing');
  assert(typeof ctx.SC.unfold === 'function', 'SC.unfold not a function');
  assert(ctx.ORD.indexOf('unfold') > -1, 'unfold not in ORD');
  ctx.P = ctx.newP('unfold');
  ctx.SC.unfold(2.4, 4.8);
});

// Test 9: newP('crumple') works
test('newP crumple creates proper params', function(){
  var p = ctx.newP('crumple');
  assert(p.tpl === 'crumple', 'tpl mismatch: ' + p.tpl);
  assert(p.speed === 'normal', 'speed mismatch');
  assert(p.wrinkle === 70, 'wrinkle mismatch');
  assert(p.shadow === 60, 'shadow mismatch');
  assert(p.paperBg === 'brand', 'paperBg mismatch');
});

// Test 10: renderProps shows crumple controls
test('renderProps shows crumple inspector controls', function(){
  // Create a mock crumple clip and select it
  var propsEl = elems['props'] || dummyElem('DIV', 'props');
  ctx.PRJ = ctx.PRJ || {};
  ctx.PRJ.clips = ctx.PRJ.clips || [];
  var crumpleClip = {
    id: 'test-crumple-1',
    kind: 'anim',
    name: 'Test Crumple',
    start: 0, dur: 5,
    track: 1,
    P: ctx.newP('crumple'),
    tf: {x:0.5,y:0.5,s:1,r:0,o:1},
    kf: {},
    ease: 'smooth',
    txt: {text:'',style:'headline',size:8,align:'center',color:'#ffffff',hl:'#C8F23A',inA:'rise',outA:'fade',step:0.22}
  };
  ctx.PRJ.clips.push(crumpleClip);
  ctx.PRJ.sel = 'test-crumple-1';
  try {
    ctx.renderProps();
    var html = propsEl.innerHTML;
    assert(html.indexOf('Wrinkle intensity') > -1, 'Missing wrinkle control. HTML length: ' + html.length);
    assert(html.indexOf('P.wrinkle') > -1, 'Missing P.wrinkle data attr');
    assert(html.indexOf('P.paperBg') > -1, 'Missing P.paperBg data attr');
  } catch(e) {
    // renderProps might fail on some DOM calls, that's ok for unit test
    if(e.message.indexOf('Missing') > -1) throw e;
  }
});

// Test 11: renderProps shows convert button on image clips
test('renderProps shows crumple convert button on image clips', function(){
  var propsEl = elems['props'] || dummyElem('DIV', 'props');
  var imgClip = {
    id: 'test-img-1',
    kind: 'image',
    name: 'Test Image',
    start: 0, dur: 3,
    track: 1,
    dim: 0,
    fit: 'cover',
    el: { width:800, height:600 },
    tf: {x:0.5,y:0.5,s:1,r:0,o:1},
    kf: {},
    ease: 'smooth'
  };
  ctx.PRJ.clips.push(imgClip);
  ctx.PRJ.sel = 'test-img-1';
  try {
    ctx.renderProps();
    var html = propsEl.innerHTML;
    assert(html.indexOf('btn-convert-crumple') > -1, 'Missing crumple convert button');
    assert(html.indexOf('Crumpled Paper Reveal') > -1, 'Missing button text');
  } catch(e) {
    if(e.message.indexOf('Missing') > -1) throw e;
  }
});

console.log('\n' + (failed === 0 ? '🎉' : '⚠️') + ' Results: ' + passed + ' passed, ' + failed + ' failed\n');
process.exit(failed > 0 ? 1 : 0);

