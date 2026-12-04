"use strict";
const el = id => document.getElementById(id);
const bridge = window.__TAURI__;
const preview = !bridge;
const categoryOrder = ["Mouse", "Teclado", "Controle", "Mesa", "Áudio", "Entrada", "Outros"];
const shapes = {
  Mouse: '<rect x="6" y="2" width="12" height="20" rx="6"/><path d="M12 5v5"/>',
  Teclado: '<rect x="2" y="5" width="20" height="14" rx="2"/><path d="M5 9h2m2 0h2m2 0h2m2 0h2M5 12h2m2 0h2m2 0h2m2 0h2M8 15h8"/>',
  Controle: '<path d="M7 7h10c3 0 5 7 5 10 0 3-4 2-7-2H9c-3 4-7 5-7 2 0-3 2-10 5-10Z"/><path d="M5 10h5m-2.5-2.5v5M15 11h1m2-2h1"/>',
  Mesa:'<rect x="2" y="5" width="20" height="14" rx="2"/><path d="m8 15 7-7 2 2-7 7-3 1z"/>',
  Áudio:'<path d="M3 14v-3a9 9 0 0 1 18 0v3"/><rect x="3" y="12" width="4" height="8" rx="2"/><rect x="17" y="12" width="4" height="8" rx="2"/>',
  Outros: '<rect x="5" y="5" width="14" height="14" rx="3"/><circle cx="12" cy="12" r="3"/>'
};
const demo = [
  {name:"Mouse sem fio",category:"Mouse",transport:"2.4GHz",online:true,level:18,charge:"Discharging",modes:["ONBOARD"],detail:"Perfil de exemplo",dpi:[400,800,1600]},
  {name:"Mouse USB",category:"Mouse",transport:"USB",online:true,mouse:true,generic:true,detail:"VID de exemplo"},
  {name:"Wacom CTL-472",category:"Mesa",tablet:true,transport:"USB",online:true},
  {name:"Teclado compacto",category:"Teclado",transport:"USB",online:true,modes:["READ_ONLY"],detail:"Interface genérica"},
  {name:"Controle sem fio",padPath:"demo",category:"Controle",transport:"USB",online:true,level:65,charge:"Charging",modes:["READ_ONLY"],detail:"Controle conectado por cabo"},
  {name:"Mouse portátil",category:"Mouse",transport:"BT",online:false,modes:["READ_ONLY"],detail:"Visto anteriormente"}
];
let devices = preview ? demo.map((d,i)=>({...d,id:"example-"+i})) : [];
let mini = false;
let activation = -1;
let editorBusy = false;
function pref(key, fallback) {try{return localStorage.getItem("oc."+key) ?? fallback;}catch{return fallback;}}
function store(key,value){try{localStorage.setItem("oc."+key,value);}catch{/* Preferências continuam nesta janela. */}}
const saved = Number(pref("threshold","20"));
el("threshold").value = Number.isFinite(saved) ? Math.min(50, Math.max(1, saved)) : 20;
el("offline").checked = pref("offline","false")==="true";
el("source").textContent = preview ? "Prévia simulada" : "";
function node(tag,cls,text) {const n=document.createElement(tag);if(cls)n.className=cls;if(text!==undefined)n.textContent=text;return n;}
let batteriesOnly=pref("batteriesOnly","false")==="true";
let xbox={path:null,message:""};
function action(body,label,fn){const b=node("button","adjust",label);b.onclick=fn;body.append(b);}
function card(device) {
  const row=node("article","card"), glyph=node("div","glyph");
  glyph.setAttribute("aria-hidden","true");
  glyph.innerHTML='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">'+(shapes[device.category] || shapes.Outros)+'</svg>';
  const body=node("div");
  body.append(node("h3","",device.name),node("p","state",device.transport+" · "+(device.online ? "Conectado" : "Offline")));
  if(device.online && (device.editor || (preview && device.dpi))) {
    const edit=node("button","adjust","Configurar mouse");edit.onclick=()=>openEditor(device);body.append(edit);
  }
  if(device.online && (device.mouse || device.category==="Mouse"))action(body,"Ponteiro e botões",()=>openPointer(device));
  if(device.online && device.deluxHub)action(body,"Delux Hub no Edge",()=>bridge.core.invoke("open_delux_hub").catch(e=>status(String(e))));
  if(device.online && device.padPath)action(body,"Modo Xbox 360",()=>openXbox(device));
  if(device.online && device.tablet)action(body,"Área da mesa",openTablet);
  if(device.detail && (device.generic || device.deluxHub))body.append(node("p","detail",device.detail+(device.generic && device.mouse && !device.battery?" · bateria não informada":"")));
  const flags=node("div","flags");
  if(device.online) {
    if(Number.isInteger(device.level)) flags.append(node("span","battery",device.level+"%"));
    if(device.battery && !Number.isInteger(device.level))flags.append(node("span","state","Aguardando leitura"));
    if(device.charge==="Charging") flags.append(node("span","state","Carregando"));
    if(device.charge==="Full") flags.append(node("span","state","Carga completa"));
    if(Number.isInteger(device.level) && device.level<=Number(el("threshold").value) && !["Charging","Full"].includes(device.charge)) flags.append(node("span","low","Bateria baixa"));
  }
  row.append(glyph,body,flags);return row;
}
function render() {
  const groups=el("groups");groups.replaceChildren();
  const physical=physicalRows(devices);
  const powered=physical.filter(d=>d.battery || Number.isInteger(d.level));
  const source=(mini||batteriesOnly)?powered:physical;
  el("all").setAttribute("aria-pressed",String(!batteriesOnly));
  el("power").setAttribute("aria-pressed",String(batteriesOnly));
  document.querySelector("h1").textContent=mini?"Baterias":"Periféricos";
  const visible=source.filter(d=>d.online || el("offline").checked);
  const count=source.filter(d=>d.online).length;
  el("total").textContent=(preview && mini ? "Prévia simulada · " : "")+count+(count===1?" dispositivo conectado":" dispositivos conectados");
  el("percent").textContent=el("threshold").value+"%";
  for(const category of categoryOrder) {
    const rows=visible.filter(d=>d.category===category);
    if(!rows.length)continue;
    const section=node("section","group"), title=node("h2","",category);
    title.append(node("span","",String(rows.length)));
    section.append(title,...rows.map(card));groups.append(section);
  }
  if(!visible.length)groups.append(node("p","empty",mini||batteriesOnly?"Nenhuma bateria identificada.":"Nenhum periférico de entrada encontrado."));
}
async function setView(compact) {
  mini=compact;document.body.classList.toggle("mini",mini);
  el("switch").textContent=mini?"Abrir painel":"Mini-painel";
  render();if(bridge)await bridge.core.invoke("panel_size",{mini});
}
function status(message) {el("message").textContent=message || "";el("message").hidden=!message;}
el("switch").onclick=()=>setView(!mini).catch(e=>status(String(e)));
el("threshold").oninput=()=>{store("threshold",el("threshold").value);render();};
el("offline").onchange=()=>{store("offline",el("offline").checked);render();};
el("close-edit").onclick=()=>el("edit").close();
el("edit").addEventListener("cancel",e=>{if(editorBusy)e.preventDefault();});
function busy(value){editorBusy=value;el("close-edit").disabled=value;el("controls").inert=value;}
async function openEditor(device){
  el("edit-name").textContent=device.name;el("controls").replaceChildren();el("edit").showModal();
  el("profile-note").textContent="Lendo o perfil ativo…";busy(true);
  const call=async(extra={})=>bridge.core.invoke("mouse_profile",{request:{...device.editor,...extra}});
  try {
    let profile=preview?{sector:1,dpi:device.dpi,allowed:[400,800,1600,3200],period:device.period||1,rates:[1,2,4,8],buttons:device.buttons||[1,2,4,8,16]}:await call();
    function draw(){
      const controls=el("controls");controls.replaceChildren();
      const section=title=>{const box=node("section","setting-section");box.append(node("h3","",title));controls.append(box);return box;};
      function field(box,label,kind,index,current,values,display){
        const line=node("div","field"),wrap=node("label","",label),select=node("select");
        if(!values.includes(current)){const opt=new Option(current===0?"Atribuição atual":display(current),String(current));opt.disabled=true;select.add(opt);}
        for(const v of values)select.add(new Option(display(v),String(v)));
        select.value=String(current);wrap.append(select);
        const apply=node("button","","Salvar");apply.disabled=true;select.onchange=()=>apply.disabled=Number(select.value)===current;
        apply.onclick=async()=>{
          busy(true);const value=Number(select.value);el("profile-note").textContent="Aplicando alteração…";
          try{
            if(preview){if(kind==="dpi")device.dpi[index]=value;if(kind==="rate")device.period=profile.period=value;if(kind==="button"){profile.buttons[index]=value;device.buttons=profile.buttons;}}
            else{await call({token:profile.token,change:{kind,index,value}});profile=await call();}
            draw();el("profile-note").textContent=preview?"Prévia atualizada.":"Gravação confirmada no mouse.";
          }catch(e){el("profile-note").textContent=String(e)+" Feche e reabra o perfil para atualizar.";controls.replaceChildren();}
          finally{busy(false);}
        };
        line.append(wrap,apply);box.append(line);
      }
      if(profile.allowed.length){const box=section("Sensibilidade");profile.dpi.forEach((v,i)=>{if(v)field(box,profile.axes?["Eixo X","Eixo Y"][i]:"Estágio "+(i+1),"dpi",i,v,profile.allowed,v=>v+" DPI");});}
      if(profile.rates.length)field(section("Taxa de transmissão"),"Frequência","rate",0,profile.period,profile.rates,v=>Math.round(1000/v)+" Hz");
      if(profile.buttons.length>2){const box=section("Atribuições");const names={1:"Clique esquerdo",2:"Clique direito",4:"Clique do meio",8:"Voltar",16:"Avançar"};
        profile.buttons.forEach((v,i)=>{if(i>=2)field(box,"Botão "+(i+1),"button",i,v,[1,2,4,8,16],v=>names[v]||"Outra atribuição");});}
    }
    draw();el("profile-note").textContent=profile.axes?"DPI atual do sensor · X e Y independentes":(preview?"Prévia simulada":"Memória integrada")+" · Perfil ativo "+profile.sector;
  }catch(e){el("profile-note").textContent=String(e);}finally{busy(false);}
}
async function start() {
  if(preview){await setView(false);return;}
  // Serializa as leituras. O evento apenas invalida o cache, inclusive durante a abertura.
  let pending=Promise.resolve();
  async function refresh() {
    const frame=await bridge.core.invoke("snapshot");
    devices=frame.devices;status(frame.error);
    if(frame.activation!==activation){activation=frame.activation;await setView(frame.mini);}else render();
  }
  function schedule(){pending=pending.then(refresh).catch(e=>status(String(e)));return pending;}
  await bridge.event.listen("inventory-changed",schedule);await schedule();
}
start().catch(e=>status(String(e)));

