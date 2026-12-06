import {
  listPages,getPage,getPhoto,getSetting,setSetting,updateSetting,getEdition,editEdition,
  newDrawing,getDraft,putDraft,deleteDraft,offeredPage,saveDrawing,answerCheck,evidence,isPracticeOnly,
  exportBook,inspectBook,restoreBook
} from './library-store.js';
import {inspectPhoto,detectCorners,validCorners} from './library-photo.js';

function node(tag, text, cls) {
  const el=document.createElement(tag);
  if (text != null) el.textContent=text;
  if (cls) el.className=cls;
  return el;
}
function push(parent,...children) { parent.append(...children.filter(Boolean)); return parent; }
function block(cls) {return node('div',null,cls);}
function button(label, fn, primary=false) {
  const b=node('button',label,primary?'button primary':'button');
  b.type='button';
  b.addEventListener('click',async()=>{
    if(b.disabled)return;
    b.disabled=true;
    try {await fn();}
    catch(err){message(b,err.message||String(err));}
    finally{b.disabled=false;}
  });
  return b;
}
function message(from, text) {
  const host=from.closest('dialog,main,.book-view') || document.body;
  let box=host.querySelector('[data-library-error]');
  if(!box){box=node('p',null,'book-error');box.dataset.libraryError='';box.setAttribute('role','alert');host.prepend(box);}
  box.textContent=text;
}
function link(text, path, ctx) {
  const a=node('a',text,'button');a.href=path;
  a.onclick=e=>{if(!e.metaKey&&!e.ctrlKey&&!e.shiftKey&&!e.altKey){e.preventDefault();ctx.go(path);}};return a;
}
function field(label, input) {return push(node('label',label,'book-field'),input);}
function input(value='',multiline=false) {
  const e=node(multiline?'textarea':'input');e.value=value??''; if(multiline)e.rows=3;return e;
}
function choice(options,value) {
  const s=node('select'); for(const [val,title] of options){const o=node('option',title);o.value=val;s.append(o);}s.value=value;return s;
}
function title(root, text, desc) {push(root,node('h1',text),desc && node('p',desc,'book-muted'));}
function bookTitle(p){return p.caption.trim() || p.lesson_id;}
function date(p){return new Date(p.captured_at_ms).toLocaleDateString(undefined,{year:'numeric',month:'short',day:'numeric'});}
function pageTitle(p){return [bookTitle(p),p.paper_page && 'p. '+p.paper_page].filter(Boolean).join(' · ');}
const pathFor = id=>'/sketchbook/page/'+encodeURIComponent(id);
const sourceLabels=[['self-review','My self-check'],['reader-test','Reader test'],['geometric-check','Geometric check']];
const outcomes=[['unreviewed','Check later'],['observed','Observed'],['not-observed','Not observed'],['uncertain','Uncertain']];
function statusText(j) {return outcomes.find(([v])=>v===j.outcome)?.[1]||j.outcome;}
function judgmentFields(j,prompt,required=false){
  const out=choice(required?outcomes.slice(1):outcomes,j.outcome==='unreviewed'&&required?'uncertain':j.outcome);
  const src=choice(sourceLabels,j.source),obs=input(j.observation,true);
  return {el:push(block('book-fields'),node('p',prompt),field('Who checked?',src),field('Result',out),field('What did you notice?',obs)),
    value:()=>({source:src.value,outcome:out.value,observation:obs.value.trim()})};
}

