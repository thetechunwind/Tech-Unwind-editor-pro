#!/usr/bin/env python3
import sys

html_file = "Tech Unwind – Editor (3).html"
with open(html_file, "r", encoding="utf-8") as f:
    content = f.read()

# 1. Update export select dropdown
old_xtype = '''<label>File type<select id="xtype"><option value="mp4">MP4 video (H.264) + WAV audio</option><option value="png">PNG sequence in a ZIP (+ WAV audio)</option></select><small>The audio mix is saved as a separate WAV so you can drop both into DaVinci Resolve.</small></label>'''

new_xtype = '''<label>File type<select id="xtype"><option value="mp4" selected>MP4 Video with Synced Audio (H.264 + AAC)</option><option value="separate">MP4 Video + separate WAV (for DaVinci Resolve)</option><option value="png">PNG sequence in a ZIP (+ WAV)</option></select><small id="xtype-hint">Exports a single, fully playable MP4 video file with synchronized audio embedded.</small></label>'''

if old_xtype in content:
    content = content.replace(old_xtype, new_xtype, 1)
    print("1. Replaced export dropdown options.")
else:
    print("Warning: old_xtype not found, searching alternative...")
    # fallback search
    idx = content.find('id="xtype"')
    if idx != -1:
        start_label = content.rfind('<label>', 0, idx)
        end_label = content.find('</label>', idx) + 8
        content = content[:start_label] + new_xtype + content[end_label:]
        print("1. Replaced export dropdown via search range.")

# 2. Update mux function to support audio track (pure JS ISO BMFF audio track)
old_mux = '''function mux(o){var n=o.samples.length,ts=90000,dl=Math.round(ts/o.fps),mv=Math.round(n*1000/o.fps),md=n*dl,w=o.width,h=o.height,
MAT=[].concat(u32(65536),u32(0),u32(0),u32(0),u32(65536),u32(0),u32(0),u32(0),u32(1073741824)),
keys=[],sizes=[];o.samples.forEach(function(s,i){if(s.key)keys.push.apply(keys,u32(i+1));sizes.push.apply(sizes,u32(s.data.length))});
var ftyp=bx('ftyp',[s4('isom'),u32(512),s4('isom'),s4('iso2'),s4('avc1'),s4('mp41')]);
function moov(off){
var mvhd=bx('mvhd',[u32(0),u32(0),u32(0),u32(1000),u32(mv),u32(65536),u16(256),new Uint8Array(10),MAT,new Uint8Array(24),u32(2)]),
tkhd=bx('tkhd',[u32(3),u32(0),u32(0),u32(1),u32(0),u32(mv),new Uint8Array(8),u16(0),u16(0),u16(0),u16(0),MAT,u32(w*65536),u32(h*65536)]),
mdhd=bx('mdhd',[u32(0),u32(0),u32(0),u32(ts),u32(md),u16(0x55C4),u16(0)]),
hdlr=bx('hdlr',[u32(0),u32(0),s4('vide'),new Uint8Array(12),[86,105,100,101,111,72,97,110,100,108,101,114,0]]),
vmhd=bx('vmhd',[u32(1),new Uint8Array(8)]),
dinf=bx('dinf',[bx('dref',[u32(0),u32(1),bx('url ',[u32(1)])])]),
avc1=bx('avc1',[new Uint8Array(6),u16(1),new Uint8Array(16),u16(w),u16(h),u32(0x480000),u32(0x480000),u32(0),u16(1),new Uint8Array(32),u16(24),u16(65535),bx('avcC',[o.avcc])]),
stbl=bx('stbl',[bx('stsd',[u32(0),u32(1),avc1]),bx('stts',[u32(0),u32(1),u32(n),u32(dl)]),bx('stss',[u32(0),u32(keys.length/4),keys]),bx('stsc',[u32(0),u32(1),u32(1),u32(n),u32(1)]),bx('stsz',[u32(0),u32(0),u32(n),sizes]),bx('stco',[u32(0),u32(1),u32(off)])]);
return bx('moov',[mvhd,bx('trak',[tkhd,bx('mdia',[mdhd,hdlr,bx('minf',[vmhd,dinf,stbl])])])])}
var L=moov(0).length,total=0;o.samples.forEach(function(s){total+=s.data.length});
var m=moov(ftyp.length+L+8),hdr=cat([u32(8+total),s4('mdat')]);
return new Blob([ftyp,m,hdr].concat(o.samples.map(function(s){return s.data})),{type:'video/mp4'})}'''

