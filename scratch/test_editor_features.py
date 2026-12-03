#!/usr/bin/env python3
"""
Test editor features in Tech Unwind – Editor (3).html:
- Multi-track visual engine
- Multi-audio track mixing
- Portrait workspace toggle
"""
import subprocess, sys

test_js = """
var fs = require('fs');
var vm = require('vm');
var html = fs.readFileSync('Tech Unwind – Editor (3).html', 'utf8');

// Mock browser DOM environment for testing editor scripts
var mockStorage = {};
var sandbox = {
  window: {
    localStorage: {
      getItem: function(k){ return mockStorage[k] || null; },
      setItem: function(k, v){ mockStorage[k] = String(v); }
    },
    addEventListener: function(){},
    removeEventListener: function(){},
    localStorage: {
    getItem: function(k){ return mockStorage[k] || null; },
    setItem: function(k, v){ mockStorage[k] = String(v); }
  },
  performance: { now: function(){ return 0; } },
    AudioContext: function(){ return {}; },
    webkitAudioContext: function(){ return {}; }
  },
  document: {
    getElementById: function(id){
      return {
        id: id,
        value: id === 'psz' ? '1920x1080' : '',
        style: {},
        appendChild: function(){},
        classList: {
          contains: function(){ return false; },
          toggle: function(){ return true; },
          add: function(){},
          remove: function(){}
        },
        addEventListener: function(){},
        querySelectorAll: function(){ return []; },
        querySelector: function(){ return null; },
        getContext: function(){
          return {
            setTransform: function(){},
            clearRect: function(){},
            fillRect: function(){},
            save: function(){},
            restore: function(){},
            translate: function(){},
            rotate: function(){},
            scale: function(){},
            drawImage: function(){},
            measureText: function(){ return { width: 50 }; }
          };
        }
      };
    },
    querySelector: function(sel){
      return {
        classList: {
          contains: function(c){ return false; },
          toggle: function(c, v){ return v !== undefined ? v : true; },
          add: function(){},
          remove: function(){}
        },
        style: {},
        addEventListener: function(){}
      };
    },
    querySelectorAll: function(){ return []; },
    addEventListener: function(){},
    createElement: function(tag){
      return {
        tagName: tag,
        style: {},
        classList: { add: function(){}, remove: function(){} },
        addEventListener: function(){},
        getContext: function(){ return { setTransform: function(){}, clearRect: function(){}, fillRect: function(){} }; }
      };
    },
    body: { style: {}, appendChild: function(){} },
    fonts: { load: function(){ return Promise.resolve(); } }
  },
  localStorage: {
    getItem: function(k){ return mockStorage[k] || null; },
    setItem: function(k, v){ mockStorage[k] = String(v); }
  },
  performance: { now: function(){ return 0; } },
  Path2D: function(){ return {}; },
  console: console,
  setTimeout: setTimeout,
  setInterval: setInterval,
  requestAnimationFrame: function(){},
  URL: { createObjectURL: function(){ return ''; } },
  Set: Set,
  Proxy: Proxy,
  Array: Array,
  Math: Math,
  parseFloat: parseFloat,
  parseInt: parseInt,
  isFinite: isFinite,
  JSON: JSON
};
sandbox.window.document = sandbox.document;

var scripts = html.match(/<script[^>]*>([\\s\\S]*?)<\\/script>/gi) || [];
// Run script block 1 (the main editor script)
var innerScript = scripts[1].replace(/<script[^>]*>/, '').replace(/<\\/script>/, '');

try {
  vm.createContext(sandbox);
  vm.runInContext(innerScript, sandbox);
  console.log('✅ Editor JS loaded successfully into sandbox!');

  // Test 1: getTracks() and default tracks
  var tracks = sandbox.getTracks();
  console.log('Total tracks defined:', tracks.length);
  if(tracks.length < 7) throw new Error('Expected at least 7 tracks, got ' + tracks.length);

  var vTracks = sandbox.getVisualTracks();
  var aTracks = sandbox.getAudioTracks();
  console.log('Visual layers count:', vTracks.length, 'Names:', vTracks.map(function(t){ return t.name; }));
  console.log('Audio tracks count:', aTracks.length, 'Names:', aTracks.map(function(t){ return t.name; }));
  if(vTracks.length < 4) throw new Error('Expected at least 4 visual layers');
  if(aTracks.length < 3) throw new Error('Expected at least 3 audio tracks');

  // Test 2: addVisualTrack and addAudioTrack
  var newV = sandbox.addVisualTrack('Extra Visual Layer 6');
  console.log('Added visual layer:', newV.name, 'New total visual:', sandbox.getVisualTracks().length);
  var newA = sandbox.addAudioTrack('Special SFX Track 5');
  console.log('Added audio track:', newA.name, 'New total audio:', sandbox.getAudioTracks().length);

  // Test 3: findAvailableTrack
  var freeV = sandbox.findAvailableTrack('visual', 0, 4);
  console.log('Found available visual track at 0s:', freeV);
  var freeA = sandbox.findAvailableTrack('audio', 0, 10);
  console.log('Found available audio track at 0s:', freeA);

  // Test 4: TRK transparent proxy
  console.log('TRK[0]:', sandbox.TRK[0]);
  console.log('TRK[3] (audio):', sandbox.TRK[3]);
  console.log('TRK length:', sandbox.TRK.length);

  // Test 5: togglePortraitWorkspace function exists
  if(typeof sandbox.togglePortraitWorkspace !== 'function') throw new Error('togglePortraitWorkspace function not defined');
  sandbox.togglePortraitWorkspace(true);
  console.log('togglePortraitWorkspace(true) executed cleanly!');

  console.log('\\n🎉 ALL TESTS PASSED SUCCESSFULLY!');
} catch(e) {
  console.error('Test error:', e);
  process.exit(1);
}
""";

p = subprocess.run(["node", "-e", test_js], capture_output=True, text=True)
print(p.stdout)
if p.stderr:
    print(p.stderr)
sys.exit(p.returncode)