async function openTablet(){
  const panel=el("controls"),note=el("profile-note"),dialog=el("edit");
  const heading=dialog.querySelector("h2"),previousHeading=heading.textContent;
  heading.textContent="Área da mesa";el("edit-name").textContent="Wacom CTL-472 · OpenTabletDriver";
  dialog.addEventListener("close",()=>heading.textContent=previousHeading,{once:true});
  panel.replaceChildren();dialog.showModal();busy(true);note.textContent="Lendo a área do perfil…";
  try{
    const call=request=>bridge.core.invoke("tablet_area",{request});
    let prev=preview?{Width:152,Height:95,X:76,Y:47.5,Rotation:0}:await call({});
    const form=node("form"),grid=node("div","area-fields"),inputs={};
    for(const [key,label] of Object.entries({Width:"Largura (mm)",Height:"Altura (mm)",X:"Centro X (mm)",Y:"Centro Y (mm)",Rotation:"Rotação (°)"})){
      const wrap=node("label","",label),input=node("input");input.type="number";input.step="any";input.required=true;input.value=prev[key];inputs[key]=input;wrap.append(input);grid.append(wrap);
    }
    form.append(grid,node("button","","Aplicar área"));panel.append(form);note.textContent=preview?"Área simulada.":"A área vale enquanto o driver estiver rodando. Mantenha o painel aberto durante o jogo.";
    form.onsubmit=async event=>{
      event.preventDefault();busy(true);
      try{const area=Object.fromEntries(Object.entries(inputs).map(([k,v])=>[k,v.valueAsNumber]));
        prev=preview?area:await call({previous:prev,area});note.textContent=preview?"Área simulada atualizada.":"Área confirmada pelo OTD. Mantenha o painel aberto durante o jogo.";
      }catch(e){note.textContent=String(e);}finally{busy(false);}
    };
  }catch(e){note.textContent=String(e);}finally{busy(false);}
};


