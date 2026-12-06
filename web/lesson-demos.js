import {setSetting} from './library-store.js';
import {button, disclosure, el, oriented} from './lesson-ui.js';

export async function demoData(unit, meta, signal) {
  const url = new URL(unit.base+meta.path, location.origin);
  const response = await fetch(url,{signal});
  if (!response.ok) throw new Error('The demonstration could not be loaded. Reconnect to download this lesson.');
  return {data:await response.json(), base:new URL('.',url).href};
}
function length(data) {
  if (data.photographs) return (data.photographs.length-1)*1000;
  return Math.max(1,...data.strokes.map(s=>s.start_ms+s.duration_ms),
    ...data.stills.map(s=>s.at_ms),...(data.dissolve?.keyframes || []).map(k=>k.at_ms));
}
function mixAt(frames,time) {
  const next=frames.findIndex(f=>f.at_ms>time);
  if (next<0) return frames.at(-1).mix;
  if (!next) return frames[0].mix;
  const a=frames[next-1], b=frames[next];
  return a.mix+(b.mix-a.mix)*(time-a.at_ms)/(b.at_ms-a.at_ms);
}
// Follow cumulative stroke length so uneven spacing between authored points does not change speed.
function pencil(g,s,progress) {
  if (s.points.length<2 || progress<=0) return;
  const pts=s.points;
  let remaining=Infinity;
  if (progress<1) {
    let total=0;
    for(let i=1;i<pts.length;i++) total+=Math.hypot(pts[i][0]-pts[i-1][0],pts[i][1]-pts[i-1][1]);
    remaining=total*progress;
  }
  g.strokeStyle='rgba(38,36,32,'+Math.max(.14,s.tone)+')';
  g.lineCap='round';g.lineJoin='round';
  for(let i=1;i<pts.length && remaining>0;i++){
    const a=pts[i-1],b=pts[i],len=Math.hypot(b[0]-a[0],b[1]-a[1]);
    const f=len===0?1:Math.min(1,remaining/len);
    g.lineWidth=Math.max(.35,s.width[0]+(s.width[1]-s.width[0])*(a[2]+b[2])/2);
    g.beginPath();g.moveTo(a[0],a[1]);g.lineTo(a[0]+(b[0]-a[0])*f,a[1]+(b[1]-a[1])*f);g.stroke();
    remaining-=len;
  }
}
function renderDrawing(canvas,data,time,left,photos) {
  const {width,height}=data.plate;
  const g=canvas.getContext('2d');
  const scale=Math.min(2,window.devicePixelRatio||1);
  if(canvas.width!==Math.round(width*scale) || canvas.height!==Math.round(height*scale)){
    canvas.width=Math.round(width*scale);canvas.height=Math.round(height*scale);
  }
  g.setTransform(canvas.width/width,0,0,canvas.height/height,0,0);
  g.fillStyle='#fbf9f2';g.fillRect(0,0,width,height);
  if (left) {g.translate(width,0);g.scale(-1,1);}
  if(data.dissolve && photos.every(img=>img.complete && img.naturalWidth)){
    g.drawImage(photos[0],0,0,width,height);g.globalAlpha=mixAt(data.dissolve.keyframes,time);
    g.drawImage(photos[1],0,0,width,height);g.globalAlpha=1;
  }
  for(const s of data.backdrop||[]) pencil(g,s,1);
  for(const h of data.highlights||[]){
    if(time<h.from_ms || time>h.until_ms)continue;
    g.lineWidth=h.width;g.strokeStyle='rgba(75,143,151,.45)';g.beginPath();
    h.points.forEach(([x,y],i)=>i?g.lineTo(x,y):g.moveTo(x,y));g.stroke();
  }
  for(const s of data.strokes){
    if(time>=s.start_ms) pencil(g,s,Math.min(1,(time-s.start_ms)/Math.max(1,s.duration_ms)));
  }
  const gaze=data.gaze||[];
  const k=gaze.findIndex(p=>p.at_ms>time);
  if(k>0){const a=gaze[k-1],b=gaze[k];const f=(time-a.at_ms)/(b.at_ms-a.at_ms);
    g.beginPath();g.strokeStyle='#377f90';g.lineWidth=2;g.arc(a.x+(b.x-a.x)*f,a.y+(b.y-a.y)*f,8,0,2*Math.PI);g.stroke();}
}
export function demoPlayer(ctx,unit,meta,loaded,{startStill=0,playbackRate=1}={}) {
  const {data,base}=loaded;let left=ctx.settings.leftHanded;
  const root=el('section',{class:'demo-player','aria-label':data.title});
  const photosMode=Boolean(data.photographs);
  const stills=photosMode?data.photographs.map((p,i)=>({at_ms:i*1000,text:p.text})):data.stills;
  const stops=photosMode?stills.map(s=>s.at_ms):[...new Set([0,...data.strokes.map(s=>s.start_ms+s.duration_ms),length(data)])].sort((a,b)=>a-b);
  const stillsOnly=Boolean(ctx.settings.reducedMotion || meta.stills_only || photosMode);
  let reduced=stillsOnly,repeat=false;
  const end=length(data), captions=photosMode?stills:[...(data.captions||[]),...data.strokes.filter(s=>s.caption).map(s=>({at_ms:s.start_ms,text:s.caption}))].sort((a,b)=>a.at_ms-b.at_ms);
  let time=stills[startStill]?.at_ms||0, frame=null, playing=false,previous=0,rate=playbackRate,displayIndex=-1;
  const img=el('img',{class:'demo-photo',alt:''});
  const canvas=el('canvas',{class:'demo-canvas','aria-label':meta.description,role:'img'});
  const cap=el('p',{class:'demo-caption'});
  const scale=el('input',{type:'range',min:0,max:end,step:1,'aria-label':'Demonstration position',value:time});
  const photos=data.dissolve?[data.dissolve.sharp,data.dissolve.grouped].map(path=>{const img=new Image();img.src=new URL(path,base);return img;}):[];
  function paint(){
    if (ctx.signal.aborted) return;
    const index=Math.max(0,stills.findLastIndex(s=>s.at_ms<=time));
    if(photosMode && displayIndex!==index){
      const p=data.photographs[index];img.src=new URL(left?p.left:p.right,base);img.alt=oriented(unit,p.text,left);displayIndex=index;
    }
    if(!photosMode)renderDrawing(canvas,data,time,left,photos);
    const caption=(reduced?stills:captions).findLast(s=>s.at_ms<=time)?.text || meta.description;
    cap.textContent=oriented(unit,caption,left);
    scale.value=String(Math.round(time));
    scale.setAttribute('aria-valuetext',photosMode?'Frame '+(index+1)+' of '+stills.length:(time/1000).toFixed(1)+' seconds');
  }
  const play=button('Play',toggle);play.dataset.action='play';
  function stop(){playing=false;cancelAnimationFrame(frame);frame=null;previous=0;play.textContent='Play';}
  function tick(now){if(ctx.signal.aborted||!playing)return stop();if(previous)time=Math.min(end,time+(now-previous)*rate);
    previous=now;paint();if(time>=end){if(!repeat)return stop();time=0;}frame=requestAnimationFrame(tick);}
  function toggle(){if(reduced)return; if(playing){stop();return;}if(time>=end)time=0;playing=true;
    play.textContent='Pause';frame=requestAnimationFrame(tick);}
  function jump(at){stop();time=Math.max(0,Math.min(end,at));paint();}
  function step(dir){const marks=reduced?stills.map(s=>s.at_ms):stops; jump(dir>0?(marks.find(t=>t>time+1)??end):(marks.findLast(t=>t<time-1)??0));}
  scale.addEventListener('input',()=>jump(Number(scale.value)));
  const controls=el('div',{class:'learning-actions'}),position=el('div',{});
  const speed=el('select',{'aria-label':'Playback speed',onchange:e=>{
    rate=Number(e.target.value);setSetting('demo.speed',rate).catch(error=>ctx.notify(error.message));
  }},[.25,.5,.75,1].map(n=>el('option',{value:n,selected:n===rate},n+'×')));
  function controlsForMode(){
    const advance=photosMode?'photo':reduced?'still':'mark';
    const items=[button('Previous '+advance,()=>step(-1)),button('Next '+advance,()=>step(1))];
    if(!reduced){
      const loop=button(repeat?'Repeat on':'Repeat off',()=>{
        repeat=!repeat;loop.textContent=repeat?'Repeat on':'Repeat off';loop.setAttribute('aria-pressed',String(repeat));
      });
      loop.setAttribute('aria-pressed',String(repeat));items.unshift(play);items.push(speed,loop);
    }
    if(photosMode){
      const hand=button(left?'Show right hand':'Show left hand',()=>{
        left=!left;displayIndex=-1;hand.textContent=left?'Show right hand':'Show left hand';paint();
      });items.push(hand);
    }
    if(!stillsOnly)items.push(button(reduced?'Show motion':'Show stills',()=>{
      reduced=!reduced;
      if(reduced)jump(stills.findLast(s=>s.at_ms<=time)?.at_ms||0);
      controlsForMode();
    }));
    controls.replaceChildren(...items);position.replaceChildren(reduced?el('p',{class:'muted'},photosMode?'Pencil grip photographs':'Captioned stills'):scale);
  }
  controlsForMode();
  root.append(el('h3',{},data.title),el('figure',{},photosMode?img:canvas,el('figcaption',{},cap)),controls,position,
    disclosure('Captioned storyboard',el('ol',{},stills.map((s,i)=>el('li',{},button('Still '+(i+1),()=>jump(s.at_ms)), ' '+oriented(unit,s.text,left))))),
    disclosure('Demonstration credits',el('p',{},meta.attribution),el('p',{},meta.source),el('p',{},meta.rights)));
  root.tabIndex=0;
  root.addEventListener('keydown',e=>{
    if(e.target!==root)return;
    if(e.key===' '&&!reduced){e.preventDefault();toggle();}
    if(['Home','End'].includes(e.key)){e.preventDefault();jump(e.key==='End'?end:0);}
    if(['ArrowRight','ArrowLeft'].includes(e.key)){e.preventDefault();e.stopPropagation();step(e.key==='ArrowRight'?1:-1);}
  });
  ctx.signal.addEventListener('abort',stop,{once:true});
  photos.forEach(image=>image.addEventListener('load',paint,{once:true}));
  paint();
  return root;
}