export async function openCapture(ctx,{lesson,exercise,onSaved}) {
  if(document.querySelector('dialog.book-capture')) return;
  const key=[lesson.id,lesson.version,exercise?.id||lesson.transfer.id].join('/');
  const existing=await getDraft(key);
  const draft=existing||{page:newDrawing(lesson,exercise,await offeredPage()),photo:null};
  if(ctx.signal.aborted||document.querySelector('dialog.book-capture'))return;
  const dialog=node('dialog',null,'book-capture'),form=block('book-form');
  const previous=document.activeElement;
  const status=node('p',null,'book-muted');status.setAttribute('role','status');
  const heading=node('h2','Record your drawing');heading.id='capture-heading';dialog.setAttribute('aria-labelledby',heading.id);
  const page=input(draft.page.paper_page),loose=node('input');loose.type='checkbox';loose.checked=draft.page.paper_page==null;page.disabled=loose.checked;
  const caption=input(draft.page.caption===lesson.title?'':draft.page.caption);caption.placeholder=lesson.title;
  const file=node('input');file.type='file';file.accept='image/png,image/jpeg';
  const photoArea=block('book-photo-edit'), details=node('details');
  const check=judgmentFields(draft.page.judgment,draft.page.criterion_prompt);
  details.append(node('summary','Optional drawing check'),check.el);
  let queue=Promise.resolve(), validation=Promise.resolve(), sequence=0,saving=false,anchorURL;
  function sync(){
    draft.page.caption=caption.value.trim()||lesson.title;
    draft.page.paper_page=loose.checked?null:(page.value.trim()||null);
    draft.page.judgment=check.value();
  }
  function persist(){
    sync(); const snapshot=structuredClone(draft);
    queue=queue.catch(()=>{}).then(()=>putDraft(key,snapshot));
    queue.catch(error=>message(dialog,error.message));return queue;
  }
  function cleanup(){
    if(anchorURL)URL.revokeObjectURL(anchorURL);
    ctx.signal.removeEventListener('abort',cleanup);dialog.close();dialog.remove();if(previous?.isConnected)previous.focus();
  }
  async function cancel(){if(saving)return;saving=true;try{await validation;await persist();cleanup();}finally{saving=false;}}
  async function previewPhoto(){
    if(anchorURL){URL.revokeObjectURL(anchorURL);anchorURL=null;}
    photoArea.replaceChildren();if(!draft.photo)return;
    const inspected=await inspectPhoto(draft.photo),image=node('img');
    anchorURL=URL.createObjectURL(draft.photo);image.src=anchorURL;image.alt='Your original page photo';
    const frame=block('book-frame');frame.append(image);const markerLayer=block('book-corners');frame.append(markerLayer);
    const marks=[], names=['Top left','Top right','Bottom right','Bottom left'];
    const instructions=node('p','Keep the original framing, detect the paper, or mark its four corners.','book-muted');
    const markerFields=block('book-fields');let marking=false;
    function markers() {
      markerLayer.replaceChildren();markerFields.replaceChildren();
      const pts=marking?marks:draft.page.framing||[];
      pts.forEach(([x,y],i)=>{
        const m=node('span',String(i+1),'book-marker');m.style.left=(100*x)+'%';m.style.top=(100*y)+'%';markerLayer.append(m);
      });
      if(marking) instructions.textContent=marks.length===4?'Check the four corners, then use Apply corners.':'Mark '+names[marks.length]+' on the photo. You can also enter the corners as percentages.';
      if(marking) for(let i=0;i<4;i++){
        const row=block('book-corner-inputs');row.append(node('span',names[i]));const inputs=[];
        for(const dim of [0,1]){
          const e=input(marks[i]?Math.round(marks[i][dim]*100):'');e.type='number';e.min=0;e.max=100;e.step=.1;
          e.setAttribute('aria-label',names[i]+(dim?' Y':' X')+' percent');inputs.push(e);row.append(e);
        }
        for(const e of inputs) e.onchange=()=>{if(inputs.every(f=>f.value!==''&&f.validity.valid)){marks[i]=inputs.map(f=>Number(f.value)/100);}};
        markerFields.append(row);
      }
    }
    frame.onclick=e=>{if(!marking||marks.length>=4)return;const b=image.getBoundingClientRect();marks.push([(e.clientX-b.left)/b.width,(e.clientY-b.top)/b.height]);markers();};
    const controls=push(block('book-actions'),button('Detect page',()=>{
      const points=detectCorners(inspected.image);if(!points)throw Error('Could not distinguish all four corners. Mark the paper or keep the photo as taken.');
      draft.page.framing=points;marking=false;instructions.textContent='Detected paper corners. Check the numbered marks before saving.';markers();return persist();
    }),button('Mark four corners',()=>{marks.length=0;marking=true;markers();}),
    button('Apply corners',()=>{if(!validCorners(marks))throw Error('Enter four clockwise corners around the page, starting at top left.');draft.page.framing=structuredClone(marks);marking=false;instructions.textContent='The saved drawing will use these corners.';markers();return persist();}),
    button('Keep as taken',()=>{draft.page.framing=null;marking=false;instructions.textContent='Keeping the whole photo.';markers();return persist();}),
    button('Remove photo',async()=>{draft.photo=null;draft.page.framing=null;file.value='';await previewPhoto();await persist();}));
    photoArea.append(frame,instructions,markerFields,controls);markers();
  }
  async function selectPhoto(blob) {
    const current=++sequence;
    try{await inspectPhoto(blob);if(current!==sequence)return;draft.photo=blob;draft.page.framing=null;await previewPhoto();await persist();status.textContent='Photo attached to this page.';}
    catch(error){file.value='';message(dialog,error.message);}
  }
  file.onchange=()=>{if(file.files[0])validation=selectPhoto(file.files[0]);};
  dialog.ondragover=e=>{e.preventDefault();};
  dialog.ondrop=e=>{e.preventDefault();if(e.dataTransfer.files.length===1)validation=selectPhoto(e.dataTransfer.files[0]);};
  loose.onchange=()=>{page.disabled=loose.checked;persist();};
  form.addEventListener('input',e=>{if(e.target!==file&&e.target!==loose)persist();});
  async function save(){
    if(saving)return; saving=true;
    try {
      await validation;await persist();
      const p=await saveDrawing(key,draft.page,draft.photo);
      cleanup();if(onSaved)await onSaved(p);
      else {ctx.notify(p.paper_page?'Saved notebook page '+p.paper_page+'.':'Saved your drawing.');}
    }finally{saving=false;}
  }
  const saveButton=button('Save drawing',save,true);
  dialog.addEventListener('cancel',e=>{e.preventDefault();cancel().catch(err=>message(dialog,err.message));});
  dialog.addEventListener('keydown',e=>{
    if((e.ctrlKey||e.metaKey)&&e.key==='Enter'){e.preventDefault();saveButton.click();}
  });
  push(form,heading,node('p',lesson.title,'book-muted'),field('Notebook page',page),field('Loose sheet · no page number',loose),
    field('Caption',caption),field('Photo of your page (optional)',file),photoArea,details,status,
    push(block('book-actions'),saveButton,button('Return to drawing',cancel),button('Discard draft',async()=>{if(saving)return;saving=true;try{await validation;await queue.catch(()=>{});await deleteDraft(key);cleanup();}finally{saving=false;}})));
  dialog.append(form);document.body.append(dialog);dialog.showModal();page.focus();
  ctx.signal.addEventListener('abort',cleanup,{once:true});
  if(draft.photo) await previewPhoto();
  if(existing)status.textContent='Resumed your unfinished drawing.';
}
async function showPhoto(host,p,ctx) {
  if(!p.media){host.append(node('p',p.paper_page?'Notebook page '+p.paper_page:'Loose sheet','book-paper-label'));return;}
  try {
    const blob=await getPhoto(p);
    if(ctx.signal.aborted||!host.isConnected)return;
    const url=URL.createObjectURL(blob);
    const img=node('img');
    img.addEventListener('load',release,{once:true});img.addEventListener('error',release,{once:true});
    function release(){URL.revokeObjectURL(url);ctx.signal.removeEventListener('abort',release);}
    ctx.signal.addEventListener('abort',release,{once:true});
    img.src=url;img.alt=pageTitle(p);host.replaceChildren(img);
  }catch{host.textContent='The photo could not be displayed.';}
}
function pageList(host,rows,ctx,openPage) {
  host.replaceChildren();
  let count=0;
  function more(){
    const end=Math.min(rows.length,count+36);
    for(;count<end;count++){
      const p=rows[count],b=node('button',null,'book-card');b.type='button';
      b.onclick=()=>openPage(p);
      const img=block('book-thumbnail');
      push(b,img,push(block('book-card-words'),node('strong',bookTitle(p)),node('small',[p.paper_page?'Page '+p.paper_page:'Loose sheet',date(p)].join(' · '))));
      host.append(b);if(p.media)void showPhoto(img,p,ctx);else img.textContent=p.paper_page||'✎';
    }
    if(count<rows.length){
      const load=button('Show more drawings',()=>{load.remove();more();});host.append(load);
    }
  }
  more();
}
function matches(p, text, ctx) {
  const lesson=ctx.pack.lessons.find(l=>l.id===p.lesson_id);
  const data=[p.paper_page,p.caption,p.lesson_id,lesson?.title,p.skill_id,p.project_id,p.judgment.observation].filter(Boolean).join(' ').toLowerCase();
  return text.toLowerCase().trim().split(/\s+/).every(word=>data.includes(word));
}
async function drawers(ctx, chooser) {
  const {root}=ctx, pages=await listPages(),selected=chooser?await getPage(chooser):null;
  if(ctx.signal.aborted)return;
  title(root,chooser?'Choose a drawing to compare':'Sketchbook',selected?'First drawing · '+pageTitle(selected):null);
  const groups=choice([['','All skills'],...Array.from(new Set(pages.map(p=>p.skill_id))).sort().map(id=>[id,ctx.pack.skills.find(s=>s.id===id)?.title||id])],ctx.query.get('skill')||'');
  const find=input(ctx.query.get('q')||'');find.type='search';find.placeholder='Caption, notebook page or lesson';
  const results=block('book-grid'),status=node('p',null,'book-muted');status.setAttribute('role','status');
  const actions=block('book-actions');
  if(chooser) actions.append(button('Cancel comparison',()=>ctx.back()));
  else actions.append(link('Portfolio','/sketchbook/portfolio',ctx),link('Skill evidence','/sketchbook/evidence',ctx),link('Backup / restore','/sketchbook/backup',ctx));
  push(root,actions,push(block('book-search'),field('Find a page',find),field('Skill drawer',groups)),status,results);
  const select=p=>ctx.go(chooser?'/sketchbook/compare/'+chooser+'/'+p.id:pathFor(p.id));
  function filter(){
    const filtered=pages.filter(p=>p.id!==chooser&&(!groups.value||p.skill_id===groups.value)&&matches(p,find.value,ctx));
    status.textContent=filtered.length?filtered.length+(filtered.length===1?' drawing':' drawings'):
      (pages.length?'No drawings match.':'Draw on paper, then choose Record drawing on the Easel.');
    pageList(results,filtered,ctx,select);
    const url=new URL(location.href),q=new URLSearchParams();
    if(find.value)q.set('q',find.value);if(groups.value)q.set('skill',groups.value);
    url.search=q.toString();history.replaceState(history.state,'',url);
  }
  find.oninput=filter;groups.onchange=filter;
  find.onkeydown=e=>{if(e.key==='Enter')results.querySelector('button')?.focus();};filter();
}
async function saved(ctx,id) {
  const p=await getPage(id);if(ctx.signal.aborted)return;
  if(!p){title(ctx.root,'Drawing unavailable');ctx.root.append(link('Open sketchbook','/sketchbook',ctx));return;}
  const {root}=ctx;title(root,bookTitle(p),[p.paper_page?'Notebook page '+p.paper_page:'Loose sheet',date(p),p.mode].join(' · '));
  const frame=block('book-study-image');root.append(frame);void showPhoto(frame,p,ctx);
  const area=block('panel book-check');area.append(node('h2','Drawing check'),node('p',p.criterion_prompt),
    node('strong',statusText(p.judgment)),node('p',p.judgment.observation));
  if(isPracticeOnly(p,ctx.pack)) area.append(node('p','Practice-only drawing. You can answer this check for practice.','book-muted'));
  if(p.previous_answers?.length){
    const d=node('details');d.append(node('summary','Earlier answers'));for(const j of p.previous_answers)d.append(node('p',statusText(j)+' · '+j.observation));area.append(d);
  }
  if(['unreviewed','uncertain'].includes(p.judgment.outcome))area.append(button(p.judgment.outcome==='uncertain'?'Reassess this check':'Answer the check',()=>{
    const fields=judgmentFields(p.judgment,p.criterion_prompt,true);
    area.replaceChildren(node('h2','Answer the drawing check'),fields.el,button('Keep answer',async()=>{await answerCheck(id,p.judgment,fields.value());ctx.refresh();},true),
      button('Cancel',()=>ctx.refresh()));
  }));
  const included=(await getEdition()).includes(id);if(ctx.signal.aborted)return;
  root.append(area,push(block('book-actions'),button('Compare with another drawing',()=>ctx.go('/sketchbook/choose/'+id),true),
    button(included?'Remove from edition':'Add to edition',async()=>{await editEdition(id,included?'remove':'add');ctx.refresh();}),
    link('Measure a proportion','/bench/measure?page='+id,ctx),link('Review this drawing','/bench/review?page='+id,ctx),
    link('Portfolio','/sketchbook/portfolio',ctx),button('Return',()=>ctx.back())));
}
async function compare(ctx,ids) {
  const pages=await Promise.all(ids.map(getPage));if(ctx.signal.aborted)return;
  if(pages.some(p=>!p)||pages[0].id===pages[1].id)throw Error('Choose two different saved drawings.');
  const [early,late]=pages.sort((a,b)=>a.captured_at_ms-b.captured_at_ms||a.id.localeCompare(b.id));
  const {root}=ctx;title(root,'Light table');
  const images=block('book-pair');
  for(const p of pages){const f=node('figure'),art=block('book-study-image');push(f,art,node('figcaption',pageTitle(p)));images.append(f);}
  root.append(images);
  pages.forEach((p,i)=>void showPhoto(images.children[i].firstChild,p,ctx));
  if(pages.every(p=>p.media)){
    const opacity=input('50');opacity.type='range';opacity.min=0;opacity.max=100;
    const slider=field('Later drawing opacity',opacity);slider.hidden=true;
    opacity.oninput=()=>images.style.setProperty('--overlay-opacity',String(Number(opacity.value)/100));
    const toggle=button('Overlay drawings',()=>{const enabled=images.classList.toggle('is-overlay');slider.hidden=!enabled;toggle.textContent=enabled?'Side by side':'Overlay drawings';});
    root.append(push(block('book-actions'),toggle,slider));
  }
  const notes=(await getSetting('revisionNotes',[])).filter(n=>n.earlier===early.id&&n.later===late.id);
  if(ctx.signal.aborted)return;
  const reflection=input('',true),check=block('panel book-check');
  const observe=button('Reveal comparison',()=>{
    if(!reflection.value.trim())throw Error('Write what changed on paper before revealing the check.');
    const note=reflection.value.trim();reflection.readOnly=true;
    observe.remove();check.append(node('h3','Check the later drawing'),node('p',late.criterion_prompt));
    if(early.skill_id===late.skill_id)check.append(button('Keep this note',async()=>{
      await updateSetting('revisionNotes',[],rows=>[...rows,{id:crypto.randomUUID(),earlier:early.id,later:late.id,skill:late.skill_id,
        criterion_key:[late.lesson_id,late.version,late.criterion_id].join('/'),reflection:note,comparison:late.criterion_prompt,model:null,model_artifacts:null}]);ctx.refresh();
    },true));
    else check.append(node('p','Choose two studies of the same skill to keep a criterion-linked comparison.'));
    if(early.media&&late.media)check.append(link('Review this revision','/bench/review?page='+late.id+'&earlier='+early.id,ctx));
  },true);
  push(check,node('h2','What changed between the drawings?'),field('Your observation',reflection),observe);
  for(const n of notes)push(check,node('blockquote',n.reflection),node('p',n.comparison,'book-muted'));
  push(root,check,button('Return to first drawing',()=>ctx.go(pathFor(ids[0]),{replace:true})),button('Back to drawing selection',()=>ctx.back()));
}
async function skillEvidence(ctx){
  const pages=await listPages();if(ctx.signal.aborted)return;
  title(ctx.root,'Skill evidence','Open a drawing to see the page and the check behind it.');
  const bySkill=evidence(pages,p=>isPracticeOnly(p,ctx.pack));
  if(!bySkill.size)ctx.root.append(node('p','Record a drawing from a lesson to start a skill record.'));
  for(const [id,g] of bySkill){
    const section=block('panel book-skill');section.append(node('h2',ctx.pack.skills.find(s=>s.id===id)?.title||id));
    for(const [key,name] of Object.entries({saved:'Saved studies',practiced:'Practiced',independent:'Used independently',across:'Used across projects',pending:'Open checks'})){
      const d=node('details');d.append(node('summary',name+' · '+g[key].length));
      d.ontoggle=()=>{if(!d.open||d.children.length>1)return;for(const p of g[key]) d.append(link(pageTitle(p),pathFor(p.id),ctx));};section.append(d);
    }ctx.root.append(section);
  }
}
async function portfolio(ctx){
  const [pages,edition]=await Promise.all([listPages(),getEdition()]);if(ctx.signal.aborted)return;
  const byId=new Map(pages.map(p=>[p.id,p]));title(ctx.root,'Your portfolio');
  push(ctx.root,push(block('book-actions'),link('Print edition','/bench/print/edition',ctx),link('Foldable field guide','/bench/print/guide',ctx),
    link('Paper screen prototype','/bench/paper',ctx)),node('h2','Edition order'));
  if(!edition.length)ctx.root.append(node('p','Choose drawings below. The first three can become a paper prototype.'));
  const change=async (id,c)=>{await editEdition(id,c);ctx.refresh();};
  for(const [i,id] of edition.entries()){
    const p=byId.get(id);if(!p)continue;
    const earlier=button('Earlier',()=>change(id,-1)),later=button('Later',()=>change(id,1));earlier.disabled=i===0;later.disabled=i===edition.length-1;
    ctx.root.append(push(block('book-edition-row'),link((i+1)+'. '+pageTitle(p),pathFor(id),ctx),earlier,later,button('Remove',()=>change(id,'remove'))));
  }
  ctx.root.append(node('h2','Choose drawings'));
  const skills=choice([['','All skills'],...Array.from(new Set(pages.map(p=>p.skill_id))).map(s=>[s,s])],'');
  const projects=choice([['','All projects'],...Array.from(new Set(pages.map(p=>p.project_id).filter(Boolean))).map(s=>[s,s])],'');
  const available=block('book-grid');
  const render=()=>pageList(available,pages.filter(p=>!edition.includes(p.id)&&(!skills.value||p.skill_id===skills.value)&&(!projects.value||p.project_id===projects.value)),
    ctx,p=>change(p.id,'add').catch(e=>message(available,e.message)));
  push(ctx.root,push(block('book-search'),field('Skill',skills),field('Project',projects)),available,button('Return',()=>ctx.back()));
  skills.onchange=render;projects.onchange=render;render();
}
async function backup(ctx){
  title(ctx.root,'Backup / restore','Keep a portable copy of your drawings, original photos, checks and ordered edition. Linux and macOS can open the same .studio.json file.');
  ctx.root.append(button('Export sketchbook',async()=>{
    const book=await exportBook(),blob=new Blob([JSON.stringify(book)],{type:'application/json'});
    const a=node('a');a.href=URL.createObjectURL(blob);a.download='Drawing Studio.studio.json';document.body.append(a);a.click();a.remove();
    setTimeout(()=>URL.revokeObjectURL(a.href),60000);
  },true));
  const file=node('input');file.type='file';file.accept='.json,application/json';
  const preview=block('book-actions');
  file.onchange=async()=>{
    preview.replaceChildren();if(!file.files.length)return;
    try{
      const inspected=await inspectBook(file.files[0]),count=inspected.book.pages.length;
      if(ctx.signal.aborted)return;
      push(preview,node('p',count+' drawings and '+inspected.originals.size+' original photos verified. Restoring replaces the current browser sketchbook.'),
        button('Replace this sketchbook',async()=>{await restoreBook(inspected);ctx.notify('Sketchbook restored.');ctx.go('/sketchbook');}));
    }catch(e){message(file,e.message);}
  };
  const drafts=await transactionDrafts();
  push(ctx.root,field('Open a .studio.json backup',file),preview,
    node('p','For a desktop ZIP, restore it in the desktop studio and export again with a .studio.json filename.','book-muted'));
  if(drafts.length){
    const sect=node('section');sect.append(node('h2','Unfinished drawings'));
    for(const [key,draft] of drafts)sect.append(push(block('book-edition-row'),node('span',draft.page.caption||draft.page.lesson_id),
      button('Resume draft',()=>{const l=ctx.pack.lessons.find(l=>l.id===draft.page.lesson_id);
        if(!l)throw Error('This lesson is unavailable.');return openCapture(ctx,{lesson:l,exercise:l.steps.find(s=>s.id===draft.page.exercise_id) || l.transfer,onSaved:()=>ctx.refresh()});}),
      button('Discard draft',async()=>{await deleteDraft(key);ctx.refresh();})));
    ctx.root.append(sect);
  }
}
import {listDrafts as transactionDrafts} from './library-store.js';

export async function renderLibrary(ctx){
  const content=block('book-view');
  ctx.root.replaceChildren(content);
  ctx={...ctx,root:content};
  const [,view,...args]=ctx.route;
  if(view==='page')return saved(ctx,args[0]);
  if(view==='choose')return drawers(ctx,args[0]);
  if(view==='compare')return compare(ctx,args.slice(0,2));
  if(view==='evidence')return skillEvidence(ctx);
  if(view==='portfolio')return portfolio(ctx);
  if(view==='backup')return backup(ctx);
  return drawers(ctx,null);
}