new_mux = '''function makeEsds(asc){
  var a = Array.isArray(asc) ? new Uint8Array(asc) : asc;
  var decConfig = cat([
    [0x40], // objectTypeIndication: AAC (0x40)
    [0x15], // streamType: audio (0x05 << 2 | 1)
    [0x00, 0x00, 0x00], // bufferSizeDB (24-bit)
    u32(192000), // maxBitrate
    u32(192000), // avgBitrate
    [0x05, a.length], // tag 5 = DecSpecificInfoTag
    a
  ]);
  var esDescr = cat([
    u16(1), // ES_ID = 1
    [0x00], // streamDependence, URL, OCR flags
    [0x04, decConfig.length], // tag 4 = DecoderConfigDescrTag
    decConfig,
    [0x06, 0x01, 0x02] // tag 6 = SLConfigDescrTag
  ]);
  return bx('esds', [u32(0), [0x03, esDescr.length], esDescr]);
}

function mux(o){
  var n=o.samples.length,ts=90000,dl=Math.round(ts/o.fps),mv=Math.round(n*1000/o.fps),md=n*dl,w=o.width,h=o.height,
  MAT=[].concat(u32(65536),u32(0),u32(0),u32(0),u32(65536),u32(0),u32(0),u32(0),u32(1073741824)),
  keys=[],sizes=[];o.samples.forEach(function(s,i){if(s.key)keys.push.apply(keys,u32(i+1));sizes.push.apply(sizes,u32(s.data.length))});

  var hasAudio = o.audio && o.audio.samples && o.audio.samples.length > 0;
  var aSamples = hasAudio ? o.audio.samples : [];
  var aSr = hasAudio ? (o.audio.sampleRate || 48000) : 48000;
  var aCh = hasAudio ? (o.audio.channelCount || 2) : 2;
  var aAsc = hasAudio ? (o.audio.asc || [0x11, 0x90]) : [0x11, 0x90];
  var aSizes = [];
  var aTotal = 0;
  aSamples.forEach(function(s){ aSizes.push.apply(aSizes, u32(s.length)); aTotal += s.length; });
  var aDuration = aSamples.length * 1024;
  var aMvDur = Math.round(aSamples.length * 1024 * 1000 / aSr);
  var maxMv = Math.max(mv, hasAudio ? aMvDur : mv);

  var ftyp=bx('ftyp',[s4('isom'),u32(512),s4('isom'),s4('iso2'),s4('avc1'),s4('mp41')]);

  function moov(off){
    var mvhd=bx('mvhd',[u32(0),u32(0),u32(0),u32(1000),u32(maxMv),u32(65536),u16(256),new Uint8Array(10),MAT,new Uint8Array(24),u32(hasAudio ? 3 : 2)]),
    tkhd=bx('tkhd',[u32(3),u32(0),u32(0),u32(1),u32(0),u32(mv),new Uint8Array(8),u16(0),u16(0),u16(0),u16(0),MAT,u32(w*65536),u32(h*65536)]),
    mdhd=bx('mdhd',[u32(0),u32(0),u32(0),u32(ts),u32(md),u16(0x55C4),u16(0)]),
    hdlr=bx('hdlr',[u32(0),u32(0),s4('vide'),new Uint8Array(12),[86,105,100,101,111,72,97,110,100,108,101,114,0]]),
    vmhd=bx('vmhd',[u32(1),new Uint8Array(8)]),
    dinf=bx('dinf',[bx('dref',[u32(0),u32(1),bx('url ',[u32(1)])])]),
    avc1=bx('avc1',[new Uint8Array(6),u16(1),new Uint8Array(16),u16(w),u16(h),u32(0x480000),u32(0x480000),u32(0),u16(1),new Uint8Array(32),u16(24),u16(65535),bx('avcC',[o.avcc])]),
    stbl=bx('stbl',[bx('stsd',[u32(0),u32(1),avc1]),bx('stts',[u32(0),u32(1),u32(n),u32(dl)]),bx('stss',[u32(0),u32(keys.length/4),keys]),bx('stsc',[u32(0),u32(1),u32(1),u32(n),u32(1)]),bx('stsz',[u32(0),u32(0),u32(n),sizes]),bx('stco',[u32(0),u32(1),u32(off)])]),
    vTrak=bx('trak',[tkhd,bx('mdia',[mdhd,hdlr,bx('minf',[vmhd,dinf,stbl])])]);

    var traks = [vTrak];

    if(hasAudio){
      var vTotal = 0;
      o.samples.forEach(function(s){ vTotal += s.data.length; });
      var audioOff = off + vTotal;

      var aTkhd=bx('tkhd',[u32(3),u32(0),u32(0),u32(2),u32(0),u32(aMvDur),new Uint8Array(8),u16(0),u16(0),u16(256),u16(0),new Uint8Array(36),u32(0),u32(0)]),
      aMdhd=bx('mdhd',[u32(0),u32(0),u32(0),u32(aSr),u32(aDuration),u16(0x55C4),u16(0)]),
      aHdlr=bx('hdlr',[u32(0),u32(0),s4('soun'),new Uint8Array(12),[83,111,117,110,100,72,97,110,100,108,101,114,0]]),
      smhd=bx('smhd',[u32(0)]),
      mp4a=bx('mp4a',[new Uint8Array(6),u16(1),new Uint8Array(8),u16(aCh),u16(16),u32(0),u32(aSr*65536),makeEsds(aAsc)]),
      aStbl=bx('stbl',[
        bx('stsd',[u32(0),u32(1),mp4a]),
        bx('stts',[u32(0),u32(1),u32(aSamples.length),u32(1024)]),
        bx('stsc',[u32(0),u32(1),u32(1),u32(aSamples.length),u32(1)]),
        bx('stsz',[u32(0),u32(0),u32(aSamples.length),aSizes]),
        bx('stco',[u32(0),u32(1),u32(audioOff)])
      ]),
      aTrak=bx('trak',[aTkhd,bx('mdia',[aMdhd,aHdlr,bx('minf',[smhd,dinf,aStbl])])]);
      traks.push(aTrak);
    }

    return bx('moov',[mvhd].concat(traks));
  }

  var L=moov(0).length,vTotal=0;o.samples.forEach(function(s){vTotal+=s.data.length});
  var total = vTotal + aTotal;
  var m=moov(ftyp.length+L+8),hdr=cat([u32(8+total),s4('mdat')]);
  var parts = [ftyp, m, hdr].concat(o.samples.map(function(s){return s.data}));
  if(hasAudio) parts = parts.concat(aSamples);
  return new Blob(parts,{type:'video/mp4'});
}'''

