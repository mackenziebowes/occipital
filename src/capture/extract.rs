pub const EXTRACT_JS: &str = r#"(async()=>{
const st=document.createElement('style');
st.textContent='*{animation:none!important;transition:none!important;}';
(document.head||document.documentElement).appendChild(st);
if(document.fonts&&document.fonts.ready)await document.fonts.ready;
await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));
const cv=document.createElement('canvas');
cv.width=cv.height=1;
const cx=cv.getContext('2d',{willReadFrequently:true});
const painted=(s)=>{
cx.clearRect(0,0,1,1);cx.fillStyle='rgba(0,0,0,0)';cx.fillStyle=s;cx.fillRect(0,0,1,1);
const d=cx.getImageData(0,0,1,1).data;
return{r:d[0],g:d[1],b:d[2],a:d[3]/255};
};
const rgba=(s)=>{
if(!s||s==='transparent')return{r:0,g:0,b:0,a:0};
const m=s.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)/);
return m?{r:Number(m[1]),g:Number(m[2]),b:Number(m[3]),a:m[4]!==undefined?Number(m[4]):1}:painted(s);
};
const roles=new Set(['button','link','menuitem','tab','checkbox','radio','switch','textbox','combobox','listbox','option','slider']);
const visTags=new Set(['svg','canvas','img','meter','progress','table']);
const isVis=(el)=>{
const cs=getComputedStyle(el);
if(cs.display==='none'||cs.visibility==='hidden'||parseFloat(cs.opacity)<=0.02||el.getAttribute('aria-hidden')==='true')return false;
const r=el.getBoundingClientRect();
return r.width>=1&&r.height>=1;
};
const nodes=[];
const walk=(el,pid)=>{
if(!(el instanceof Element)||!isVis(el))return;
const id=nodes.length,cs=getComputedStyle(el),r=el.getBoundingClientRect(),tag=el.tagName.toLowerCase(),role=el.getAttribute('role');
const interactive=tag==='button'||(tag==='a'&&el.hasAttribute('href'))||tag==='input'||tag==='select'||tag==='textarea'||(role!==null&&roles.has(role));
const fs=parseFloat(cs.fontSize)||16,lhR=parseFloat(cs.lineHeight),lh=Number.isFinite(lhR)?lhR:fs*1.2,fw=parseInt(cs.fontWeight,10)||400,color=rgba(cs.color);
const tab=cs.fontVariantNumeric.includes('tabular-nums')||cs.fontFamily.toLowerCase().includes('mono');
const frags=[];
for(const ch of el.childNodes){
if(ch.nodeType!==Node.TEXT_NODE)continue;
const raw=ch.textContent||'';
if(!raw.trim())continue;
const rg=document.createRange();
rg.selectNodeContents(ch);
const rects=Array.from(rg.getClientRects()).filter(c=>c.width>=0.5&&c.height>=0.5);
if(!rects.length)continue;
if(rects.length===1){
const c=rects[0];
frags.push({text:raw.trim(),rect:{x:c.left,y:c.top,w:c.width,h:c.height},font_size_px:fs,line_height_px:lh,font_weight:fw,color,tabular_nums:tab});
}else{
const lines=rects.map(c=>({c,ch:[]}));
for(let i=0;i<raw.length;i++){
const cr=document.createRange();
cr.setStart(ch,i);cr.setEnd(ch,i+1);
const b=cr.getBoundingClientRect();
if(b.width===0&&b.height===0)continue;
let best=0,bd=Infinity;
for(let j=0;j<lines.length;j++){const d=Math.abs(b.top-lines[j].c.top);if(d<bd){bd=d;best=j;}}
lines[best].ch.push(raw[i]);
}
for(const ln of lines){
const t=ln.ch.join('').trim();
if(t)frags.push({text:t,rect:{x:ln.c.left,y:ln.c.top,w:ln.c.width,h:ln.c.height},font_size_px:fs,line_height_px:lh,font_weight:fw,color,tabular_nums:tab});
}
}
}
const ta=el.getAttribute('data-occipital-target');
nodes.push({
id,parent_id:pid,tag,role,interactive,primary_target:ta==='primary',cue_target:ta==='cue',
visual_primitive:visTags.has(tag)||el.hasAttribute('data-occipital-primitive'),
rect:{x:r.left,y:r.top,w:r.width,h:r.height},bg_color:rgba(cs.backgroundColor),
border_widths:[parseFloat(cs.borderTopWidth)||0,parseFloat(cs.borderRightWidth)||0,parseFloat(cs.borderBottomWidth)||0,parseFloat(cs.borderLeftWidth)||0],
border_color:rgba(cs.borderTopColor),border_radius_px:parseFloat(cs.borderTopLeftRadius)||0,
has_box_shadow:cs.boxShadow!=='none'&&cs.boxShadow!=='',text_align:cs.textAlign||'start',text_fragments:frags
});
for(const c of el.children)walk(c,id);
};
if(document.body)walk(document.body,null);
if(!nodes.some(n=>n.primary_target)){
let bi=-1,ba=0;
for(let i=0;i<nodes.length;i++){const n=nodes[i];if(n.interactive&&(n.tag==='button'||n.role==='button')){const a=n.rect.w*n.rect.h;if(a>ba){ba=a;bi=i;}}}
if(bi>=0)nodes[bi].primary_target=true;
}
return JSON.stringify({viewport_width:window.innerWidth,viewport_height:window.innerHeight,nodes});
})()"#;