for(const [id,on] of [["all",false],["power",true]])el(id).onclick=()=>{batteriesOnly=on;store("batteriesOnly",on);render();};
function dialogFor(name,title){
  const dialog=el("edit"),heading=dialog.querySelector("h2"),old=heading.textContent;
  heading.textContent=title;el("edit-name").textContent=name;el("controls").replaceChildren();
  dialog.addEventListener("close",()=>heading.textContent=old,{once:true});dialog.showModal();
}
let simulatedSpeed=10,simulatedButtons=0;
async function openPointer(device){
  dialogFor(device.name,"Ponteiro e botões");
  const note=el("profile-note"),panel=el("controls");
  note.textContent="Estes ajustes afetam todos os mouses que enviam os botões padrão ao Windows.";
  busy(true);
  try{
    const read=async(cmd,arg)=>bridge.core.invoke(cmd,arg);
    const speed=preview?simulatedSpeed:await read("pointer_speed",{speed:null});
    const mapping=preview?simulatedButtons:await read("side_buttons",{mapping:null});
    const f=node("form"),slider=node("input"),speedLabel=node("label");
    slider.type="range";slider.min=1;slider.max=20;slider.value=speed;
    const val=node("span","","Velocidade do ponteiro · "+speed+"/20");speedLabel.append(val,slider);f.append(speedLabel);
    slider.oninput=()=>val.textContent="Velocidade do ponteiro · "+slider.value+"/20";
    f.append(node("p","state","A velocidade fica salva no Windows. O DPI do sensor é independente."));
    const options=["Original","Clique do meio","Voltar","Avançar"],selects=[];
    ["Lateral 1","Lateral 2"].forEach((text,i)=>{
      const label=node("label","field",text),select=node("select");
      options.forEach((o,j)=>select.add(new Option(o,j)));select.value=(mapping>>(2*i))&3;label.append(select);selects.push(select);f.append(label);
    });
    f.append(node("p","state","As atribuições geram um clique ao soltar o botão enquanto o daemon estiver rodando. Jogos com Raw Input podem ler o botão original."));
    const save=node("button","","Aplicar ajustes");f.append(save);panel.append(f);
    f.onsubmit=async e=>{
      e.preventDefault();busy(true);const next=Number(selects[0].value)|(Number(selects[1].value)<<2);
      try{
        if(preview){simulatedSpeed=Number(slider.value);simulatedButtons=next;}
        else{await read("pointer_speed",{speed:Number(slider.value)});await read("side_buttons",{mapping:next});}
        note.textContent=preview?"Prévia atualizada.":"Velocidade e atribuições aplicadas.";
      }catch(e){note.textContent=String(e)+" Reabra para conferir os valores atuais.";}finally{busy(false);}
    };
  }catch(e){note.textContent=String(e);}finally{busy(false);}
}
async function openXbox(d){
  dialogFor(d.name,"Controle Xbox 360");
  const note=el("profile-note"),panel=el("controls"),button=node("button","","Ativar modo Xbox");
  panel.append(node("p","state","Use este modo para jogos com XInput. Mantenha o painel aberto. Jogos que leem os dois controles podem receber comandos duplicados."),button);
  async function refresh(){
    if(!preview)xbox=await bridge.core.invoke("pad_status");
    const active=xbox.path===d.padPath;
    button.textContent=active?"Desativar modo Xbox":"Ativar modo Xbox";
    button.disabled=Boolean(xbox.path&&!active);note.textContent=xbox.message||"O Windows cria um controle virtual para receber os comandos do DualShock 4.";
  }
  button.onclick=async()=>{
    button.disabled=true;
    try{const start=xbox.path!==d.padPath;
      if(preview)xbox={path:start?d.padPath:null,message:start?"Prévia do modo Xbox ativa.":"Prévia encerrada."};
      else await bridge.core.invoke("pad_toggle",{path:d.padPath,start});
      await refresh();
    }catch(e){note.textContent=String(e);button.disabled=false;}
  };
  try{await refresh();}catch(e){note.textContent=String(e);button.disabled=true;}
  const timer=setInterval(()=>refresh().catch(e=>note.textContent=String(e)),800);
  el("edit").addEventListener("close",()=>clearInterval(timer),{once:true});
}