if old_mux in content:
    content = content.replace(old_mux, new_mux, 1)
    print("2. Replaced mux function with audio-aware muxer.")
else:
    print("Error: old_mux not found!")
    sys.exit(1)

# 3. Add encodeAudioToAac and update mixdown & export logic
old_export_block = '''/* ---- audio mixdown and export ---- */
function wavOf(b){var ch=b.numberOfChannels,n=b.length,sr=b.sampleRate,buf=new ArrayBuffer(44+n*2*2),v=new DataView(buf);function ws(o,s){for(var i=0;i<s.length;i++)v.setUint8(o+i,s.charCodeAt(i))}ws(0,'RIFF');v.setUint32(4,36+n*4,true);ws(8,'WAVE');ws(12,'fmt ');v.setUint32(16,16,true);v.setUint16(20,1,true);v.setUint16(22,2,true);v.setUint32(24,sr,true);v.setUint32(28,sr*4,true);v.setUint16(32,4,true);v.setUint16(34,16,true);ws(36,'data');v.setUint32(40,n*4,true);var L=b.getChannelData(0),R=ch>1?b.getChannelData(1):L,o=44;for(var i=0;i<n;i++){var a=Math.max(-1,Math.min(1,L[i])),r=Math.max(-1,Math.min(1,R[i]));v.setInt16(o,a<0?a*32768:a*32767,true);v.setInt16(o+2,r<0?r*32768:r*32767,true);o+=4}return new Blob([buf],{type:'audio/wav'})}
async function mixdown(D){var sr=48000,oc=new OfflineAudioContext(2,Math.ceil(D*sr),sr),any=false;PRJ.clips.forEach(function(c){if(!c.buf||c.mute)return;any=true;var n=oc.createBufferSource(),g=oc.createGain();n.buffer=c.buf;g.gain.value=c.vol;if(c.fadeIn>0){g.gain.setValueAtTime(0,c.start);g.gain.linearRampToValueAtTime(c.vol,c.start+c.fadeIn)}if(c.fadeOut>0){g.gain.setValueAtTime(c.vol,c.start+c.dur-c.fadeOut);g.gain.linearRampToValueAtTime(0,c.start+c.dur)}n.connect(g);g.connect(oc.destination);n.start(c.start,c.trim,c.dur)});if(!any)return null;return wavOf(await oc.startRendering())}
async function seekAll(t){var ps=[];PRJ.clips.forEach(function(c){if(c.kind!=='video'||t<c.start||t>=c.start+c.dur)return;var v=c.el,tg=Math.min(c.srcDur-.001,c.trim+(t-c.start));if(Math.abs(v.currentTime-tg)>.001){ps.push(new Promise(function(r){var d=false,f=function(){if(!d){d=true;r()}};v.addEventListener('seeked',f,{once:true});setTimeout(f,2500);v.currentTime=tg}))}});await Promise.all(ps)}
function tick(){return new Promise(function(r){setTimeout(r,0)})}
function pad(n){return String(n).padStart(5,'0')}
async function put(b,f){if(DL){try{await DL.save({filename:f,data:b});return true}catch(e){say(e&&e.code==='declined'?'Save cancelled.':'Could not save that file.');return false}}var a=document.createElement('a');a.href=URL.createObjectURL(b);a.download=f;a.click();return true}
async function encodeProject(cfg,n,fps,oc,w,h,D,mode){var out=[],desc=null,err=null,ts=[],enc=new VideoEncoder({output:function(c,meta){var d=new Uint8Array(c.byteLength);c.copyTo(d);out.push({data:d,key:c.type==='key'});ts.push(c.timestamp);if(meta&&meta.decoderConfig&&meta.decoderConfig.description)desc=new Uint8Array(meta.decoderConfig.description)},error:function(e){err=e}});
enc.configure(cfg);for(var i=0;i<n;i++){if(err)throw err;var t=i*D/n;await seekAll(t);compose(oc,w,h,t,mode);var vf=new VideoFrame(oc,{timestamp:Math.round(i*1e6/fps),duration:Math.round(1e6/fps)});enc.encode(vf,{keyFrame:i%(fps*2)===0});vf.close();while(enc.encodeQueueSize>6)await new Promise(function(r){setTimeout(r,4)});if(i%3===0){say('Rendering frame '+(i+1)+' of '+n+' at '+w+' × '+h+'…');await tick()}}
await enc.flush();enc.close();if(err)throw err;return{out:out,desc:desc,mono:out.length===n&&ts.every(function(v,k){return k===0||v>ts[k-1]})}}
async function exportMp4(sc,fps,D){var w=PRJ.w*sc,h=PRJ.h*sc,n=Math.max(1,Math.round(D*fps)),oc=document.createElement('canvas');oc.width=w;oc.height=h;var mbs=Math.ceil(w/16)*Math.ceil(h/16),mbps=mbs*fps,lv=(mbps<=245760&&mbs<=8192)?'28':(mbps<=522240&&mbs<=8704)?'2A':(mbps<=983040&&mbs<=36864)?'33':'34',bit=Math.min(80e6,Math.max(8e6,Math.round(w*h*fps*.2))),mode=PRJ.bg==='clear'?'chroma':PRJ.bg,done=false,cands=['avc1.6400'+lv,'avc1.4D00'+lv,'avc1.4200'+lv];
for(var c=0;c<cands.length&&!done;c++){var cfg={codec:cands[c],width:w,height:h,bitrate:bit,framerate:fps,avc:{format:'avc'},latencyMode:'quality'},sup=await VideoEncoder.isConfigSupported(cfg);if(!sup.supported)continue;var r=await encodeProject(cfg,n,fps,oc,w,h,D,mode);if(!r.mono||!r.desc)continue;done=true;say('Packing MP4…');var b=mux({width:w,height:h,fps:fps,avcc:r.desc,samples:r.out});if(!await put(b,'tech-unwind-edit-'+w+'x'+h+'-'+fps+'fps.mp4'))return}
if(!done){say('Your browser can’t encode MP4 at '+w+' × '+h+'. Try Standard resolution or the PNG sequence.');return}return mode==='chroma'?'(transparent areas exported on green screen) ':''}
async function exportPng(sc,fps,D){var w=PRJ.w*sc,h=PRJ.h*sc,n=Math.max(1,Math.round(D*fps)),oc=document.createElement('canvas');oc.width=w;oc.height=h;var files=[];for(var i=0;i<n;i++){var t=i*D/n;await seekAll(t);compose(oc,w,h,t);var b=await new Promise(function(r){oc.toBlob(r,'image/png')});files.push({name:'tech-unwind-edit_'+pad(i+1)+'.png',blob:b});if(i%2===0){say('Rendering frame '+(i+1)+' of '+n+'…');await tick()}}
say('Packing ZIP…');var z=await zip(files);return await put(z,'tech-unwind-edit-png-sequence.zip')?'':null}
$('exp').onclick=async function(){if(busy)return;var D=projDur();if(D<=0){say('Add something to the timeline first.');return}busy=true;$('exp').disabled=true;if(PLAY)setPlay(false);var note='';
try{var sc=+$('xres').value,fps=PRJ.fps,ty=$('xtype').value;if(ty==='mp4'&&(typeof VideoEncoder==='undefined'||typeof VideoFrame==='undefined')){say('This browser can’t encode MP4 directly. Use Chrome or Edge, or choose PNG sequence.')}else{var r=ty==='mp4'?await exportMp4(sc,fps,D):await exportPng(sc,fps,D);if(r!=null){say('Mixing audio…');var wv=await mixdown(D);if(wv)await put(wv,'tech-unwind-edit-audio.wav');say('Export finished '+(r||'')+(wv?'with a separate WAV audio file.':'(no audio in this project).'))}}}
catch(e){say('Export failed: '+(e&&e.message||e)+'. Try Standard resolution.')}
busy=false;$('exp').disabled=false;seek(PH)};'''

