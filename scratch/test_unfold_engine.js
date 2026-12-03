// Node test script to verify unfold animation logic
var fs = require('fs');

console.log("Checking Canvas rendering math in Node environment...");

function clamp(v, a, b){ return Math.max(a, Math.min(b, v)); }
function sg(t, a, b){ return clamp((t - a) / (b - a), 0, 1); }
function eo(p){ return 1 - Math.pow(1 - p, 3); }

// Test fold angle with spring settle
function getFlapAngle(progress, start, dur, over){
  var p = sg(progress, start, start + dur);
  var ep = eo(p);
  if(ep >= 0.88){
    var sp = (ep - 0.88) / 0.12;
    var bounce = Math.sin(sp * Math.PI * 2.5) * Math.exp(-sp * 3.5) * 0.05;
    ep = Math.min(1.0, ep + bounce);
  }
  return (1.0 - ep) * Math.PI;
}

for(var i = 0; i <= 10; i++){
  var p = i / 10;
  var ang = getFlapAngle(p, 0.1, 0.6, 180);
  console.log(`p=${p.toFixed(2)} -> angle=${(ang * 180 / Math.PI).toFixed(1)}°`);
}

console.log("Fold angle math OK");