el("sound").onclick=async()=>{
  dialogFor("Windows","Saídas de áudio");
  const note=el("profile-note"),panel=el("controls");
  note.textContent="Escolha o headset ou alto-falante que deseja ajustar.";busy(true);
  const query=(id=null,level=null,mute=null)=>bridge.core.invoke("audio_outputs",{id,level,mute});
  try{
    let rows=preview?[{id:"sample",name:"Headset de exemplo",level:50,mute:false}]:await query();
    if(!rows.length){note.textContent="O Windows não informou nenhuma saída de áudio ativa.";return;}
    const select=node("select"),output=node("label","","Saída"),vol=node("input"),volLabel=node("label"),amount=node("span"),muted=node("input"),check=node("label","check"),form=node("form");
    for(const row of rows)select.add(new Option(row.name,row.id));output.append(select);vol.type="range";vol.min=0;vol.max=100;
    muted.type="checkbox";check.append(muted,document.createTextNode("Silenciar saída"));volLabel.append(amount,vol);
    const update=()=>amount.textContent="Volume · "+vol.value+"%";
    function draw(){const r=rows.find(v=>v.id===select.value);if(!r){note.textContent="Saída desconectada. Reabra para atualizar.";form.inert=true;return;}vol.value=r.level;muted.checked=r.mute;update();}
    select.onchange=draw;vol.oninput=update;form.append(output,volLabel,check,node("button","","Aplicar áudio"));panel.append(form);draw();
    form.onsubmit=async e=>{e.preventDefault();busy(true);try{
      if(preview)Object.assign(rows[0],{level:Number(vol.value),mute:muted.checked});
      else rows=await query(select.value,Number(vol.value),muted.checked);
      draw();if(!form.inert)note.textContent=preview?"Prévia atualizada.":"Áudio confirmado pelo Windows.";
    }catch(e){note.textContent=String(e);}finally{busy(false);}};
  }catch(e){note.textContent=String(e);}finally{busy(false);}
};