new_export_block = '''/* ---- audio mixdown and export ---- */
function wavOf(b){var ch=b.numberOfChannels,n=b.length,sr=b.sampleRate,buf=new ArrayBuffer(44+n*2*2),v=new DataView(buf);function ws(o,s){for(var i=0;i<s.length;i++)v.setUint8(o+i,s.charCodeAt(i))}ws(0,'RIFF');v.setUint32(4,36+n*4,true);ws(8,'WAVE');ws(12,'fmt ');v.setUint32(16,16,true);v.setUint16(20,1,true);v.setUint16(22,2,true);v.setUint32(24,sr,true);v.setUint32(28,sr*4,true);v.setUint16(32,4,true);v.setUint16(34,16,true);ws(36,'data');v.setUint32(40,n*4,true);var L=b.getChannelData(0),R=ch>1?b.getChannelData(1):L,o=44;for(var i=0;i<n;i++){var a=Math.max(-1,Math.min(1,L[i])),r=Math.max(-1,Math.min(1,R[i]));v.setInt16(o,a<0?a*32768:a*32767,true);v.setInt16(o+2,r<0?r*32768:r*32767,true);o+=4}return new Blob([buf],{type:'audio/wav'})}

async function mixdown(D){
  var sr=48000,oc=new OfflineAudioContext(2,Math.ceil(D*sr),sr),any=false;
  PRJ.clips.forEach(function(c){
    if(!c.buf||c.mute)return;
    any=true;
    var n=oc.createBufferSource(),g=oc.createGain();
    n.buffer=c.buf;
    g.gain.value=c.vol;
    if(c.fadeIn>0){g.gain.setValueAtTime(0,c.start);g.gain.linearRampToValueAtTime(c.vol,c.start+c.fadeIn)}
    if(c.fadeOut>0){g.gain.setValueAtTime(c.vol,c.start+c.dur-c.fadeOut);g.gain.linearRampToValueAtTime(0,c.start+c.dur)}
    n.connect(g);g.connect(oc.destination);n.start(c.start,c.trim,c.dur)
  });
  if(!any)return null;
  var rendered = await oc.startRendering();
  return { buffer: rendered, blob: wavOf(rendered) };
}

async function encodeAudioToAac(audioBuffer){
  if(typeof AudioEncoder==='undefined'||typeof AudioData==='undefined') return null;
  try {
    var sr = audioBuffer.sampleRate, ch = audioBuffer.numberOfChannels;
    var isSup = await AudioEncoder.isConfigSupported({codec:'mp4a.40.2',sampleRate:sr,numberOfChannels:ch,bitrate:192000});
    if(!isSup||!isSup.supported) return null;

    var samples=[],asc=null;
    var enc=new AudioEncoder({
      output:function(chunk,meta){
        var d=new Uint8Array(chunk.byteLength);
        chunk.copyTo(d);
        samples.push(d);
        if(meta&&meta.decoderConfig&&meta.decoderConfig.description){
          asc=new Uint8Array(meta.decoderConfig.description);
        }
      },
      error:function(e){console.warn('AudioEncoder error:',e)}
    });
    enc.configure({codec:'mp4a.40.2',sampleRate:sr,numberOfChannels:ch,bitrate:192000});

    var totalFrames=audioBuffer.length;
    var ch0=audioBuffer.getChannelData(0);
    var ch1=ch>1?audioBuffer.getChannelData(1):ch0;
    var chunkSize=4096;

    for(var i=0;i<totalFrames;i+=chunkSize){
      var frames=Math.min(chunkSize,totalFrames-i);
      var sub0=ch0.subarray(i,i+frames);
      var sub1=ch1.subarray(i,i+frames);
      var planarData=new Float32Array(frames*2);
      planarData.set(sub0,0);
      planarData.set(sub1,frames);

      var ad=new AudioData({
        format:'f32-planar',
        sampleRate:sr,
        numberOfFrames:frames,
        numberOfChannels:2,
        timestamp:Math.round(i*1e6/sr),
        data:planarData
      });
      enc.encode(ad);
      ad.close();
    }
    await enc.flush();
    enc.close();

    if(!asc||!asc.length){
      var srMap={96000:0,88200:1,64000:2,48000:3,44100:4,32000:5,24000:6,22050:7,16000:8};
      var sIdx=srMap[sr]!==undefined?srMap[sr]:3;
      var b0=(2<<3)|(sIdx>>1);
      var b1=((sIdx&1)<<7)|(ch<<3);
      asc=new Uint8Array([b0,b1]);
    }

    return {samples:samples,asc:asc,sampleRate:sr,channelCount:ch};
  } catch(e){
    console.warn('Client AAC encode exception:',e);
    return null;
  }
}

async function seekAll(t){var ps=[];PRJ.clips.forEach(function(c){if(c.kind!=='video'||t<c.start||t>=c.start+c.dur)return;var v=c.el,tg=Math.min(c.srcDur-.001,c.trim+(t-c.start));if(Math.abs(v.currentTime-tg)>.001){ps.push(new Promise(function(r){var d=false,f=function(){if(!d){d=true;r()}};v.addEventListener('seeked',f,{once:true});setTimeout(f,2500);v.currentTime=tg}))}});await Promise.all(ps)}
function tick(){return new Promise(function(r){setTimeout(r,0)})}
function pad(n){return String(n).padStart(5,'0')}
async function put(b,f){if(DL){try{await DL.save({filename:f,data:b});return true}catch(e){say(e&&e.code==='declined'?'Save cancelled.':'Could not save that file.');return false}}var a=document.createElement('a');a.href=URL.createObjectURL(b);a.download=f;a.click();return true}
async function encodeProject(cfg,n,fps,oc,w,h,D,mode){var out=[],desc=null,err=null,ts=[],enc=new VideoEncoder({output:function(c,meta){var d=new Uint8Array(c.byteLength);c.copyTo(d);out.push({data:d,key:c.type==='key'});ts.push(c.timestamp);if(meta&&meta.decoderConfig&&meta.decoderConfig.description)desc=new Uint8Array(meta.decoderConfig.description)},error:function(e){err=e}});
enc.configure(cfg);for(var i=0;i<n;i++){if(err)throw err;var t=i*D/n;await seekAll(t);compose(oc,w,h,t,mode);var vf=new VideoFrame(oc,{timestamp:Math.round(i*1e6/fps),duration:Math.round(1e6/fps)});enc.encode(vf,{keyFrame:i%(fps*2)===0});vf.close();while(enc.encodeQueueSize>6)await new Promise(function(r){setTimeout(r,4)});if(i%3===0){say('Rendering frame '+(i+1)+' of '+n+' at '+w+' × '+h+'…');await tick()}}
await enc.flush();enc.close();if(err)throw err;return{out:out,desc:desc,mono:out.length===n&&ts.every(function(v,k){return k===0||v>ts[k-1]})}}

async function exportMp4WithAudio(sc,fps,D,audData,separateWav){
  var w=PRJ.w*sc,h=PRJ.h*sc,n=Math.max(1,Math.round(D*fps)),oc=document.createElement('canvas');oc.width=w;oc.height=h;
  var mbs=Math.ceil(w/16)*Math.ceil(h/16),mbps=mbs*fps,lv=(mbps<=245760&&mbs<=8192)?'28':(mbps<=522240&&mbs<=8704)?'2A':(mbps<=983040&&mbs<=36864)?'33':'34',bit=Math.min(80e6,Math.max(8e6,Math.round(w*h*fps*.2))),mode=PRJ.bg==='clear'?'chroma':PRJ.bg,done=false,cands=['avc1.6400'+lv,'avc1.4D00'+lv,'avc1.4200'+lv];

  for(var c=0;c<cands.length&&!done;c++){
    var cfg={codec:cands[c],width:w,height:h,bitrate:bit,framerate:fps,avc:{format:'avc'},latencyMode:'quality'},sup=await VideoEncoder.isConfigSupported(cfg);
    if(!sup.supported)continue;
    var r=await encodeProject(cfg,n,fps,oc,w,h,D,mode);
    if(!r.mono||!r.desc)continue;
    done=true;

    // 1. If separate WAV is requested
    if(separateWav){
      say('Packing MP4 video & audio…');
      var rawVidBlob = mux({width:w,height:h,fps:fps,avcc:r.desc,samples:r.out});
      await put(rawVidBlob,'tech-unwind-video-'+w+'x'+h+'-'+fps+'fps.mp4');
      if(audData&&audData.blob) await put(audData.blob,'tech-unwind-audio.wav');
      say('Export finished with separate MP4 and WAV files (for DaVinci Resolve).');
      return true;
    }

    // 2. No audio on timeline: export clean MP4
    if(!audData||!audData.blob){
      say('Packing MP4 (no audio on timeline)…');
      var b=mux({width:w,height:h,fps:fps,avcc:r.desc,samples:r.out});
      await put(b,'tech-unwind-video-'+w+'x'+h+'-'+fps+'fps.mp4');
      say('Export finished (no audio in project).');
      return true;
    }

    // 3. Audio present: Try high-speed server muxing first (FFmpeg lossless copy)
    say('Muxing video with audio…');
    var rawVidBlob = mux({width:w,height:h,fps:fps,avcc:r.desc,samples:r.out});
    try {
      var sCheck = await fetch('http://127.0.0.1:8765/status',{method:'GET'});
      var sData = await sCheck.json();
      if(sData&&sData.has_ffmpeg){
        say('Merging video and audio via FFmpeg…');
        var fd=new FormData();
        fd.append('video',rawVidBlob,'video.mp4');
        fd.append('audio',audData.blob,'audio.wav');
        var mResp=await fetch('http://127.0.0.1:8765/mux',{method:'POST',body:fd});
        if(mResp.ok){
          var finalBlob=await mResp.blob();
          await put(finalBlob,'tech-unwind-video-'+w+'x'+h+'-'+fps+'fps.mp4');
          say('Export complete! Downloaded single MP4 with synced audio.');
          return true;
        }
      }
    } catch(err){
      console.log('Server mux fallback to browser:',err);
    }

    // 4. Server offline or failed: In-browser AAC encode & MP4 audio track mux
    say('Encoding AAC audio in browser…');
    var aacData = await encodeAudioToAac(audData.buffer);
    if(aacData&&aacData.samples.length>0){
      say('Packing combined MP4 with AAC audio track…');
      var combinedBlob = mux({
        width:w,
        height:h,
        fps:fps,
        avcc:r.desc,
        samples:r.out,
        audio:aacData
      });
      await put(combinedBlob,'tech-unwind-video-'+w+'x'+h+'-'+fps+'fps.mp4');
      say('Export complete! Downloaded single MP4 with synced audio.');
      return true;
    }

    // 5. If AAC encoder unsupported in browser, download combined video and notify
    say('Packing MP4…');
    await put(rawVidBlob,'tech-unwind-video-'+w+'x'+h+'-'+fps+'fps.mp4');
    await put(audData.blob,'tech-unwind-audio.wav');
    say('Export complete! (Saved MP4 video and separate WAV audio)');
    return true;
  }

  if(!done){
    say('Your browser can’t encode MP4 at '+w+' × '+h+'. Try Standard resolution or the PNG sequence.');
    return false;
  }
  return true;
}

async function exportPng(sc,fps,D){var w=PRJ.w*sc,h=PRJ.h*sc,n=Math.max(1,Math.round(D*fps)),oc=document.createElement('canvas');oc.width=w;oc.height=h;var files=[];for(var i=0;i<n;i++){var t=i*D/n;await seekAll(t);compose(oc,w,h,t);var b=await new Promise(function(r){oc.toBlob(r,'image/png')});files.push({name:'tech-unwind-edit_'+pad(i+1)+'.png',blob:b});if(i%2===0){say('Rendering frame '+(i+1)+' of '+n+'…');await tick()}}
say('Packing ZIP…');var z=await zip(files);return await put(z,'tech-unwind-edit-png-sequence.zip')?'':null}

$('exp').onclick=async function(){
  if(busy)return;
  var D=projDur();
  if(D<=0){say('Add something to the timeline first.');return}
  busy=true;
  $('exp').disabled=true;
  if(PLAY)setPlay(false);

  try{
    var sc=+$('xres').value,fps=PRJ.fps,ty=$('xtype').value;
    if(ty!=='png'&&(typeof VideoEncoder==='undefined'||typeof VideoFrame==='undefined')){
      say('This browser can’t encode MP4 directly. Use Chrome or Edge, or choose PNG sequence.');
    } else if(ty==='png'){
      var r=await exportPng(sc,fps,D);
      if(r!=null){
        say('Mixing audio…');
        var aud=await mixdown(D);
        if(aud&&aud.blob) await put(aud.blob,'tech-unwind-edit-audio.wav');
        say('PNG sequence export finished.');
      }
    } else {
      // Mixing audio track
      say('Mixing audio track…');
      var audData = await mixdown(D);
      var isSeparate = (ty === 'separate');
      await exportMp4WithAudio(sc,fps,D,audData,isSeparate);
    }
  } catch(e){
    say('Export failed: '+(e&&e.message||e)+'. Try Standard resolution.');
    console.error('Export exception:',e);
  } finally {
    busy=false;
    $('exp').disabled=false;
    seek(PH);
  }
};'''

if old_export_block in content:
    content = content.replace(old_export_block, new_export_block, 1)
    print("3. Replaced export block with full audio muxing workflow.")
else:
    print("Error: old_export_block not found!")
    sys.exit(1)

with open(html_file, "w", encoding="utf-8") as f:
    f.write(content)

print("Updated Tech Unwind – Editor (3).html successfully!")

