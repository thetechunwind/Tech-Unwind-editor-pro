// Node.js test harness for SC.unfold
var vm = require('vm');

var mockCanvas = {
  width: 1920,
  height: 1080,
  getContext: function() {
    return {
      save: function(){},
      restore: function(){},
      beginPath: function(){},
      closePath: function(){},
      moveTo: function(){},
      lineTo: function(){},
      arc: function(){},
      roundRect: function(){},
      rect: function(){},
      clip: function(){},
      fill: function(){},
      stroke: function(){},
      fillRect: function(){},
      strokeRect: function(){},
      drawImage: function(){},
      fillText: function(){},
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
  }
};

console.log("Mock canvas context created.");