function associations(){
  try{const value=JSON.parse(pref("links","[]"));
    return Array.isArray(value)?value.filter(group=>Array.isArray(group)&&group.length>1&&group.every(id=>typeof id==="string")):[];
  }catch{return [];}
}
function physicalRows(rows){
  const result=[],groups=associations(),buckets=new Map();
  for(const row of rows){
    const group=groups.find(ids=>ids.includes(row.id));
    if(!group){result.push(row);continue;}
    if(!buckets.has(group))buckets.set(group,[]);buckets.get(group).push(row);
  }
  for(const parts of buckets.values()){
    const rank=d=>(d.online?8:0)+(d.transport==="USB"?4:0)+(Number.isInteger(d.level)?2:0);
    const best=parts.reduce((a,b)=>rank(a)>=rank(b)?a:b);
    const battery=parts.some(x=>x.battery||Number.isInteger(x.level));
    result.push({...best,battery});
  }
  return result;
}
el("pair").onclick=()=>{
  dialogFor("Identidade do periférico","Vincular conexões");
  const panel=el("controls"),note=el("profile-note");
  note.textContent="Selecione duas entradas do mesmo periférico, como o cabo e o receptor. Entradas vistas nesta sessão também aparecem offline.";
  function draw(){
    panel.replaceChildren();const links=associations();
    for(const group of links){
      const line=node("div","field"),names=group.map(id=>devices.find(d=>d.id===id)?.name||"Conexão ausente");
      line.append(node("span","",names.join(" + ")));action(line,"Desvincular",()=>{store("links",JSON.stringify(links.filter(g=>g!==group)));render();draw();});panel.append(line);
    }
    if(devices.length<2)return;
    const form=node("form"),inputs=[];
    for(const name of ["Primeira conexão","Outra conexão"]){
      const label=node("label","",name),s=node("select");s.add(new Option("Selecione…",""));
      for(const [i,d] of devices.entries())if(d.id)s.add(new Option((i+1)+". "+d.name+" · "+d.transport+(d.online?"":" · offline"),d.id));
      label.append(s);inputs.push(s);form.append(label);
    }
    form.append(node("button","","Vincular ao mesmo periférico"));panel.append(form);
    form.onsubmit=e=>{e.preventDefault();const [a,b]=inputs.map(s=>s.value);
      if(!a||!b||a===b){note.textContent="Escolha duas conexões diferentes.";return;}
      const related=links.filter(g=>g.includes(a)||g.includes(b));
      const group=Array.from(new Set([a,b,...related.flat()]));
      store("links",JSON.stringify([...links.filter(g=>!related.includes(g)),group]));render();draw();note.textContent="Conexões vinculadas neste computador.";
    };
  }
  draw();
};
