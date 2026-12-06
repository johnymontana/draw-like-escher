import {getSetting,setSetting} from './library-store.js';
import {renderLearning} from './learning.js';
import {renderLibrary} from './library.js';
import {renderWorkshop} from './workshop.js';

const root=document.querySelector('#studio'), dialog=document.querySelector('#studio-dialog');
const dialogBody=document.querySelector('#dialog-body'), status=document.querySelector('#announcement');
const allRooms=['desk','lesson','sketchbook','bench'];
const learningRooms=new Set(['lesson','pinup','catalog','help','techniques','warmup']);
const defaults={appearance:'daylight',scale:1,leftHanded:false,reducedMotion:matchMedia('(prefers-reduced-motion: reduce)').matches,letters:true,bindings:{}};
const bindings={catalog:'l',sketchbook:'b',record:'s',reference:'r','hide-example':'h',demo:'d',measure:'v',print:'k'};
const labels={catalog:'All lessons',sketchbook:'Sketchbook',record:'Record drawing',reference:'Reference view','hide-example':'Hide or show example',demo:'Demonstration',measure:'Measure a proportion',print:'Print exercise',next:'Next',previous:'Back',play:'Play or pause','across-desk':'Across-desk view',more:'More'};
let pack, settings={...defaults}, abort, actions=new Map(), announceTimer, offlineReg, registrationError;
const elem=(tag,text)=>{const node=document.createElement(tag);if(text!==undefined)node.textContent=text;return node;};
function btn(label,run) {
  const node=elem('button',label);node.type='button';
  node.addEventListener('click',()=>Promise.resolve().then(run).catch(fail));return node;
}
function actionLink(label,href) {
  const link=elem('a',label);link.className='button';link.href=href;link.dataset.route='';return link;
}
function notify(text) {clearTimeout(announceTimer);status.textContent=text;announceTimer=setTimeout(()=>status.replaceChildren(),6500);}
function fail(err){notify(err?.message || 'The requested action could not be completed.');}
function pref() {
  const appearance=settings.appearance==='system'?(matchMedia('(prefers-color-scheme: dark)').matches?'dim':'daylight'):settings.appearance;
  document.documentElement.dataset.appearance=appearance;
  document.documentElement.dataset.reduced=Boolean(settings.reducedMotion);
  document.documentElement.style.fontSize=(100*settings.scale)+'%';
}
function show(title) {
  document.querySelector('#dialog-title').textContent=title;dialogBody.replaceChildren();
  if(!dialog.open)dialog.showModal();dialogBody.scrollTop=0;return dialogBody;
}
function section(parent,title,items) {
  const group=elem('section');group.className='menu-section';group.append(elem('h3',title));
  const buttons=elem('div');buttons.className='menu-set';buttons.append(...items);group.append(buttons);parent.append(group);
}
function choosePage(path) {if(dialog.open)dialog.close();go(path);}
function studioMenu() {
  const body=show('Studio menu');
  section(body,'Study',[actionLink('All lessons','/catalog'),actionLink('Drawing help','/help'),actionLink('Technique library','/techniques'),actionLink('One-minute warm-up','/warmup')]);
  const active=[...actions].filter(([name])=>labels[name]);
  if(active.length)section(body,'Current activity',active.map(([name,fn])=>btn(labels[name],()=>{dialog.close();return fn();})));
  section(body,'Your work',[actionLink('Find a drawing','/sketchbook'),actionLink('Skill evidence','/sketchbook/evidence'),actionLink('Portfolio','/sketchbook/portfolio'),actionLink('Backup and restore','/sketchbook/backup')]);
  section(body,'Studio',[btn('Display',display),btn('Keyboard shortcuts',keyboardPanel),btn('Reading view',reading),btn('Offline course',offlinePanel)]);
}
const inlineControl=(body,label,input)=>{const row=elem('label');row.className='pref-line';row.append(elem('span',label),input);body.append(row);};
function updatePref(key,value) {
  settings={...settings,[key]:value};pref();
  void setSetting('web.presentation',settings).catch(fail);
}
function display() {
  const body=show('Display');
  for(const [label,key,options] of [['Text size','scale',[[1,'100%'],[1.25,'125%'],[1.5,'150%'],[1.75,'175%'],[2,'200%']]],['Appearance','appearance',[['daylight','Daylight'],['dim','Dim'],['contrast','High contrast'],['system','Match system']]]]) {
    const control=elem('select');
    for(const [value,title] of options){const option=elem('option',title);option.value=value;option.selected=settings[key]===value;control.append(option);}
    control.onchange=()=>{updatePref(key,key==='scale'?Number(control.value):control.value);if(key==='scale')notify('Text size '+control.selectedOptions[0].textContent);};
    inlineControl(body,label,control);
  }
  for(const [label,key] of [['Left-handed references','leftHanded'],['Reduce motion','reducedMotion']]) {
    const control=elem('input');control.type='checkbox';control.checked=Boolean(settings[key]);control.onchange=()=>updatePref(key,control.checked);inlineControl(body,label,control);
  }
  body.append(btn('Apply and return',()=>{dialog.close();return render(false);}));
}
function keyboardPanel() {
  const body=show('Keyboard shortcuts');
  body.append(elem('p','Use Tab to reach controls and Enter to activate them. Alt+1 through Alt+4 switch rooms. F1 reads the active view. F2 opens Display, F5 Drawing help, F6 Techniques, F8 Across-desk view and F9 a warm-up.'));
  const control=elem('input');control.type='checkbox';control.checked=settings.letters;control.onchange=()=>updatePref('letters',control.checked);inlineControl(body,'Use single-letter shortcuts',control);
  for(const [name,defaultKey] of Object.entries(bindings)) {
    const input=elem('input');input.value=settings.bindings[name]||defaultKey;input.maxLength=1;input.size=2;input.pattern='[a-zA-Z]';input.autocomplete='off';
    input.onchange=()=>{
      const key=input.value.toLowerCase();
      if(!/^[a-z]$/.test(key)){input.value=settings.bindings[name]||defaultKey;notify('Choose a letter from A to Z.');return;}
      const next={...bindings,...settings.bindings};
      const other=Object.keys(next).find(id=>id!==name && next[id]===key);if(other)next[other]=next[name];next[name]=key;
      updatePref('bindings',next);keyboardPanel();
    };
    inlineControl(body,labels[name],input);
  }
  body.append(btn('Restore default shortcuts',()=>{updatePref('bindings',{});keyboardPanel();}));
}
function reading() {
  const activeDialog=[...document.querySelectorAll('dialog[open]')].filter(d=>d!==dialog).pop();
  const source=activeDialog||root;
  const readingNodes=[];
  function copy(node,parent) {
    if(node.nodeType===Node.TEXT_NODE){parent.append(document.createTextNode(node.textContent));return;}
    if(!(node instanceof Element)||node.hidden||node.getAttribute('aria-hidden')==='true'||getComputedStyle(node).display==='none'||['SCRIPT','STYLE','NOSCRIPT','DIALOG'].includes(node.tagName))return;
    if(node.tagName==='DETAILS'&&!node.open){const summary=node.querySelector(':scope > summary');if(summary)copy(summary,parent);return;}
    if(node.tagName==='IMG'||node.tagName==='SVG'||node.tagName==='CANVAS') {
      const desc=node.getAttribute('alt')||node.getAttribute('aria-label')||node.querySelector('title')?.textContent;
      if(desc)parent.append(elem('p',desc));return;
    }
    if(node.matches('select,input,textarea')) {
      const label=node.labels?.[0]?.innerText||node.getAttribute('aria-label')||'';
      const value=node.matches('select')?node.selectedOptions[0]?.textContent:node.type==='checkbox'?(node.checked?'Selected':'Unselected'):node.value;
      if(label||value)parent.append(elem('span',[label,value].filter(Boolean).join(' · ')));return;
    }
    const tag=node.tagName.toLowerCase();
    const block=elem(['h1','h2','h3','h4','p','ul','ol','li','figcaption','blockquote','dt','dd'].includes(tag)?tag:node.matches('button,a')?'span':getComputedStyle(node).display.startsWith('inline')?'span':'div');
    for(const item of node.childNodes)copy(item,block);
    if(block.textContent.trim()){if(node.matches('button,a'))block.append(' ');parent.append(block);}
  }
  for(const n of source.childNodes){const part=elem('div');copy(n,part);if(part.textContent.trim())readingNodes.push(part);}
  const body=show('Reading view');const text=elem('article');text.className='reader-content';text.append(...readingNodes);body.append(text);
}
function swMessage(worker,type) {
  return new Promise((resolve,reject)=>{
    const transfer=new MessageChannel();
    transfer.port1.onmessage=({data})=>{transfer.port1.close();data.error?reject(Error(data.error)):resolve(data);};
    worker.postMessage(type,[transfer.port2]);
  });
}
async function offlinePanel() {
  const body=show('Offline course');const line=elem('p','Checking course availability…');line.setAttribute('role','status');body.append(line);
  if(!offlineReg||registrationError){line.textContent='Offline installation needs service workers in a secure browser window. Online lessons are available here.';return;}
  let reg;
  try{reg=await navigator.serviceWorker.ready;const data=await swMessage(reg.active,'course-status');
    if(!body.contains(line))return;
    line.textContent=data.complete?'The full course is available offline on this device.':'Download the full course ('+Math.ceil(data.bytes/1e6)+' MB) to use every lesson and reference offline.';
    if(!data.complete) {
      const download=btn('Download full course',async()=>{
        download.disabled=true;line.textContent='Downloading lesson references…';
        const progress=({data})=>{if(data.type==='course-progress')line.textContent='Downloading course files · '+data.done+' of '+data.total;};
        navigator.serviceWorker.addEventListener('message',progress);
        try {await swMessage(reg.active,'download-course');line.textContent='The full course is available offline on this device.';download.remove();if(navigator.storage?.persist)await navigator.storage.persist();}
        catch(error){line.textContent=error.message+' Reconnect or free storage, then try again.';download.disabled=false;}
        finally{navigator.serviceWorker.removeEventListener('message',progress);}
      });body.append(download);
    }
    body.append(elem('p','Drawings stay in this browser. Export your sketchbook to keep a separate copy.'),actionLink('Back up sketchbook','/sketchbook/backup'));
  }catch(error){line.textContent=error.message;}
}
const routeLocation=()=>location.pathname.split('/').filter(Boolean).map(decodeURIComponent);
function go(path,opts={}) {
  const uri=new URL(path,location.origin);
  if(uri.origin!==location.origin)return;
  const target=uri.pathname+uri.search;
  if(target===location.pathname+location.search&&!opts.replace)return;
  if(dialog.open)dialog.close();
  const depth=history.state?.studioDepth||0;
  history[opts.replace?'replaceState':'pushState']({studioDepth:depth+(opts.replace?0:1)},'',target);
  return render(true);
}
function routeBack(){
  if(history.state?.studioDepth>0){history.back();return;}
  const [area,...parts]=routeLocation();
  if(area==='bench'&&parts.length)return go('/bench',{replace:true});
  if(area==='sketchbook'&&parts.length)return go('/sketchbook',{replace:true});
  return go(area==='desk'?'/catalog':'/desk',{replace:true});
}
async function locationForLesson() {
  const point=await getSetting('resume',null);
  const unit=pack.lessons.find(l=>l.id===point?.lesson_id);
  if(!unit)return '/lesson/'+pack.lessons[0].id+'/'+pack.lessons[0].steps[0].id;
  const usable=[...unit.steps,unit.transfer].some(s=>s.id===point.exercise_id);
  const pin=usable&&point.pinup_for===unit.transfer.id;
  return '/'+(pin?'pinup':'lesson')+'/'+unit.id+'/'+(usable?point.exercise_id:unit.steps[0].id);
}
async function render(focus) {
  abort?.abort();abort=new AbortController();
  const signal=abort.signal;actions=new Map();const localActions=actions;
  try {
    const route=routeLocation();
    if(!route.length||route.join('/')==='lesson'){
      const resume=await getSetting('resume',null);
      if(signal.aborted)return;
      const path=!route.length&&resume?'/desk':await locationForLesson();
      if(signal.aborted)return;
      return go(path,{replace:true});
    }
    const room=learningRooms.has(route[0])?'lesson':route[0];
    for(const link of document.querySelectorAll('[data-room]')) {
      if(link.dataset.room===room)link.setAttribute('aria-current','page');else link.removeAttribute('aria-current');
    }
    root.setAttribute('aria-busy','true');
    const ctx={root,route,query:new URLSearchParams(location.search),go,back:routeBack,pack,settings,signal,notify,refresh:()=>render(false),command:(name,fn)=>localActions.set(name,fn)};
    if(room==='sketchbook')await renderLibrary(ctx);
    else if(room==='bench')await renderWorkshop(ctx);
    else if(room==='desk'||room==='lesson')await renderLearning(ctx);
    else {root.replaceChildren(elem('h1','Page not found'),actionLink('Open the studio','/desk'));}
    if(signal.aborted)return;
    document.title=(root.querySelector('h1')?.textContent||'Studio')+' · Drawing Studio';
    if(focus){root.focus({preventScroll:true});window.scrollTo(0,0);}
  } catch(error) {
    if(signal.aborted)return;
    console.error(error);root.replaceChildren(elem('h1','Could not open this activity'),elem('p',error.message),btn('Try again',()=>render(true)),actionLink('All lessons','/catalog'));
  } finally {if(!signal.aborted)root.removeAttribute('aria-busy');}
}
document.querySelector('#menu').onclick=studioMenu;
document.querySelector('#dismiss-dialog').onclick=()=>dialog.close();
document.addEventListener('click',event=>{
  const anchor=event.target.closest?.('a[data-route]');
  if(!anchor||event.defaultPrevented||event.button!==0||event.ctrlKey||event.metaKey||event.shiftKey||event.altKey)return;
  event.preventDefault();choosePage(anchor.pathname+anchor.search);
});
window.addEventListener('popstate',()=>{if(dialog.open)dialog.close();render(true);});
function dispatch(name) {
  if(actions.has(name)){Promise.resolve().then(()=>actions.get(name)?.()).catch(fail);return true;}
  const paths={catalog:'/catalog',sketchbook:'/sketchbook',measure:'/bench/measure',help:'/help',techniques:'/techniques',warmup:'/warmup'};
  if(paths[name]){go(paths[name]);return true;}
  return false;
}
document.addEventListener('keydown',event=>{
  if(event.defaultPrevented||event.isComposing)return;
  if(event.key==='F1'){event.preventDefault();reading();return;}
  if(dialog.open||document.querySelector('dialog[open]'))return;
  const key=event.key.toLowerCase(),editing=event.target.closest?.('input,select,textarea,[contenteditable=true]');
  if((event.altKey||event.ctrlKey||event.metaKey)&&!editing&&/^[1-4]$/.test(key)){
    event.preventDefault();go('/'+allRooms[Number(key)-1]);return;
  }
  if(event.ctrlKey||event.metaKey||event.altKey)return;
  if(event.key==='F2'){event.preventDefault();display();return;}
  if(editing)return;
  if(event.key==='Escape'){
    if(!dispatch('escape'))routeBack();event.preventDefault();return;
  }
  const common={F5:'help',F6:'techniques',F8:'across-desk',F9:'warmup',ArrowRight:'next',ArrowLeft:'previous',' ':'play'};
  if(event.key===' '&&event.target.closest?.('a,button,summary'))return;
  const letters={...bindings,...settings.bindings};
  const name=common[event.key]||(settings.letters&&Object.keys(letters).find(name=>letters[name]===key));
  if(name&&dispatch(name))event.preventDefault();
  if(event.key==='?'){event.preventDefault();keyboardPanel();}
});
matchMedia('(prefers-color-scheme: dark)').addEventListener('change',pref);
async function start() {
  if('serviceWorker' in navigator) navigator.serviceWorker.register('/sw.js').then(reg=>{offlineReg=reg;}).catch(error=>{registrationError=error;});
  const response=await fetch('/data/course.json');
  if(!response.ok)throw Error('The course could not be loaded. Reconnect and try again.');
  pack=await response.json();
  const stored=await getSetting('web.presentation',{});settings={...defaults,...stored};
  settings.bindings=stored?.bindings||{};pref();
  await render(false);
}
start().catch(error=>{root.removeAttribute('aria-busy');root.replaceChildren(elem('h1','The studio could not open'),elem('p',error.message),btn('Reload',()=>location.reload()));});
