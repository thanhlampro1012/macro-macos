"use strict";
const $ = selector => document.querySelector(selector);
const esc = value => String(value).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const paths = {
  settings:'<path d="M4 5h6m4 0h6M4 12h1m4 0h11M4 19h10m4 0h2"/><circle cx="12" cy="5" r="2"/><circle cx="7" cy="12" r="2"/><circle cx="16" cy="19" r="2"/>',
  clock:'<path d="M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v5l3 2"/>',
  undo:'<path d="m9 5-6 6 6 6M3 11h10q8 0 8 8"/>',
  redo:'<path d="m15 5 6 6-6 6m6-6H11q-8 0-8 8"/>',
  command:'<path d="M9 9H6a3 3 0 1 1 3-3v12a3 3 0 1 1-3-3h12a3 3 0 1 1-3 3V6a3 3 0 1 1 3 3Z"/>',
  all:'<rect x="3" y="3" width="7" height="7" rx="2"/><rect x="14" y="3" width="7" height="7" rx="2"/><rect x="3" y="14" width="7" height="7" rx="2"/><rect x="14" y="14" width="7" height="7" rx="2"/>',
  open:'<path d="m14 2-11 12h8l-1 8 11-13h-8z"/>',
  map:'<path d="M3 7h17l-4-4m5 14H4l4 4M20 7l-4 4M4 17l4-4"/>',
  flow:'<path d="m12 2 10 5-10 5L2 7zM2 12l10 5 10-5M2 17l10 5 10-5"/>',
  app:'<rect x="3" y="4" width="18" height="16" rx="4"/><path d="M3 9h18M7 6.5h.1"/>',
  url:'<circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/>',
  file:'<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8L14 2v6h6M8 13h8M8 17h6"/>',
  folder:'<path d="M2 6a2 2 0 0 1 2-2h6l3 3h7a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2zM2 10h20"/>',
  shortcut:'<path d="M8 2 2 8l6 6 6-6zM16 10l6 6-6 6-6-6z"/>',
  compass:'<circle cx="12" cy="12" r="9"/><path d="m16.5 7.5-3 6-6 3 3-6z" fill="currentColor"/>',
  calculator:'<rect x="5" y="2" width="14" height="20" rx="3"/><path d="M9 6h6M9 11h.2M12 11h.2M15 11h.2M9 14.5h.2M12 14.5h.2M15 14.5h.2M9 18h3M15 18h.2"/>',
  plus:'<path d="M12 5v14M5 12h14"/>', close:'<path d="m6 6 12 12M18 6 6 18"/>',
  search:'<circle cx="10" cy="10" r="7"/><path d="m15 15 6 6"/>',
  filter:'<path d="M3 7h8m4 0h6M3 17h2m4 0h12"/><circle cx="13" cy="7" r="2"/><circle cx="7" cy="17" r="2"/>',
  down:'<path d="m6 9 6 6 6-6"/>',up:'<path d="m6 15 6-6 6 6"/>',
  play:'<path d="m7 4 13 8-13 8z"/>',pause:'<path d="M8 5v14M16 5v14" stroke-width="3"/>',
  help:'<circle cx="12" cy="12" r="9"/><path d="M9.5 9a2.5 2.5 0 1 1 4 2l-1.5 1.5v1M12 17v.1"/>',
  bulb:'<path d="M9 16a7 7 0 1 1 6 0v1H9zM9 20h6m-4 2h2"/>',
  trash:'<path d="M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7M14 10v7"/>',
  pen:'<path d="M4 16 16 4l4 4L8 20l-5 1zM14 6l4 4"/>'
};

const icon = name => '<svg aria-hidden="true" viewBox="0 0 24 24">'+paths[name]+'</svg>';
document.querySelectorAll("[data-icon]").forEach(el=>el.innerHTML=icon(el.dataset.icon));
const kinds = {all:"Tất cả phím tắt",open:"Mở nhanh",map:"Đổi phím",flow:"Tự động hóa"};
const types = {app:"Ứng dụng",file:"Tệp",folder:"Thư mục",url:"Website",shortcut:"Apple Shortcuts",wait:"Chờ (giây)"};
const bridge = window.webkit?.messageHandlers?.phim;
const channels = Object.keys(kinds);
let state, category="all", failed=[], mapError="", pending, editing, picker, recording=false, running=false;
let timer, previewBackup="", recovery="", loadWarning="", candidate, currentRun;
const past=[], future=[], runs=[];
function message(text) {
  if ($("#prefs").open) $("#prefsMessage").textContent=text;
  else notice(text);
}
function openPrefs() {
  if (document.querySelector("dialog[open]")) return;
  $("#prefsMessage").textContent="";
  $("#prefs").showModal();
  post("login");
}
function review(text) {
  if (!text) return message("Chưa có bản sao nào.");
  try {
    const parsed=Engine.recover(text,true);
    candidate={...parsed.state,paused:state.paused};
    const items=Engine.profiles(candidate).flatMap(group=>group.rules.map(r=>{
      const li=document.createElement("li"); li.textContent=group.name+" · "+r.name+" · "+Engine.combination(r).join(" "); return li;
    }));
    $("#reviewCount").textContent=items.length+" quy tắc hợp lệ. Bỏ qua "+parsed.skipped+" quy tắc lỗi.";
    $("#reviewNames").replaceChildren(...items);
    $("#review").showModal();
  } catch { message("File không hợp lệ. Danh sách hiện tại được giữ nguyên."); }
}
function renderLog() {
  $("#logItems").innerHTML=runs.map(run=>'<div><strong>'+esc(run.name)+'</strong><p>'+esc(run.time)+" · "+esc(run.result)+'</p></div>').join("")||"<p>Chưa chạy phím tắt nào.</p>";
}
function notice(message,error=false) {
  const toast=$("#toast");
  clearTimeout(timer);
  toast.hidden=false;
  toast.classList.toggle("error",error);
  toast.textContent=message;
  timer=setTimeout(()=>toast.hidden=true,error?6000:2600);
}
function error(message) {
  if ($("#editor").open) {
    const box=$("#formError");
    box.textContent=message;
    box.hidden=false;
    box.scrollIntoView({block:"nearest"});
  } else notice(message,true);
}
function post(cmd, data="", rows="") {
  if (bridge) return bridge.postMessage([cmd,data,rows].join("\n"));
  // Local UI preview can edit in memory but never simulates OS actions.
  if (cmd==="load") return receive("load","");
  if (cmd==="save" || cmd==="map") {
    if (data) previewBackup=JSON.stringify(state);
    return receive("applied","\t");
  }
  if (cmd==="login") return receive("login","preview");
  if (cmd==="backup") return receive("backup",previewBackup);
  if (cmd==="import"||cmd==="export") return message("Chức năng này cần chạy trong app macOS.");
  if (cmd==="shortcuts") return receive("listError","Mở app trên Mac để chọn từ Apple Shortcuts.");
  if (cmd==="pick" || cmd==="test") error("Chức năng này cần chạy trong app macOS.");
}
function update(next, message="", initial=false, action="edit") {
  if (pending) return;
  try {
    const rows=Engine.compile(next);
    const maps=s=>Engine.compile(s).split("\n").filter(line=>line.startsWith("map\t")).join("\n");
    const command=!initial && maps(next)!==maps(state)?"map":"save";
    const json=JSON.stringify(next);
    if (new TextEncoder().encode(json).length>1048576) throw Error("Cấu hình vượt quá 1 MB.");
    pending={next,message,initial,action};
    post(command,initial && action!=="first"?"":json,rows);
  } catch (e) { pending=null; error(e.message); }
}
function receive(event,data) {
  switch(event) {
    case "probe": post("ack"); break;
    case "recovery": recovery=data; break;
    case "load":
      try {
        const parsed=data?Engine.recover(data):{state:Engine.defaults()};
        state=parsed.state;
        if (parsed.skipped || parsed.disabled) loadWarning="Bỏ qua "+parsed.skipped+" quy tắc lỗi, tắt "+parsed.disabled+" quy tắc xung đột.";
      } catch {
        state={rules:[],paused:true,intro:false};
        loadWarning="Không đọc được dữ liệu. Vào Cài đặt và dữ liệu để khôi phục bản sao.";
      }
      if (recovery) state.paused=true;
      update(state,"",true,data?"load":"first");
      break;
    case "applied": {
      const [ids,issue]=data.split("\t");
      failed=ids?ids.split(",").map(Number):[];
      mapError=issue;
      if (!pending) return;
      const {next,message,initial,action}=pending;
      if (!initial) {
        if (action==="undo") {past.pop(); future.push(state);}
        else {
          past.push(state);
          if (past.length>20) past.shift();
          if (action==="redo") future.pop(); else future.length=0;
        }
        if (!next.paused) recovery="";
        loadWarning="";
      }
      state=next; pending=null;
      if ($("#editor").open && action!=="pause") $("#editor").close();
      render();
      post("pauseTitle",state.paused?"1":"0");
      if (initial && document.querySelectorAll("article").length===5) post("ready");
      if (message) notice(message);
      break;
    }
    case "picked":
      if (picker?.isConnected) { picker.value=data; picker.dispatchEvent(new Event("input")); }
      break;
    case "error": pending=null; render(); error(data); break;
    case "notice": message(data); break;
    case "settings": openPrefs(); break;
    case "pause": if (state) $("#pause").click(); break;
    case "backup": case "import": review(data); break;
    case "login":
      $("#login").checked=data==="1"||data==="2";
      $("#login").disabled=!["0","1","2"].includes(data);
      $("#loginInfo").textContent=({preview:"Chỉ khả dụng trên macOS.",2:"Đang chờ phê duyệt trong System Settings → Login Items.",3:"Chưa khả dụng. Kiểm tra vị trí cài đặt trong Applications."})[data]||"";
      break;
    case "shortcuts":
      $("#appleNames").replaceChildren(...data.trim().split(/\r?\n/).filter(Boolean).map(s=>new Option(s,s)));
      $("#listMessage").textContent="Chọn trong danh sách gợi ý hoặc nhập chính xác tên shortcut.";
      break;
    case "listError": $("#listMessage").textContent=data; break;
    case "running":
      running=true;
      currentRun={name:state.rules.find(r=>r.id===Number(data))?.name||"Phím tắt",time:new Date().toLocaleTimeString("vi-VN"),result:"Đang chạy"};
      runs.unshift(currentRun); if (runs.length>50) runs.pop();
      $("#current").textContent="Đang chạy · "+currentRun.name;
      $("#activity").hidden=false;
      renderLog(); render(); break;
    case "done":
      running=false; $("#activity").hidden=true;
      if (currentRun) currentRun.result=data||"Hoàn thành";
      renderLog(); render();
      if (data && !data.startsWith("Đã dừng")) error(data); else notice(data||"Đã chạy xong");
      break;
  }
}
window.receive=receive;

function description(r) {
  if (r.kind==="map") return "Đổi phím trên toàn hệ thống";
  if (r.kind==="flow") return r.steps.length+" bước · "+r.steps.map(s=>s.type==="wait"?"Chờ "+s.value+"s":s.value.split("/").pop().replace(/\.app$/i,"") || types[s.type]).join(" → ");
  const s=r.steps[0];
  return types[s.type]+" · "+(s.type==="url"?new URL(s.value).hostname:s.value.split("/").pop().replace(/\.app$/i,"") || "/");
}
function symbol(r) {
  if (r.kind!=="open") return r.kind;
  const s=r.steps[0];
  if (s.type==="app" && s.value.endsWith("/Safari.app")) return "compass";
  if (s.type==="app" && s.value.endsWith("/Calculator.app")) return "calculator";
  return s.type;
}
function issue(r) { return failed.includes(r.id) || (r.kind==="map" && r.on && mapError); }
function card(r) {
  const name=esc(r.name), glyph=symbol(r);
  const label=({hold:"Giữ 500 ms · ",double:"Nhấn 2 lần · ",hyper:"Caps Lock · "})[r.trigger]||"";
  const detail=issue(r)?(r.kind==="map"?"Chưa đổi được phím":"Tổ hợp đang bận hoặc bị macOS chặn"):label+description(r);
  return '<article data-id="'+r.id+'">'+
    '<button class="edit" aria-label="Sửa '+name+'"><span class="tile '+glyph+'">'+icon(glyph)+'</span>'+
    '<span class="text"><strong>'+name+'</strong><span class="'+(issue(r)?"bad":"muted")+'">'+esc(detail)+'</span></span>'+
    '<span class="caps">'+Engine.combination(r).map((key,i)=>r.kind==="map"&&i===1?'<span class="arrow">→</span>':'<kbd>'+esc(key)+'</kbd>').join("")+'</span></button>'+
    '<button class="icon action" data-action="'+(r.kind==="map"?"edit":"test")+'" aria-label="'+(r.kind==="map"?"Chỉnh sửa ":"Chạy thử ")+name+'" title="'+(r.kind==="map"?"Chỉnh sửa":"Chạy thử")+'" '+(r.kind!=="map"&&running?"disabled":"")+'>'+icon(r.kind==="map"?"pen":"play")+'</button>'+
    '<button class="toggle" role="switch" aria-label="Bật '+name+'" aria-checked="'+r.on+'" title="'+(r.on?"Tắt":"Bật")+'"><span></span></button></article>';
}
const fold=s=>s.normalize("NFD").replace(/\p{M}/gu,"").toLowerCase().replace(/đ/g,"d");
function render() {
  if (!state) return;
  $("#undo").disabled=!past.length;
  $("#redo").disabled=!future.length;
  const focus=document.activeElement;
  const focusedCategory=focus?.dataset.kind;
  const focusedId=focus?.closest("article")?.dataset.id;
  const focusedButton=focus?.classList.contains("toggle")?"toggle":focus?.classList.contains("action")?"action":"edit";
  const rules=state.rules;
  $("#profile").replaceChildren(...Engine.profiles(state).map(p=>new Option(p.name,p.name)));
  $("#profile").value=state.profile||"Cá nhân";
  $("#nav").innerHTML=channels.map(k=>'<button data-kind="'+k+'" aria-pressed="'+(category===k)+'">'+icon(k)+kinds[k]+'<small>'+rules.filter(r=>k==="all"||r.kind===k).length+'</small></button>').join("");
  $("#heading").textContent=kinds[category];
  const group=rules.filter(r=>category==="all"||r.kind===category);
  const active=group.filter(r=>r.on&&!issue(r)).length;
  $("#summary").textContent=state.paused?"Đang tạm dừng toàn bộ":active+" / "+group.length+" phím tắt đang hoạt động";
  $("#pause").innerHTML=icon(state.paused?"play":"pause")+(state.paused?"Tiếp tục":"Tạm dừng tất cả");
  $("#pause").classList.toggle("paused",state.paused);
  const search=fold($("#query").value.trim()), status=$("#filter").value;
  const shown=group.filter(r=>(status==="all" || (status==="failed"?issue(r):r.on===(status==="on"))) &&
    fold([r.name,description(r),...Engine.combination(r),...(r.steps||[]).map(s=>s.value)].join(" ")).includes(search));
  $("#list").innerHTML=shown.map(card).join("") || '<div class="empty">'+icon(group.length?"search":category)+'<h3>'+(group.length?"Không tìm thấy kết quả":"Chưa có phím tắt")+'</h3><button class="secondary" id="emptyAction">'+(group.length?"Xóa bộ lọc":"Tạo phím tắt")+'</button></div>';
  if ($("#emptyAction")) $("#emptyAction").onclick=()=>group.length?selectCategory(category):edit();
  $("#intro").hidden=!state.intro||!shown.length||category!=="all";
  const warning=[!bridge?"Xem trước giao diện · Không áp dụng thay đổi lên máy.":"",recovery,loadWarning,mapError,failed.length?"Có tổ hợp không đăng ký được. Hãy đổi tổ hợp hoặc tắt app đang dùng phím đó.":""].filter(Boolean).join(" ");
  $("#warning").hidden=!warning;
  $("#warning").textContent=warning;
  if (focusedCategory) $('nav [data-kind="'+focusedCategory+'"]')?.focus({preventScroll:true});
  if (focusedId) $('[data-id="'+focusedId+'"] .'+focusedButton)?.focus({preventScroll:true});
}
function selectCategory(k) {
  category=k; $("#query").value=""; $("#filter").value="all"; render();
}
$("#query").oninput=render;
$("#filter").onchange=render;
$("#nav").onclick=e=>{
  const button=e.target.closest("button");
  if (button) selectCategory(button.dataset.kind);
};
$("#add").onclick=()=>edit();
$("#profile").onchange=e=>{
  const profile=e.target.value;
  selectCategory("all");
  update(Engine.switchProfile(state,profile),"Đang dùng “"+profile+"”");
};
$("#createProfile").onclick=()=>{
  $("#profileName").value="";
  $("#profileError").textContent="";
  $("#newProfile").showModal();
  $("#profileName").focus();
};
$("#profileForm").onsubmit=e=>{
  e.preventDefault();
  try {
    const next=Engine.switchProfile(state,$("#profileName").value.trim(),true);
    $("#newProfile").close();
    selectCategory("all");
    update(next,"Đã tạo profile “"+next.profile+"”");
  } catch (err) {$("#profileError").textContent=err.message;}
};
$("#settings").onclick=openPrefs;
$("#login").onchange=e=>{e.target.disabled=true;post("login",e.target.checked?"on":"off");};
$("#import").onclick=()=>post("import");
$("#export").onclick=()=>post("export",JSON.stringify(state));
$("#restore").onclick=()=>post("backup");
$("#replace").onclick=()=>{
  $("#review").close(); $("#prefs").close(); selectCategory("all");
  update(candidate,"Đã nhập danh sách. Các phím mới đang tắt.");
};
$("#undo").onclick=()=>{if(past.length) update(past.at(-1),"Đã hoàn tác",false,"undo");};
$("#redo").onclick=()=>{if(future.length) update(future.at(-1),"Đã làm lại",false,"redo");};
$("#history").onclick=()=>{renderLog();$("#log").showModal();};
$("#stop").onclick=()=>post("stop");
$("#dismiss").onclick=()=>update({...state,intro:false});
$("#help").onclick=()=>$("#guide").showModal();
$("#pause").onclick=()=>update({...state,paused:!state.paused},state.paused?"Đã tiếp tục":"Đã tạm dừng",false,"pause");
$("#list").onclick=e=>{
  const item=e.target.closest("article");
  if (!item) return;
  const r=state.rules.find(r=>r.id===Number(item.dataset.id));
  const button=e.target.closest("button");
  if (!button) return;
  if (button.classList.contains("toggle")) {
    update({...state,intro:false,rules:state.rules.map(x=>x===r?{...r,on:!r.on}:x)});
  } else if (button.dataset.action==="test") post("test","",Engine.row(r));
  else edit(r);
};

const options=(items,value)=>items.map(([id,label])=>'<option value="'+id+'" '+(id===value?"selected":"")+'>'+esc(label)+'</option>').join("");
const keyChoices=Object.entries(Engine.keys);
const keyMenu=(id,value,all=false)=>'<select aria-label="'+({from:"Phím nguồn",to:"Phím đích",code:"Phím chính"})[id]+'" id="'+id+'">'+options(keyChoices.filter(([,k])=>all||k.mac!=null).map(([code,k])=>[code,k.label]),value)+'</select>';
function drawTrigger() {
  const r=editing;
  $("#triggerMode").hidden=r.kind==="map";
  $("#mode").value=r.trigger||"key";
  $("#mode").onchange=e=>{
    r.trigger=e.target.value;
    if (r.trigger==="hyper") {r.previousFlags=r.flags; r.flags=0x1b00;}
    else if (r.previousFlags!=null) {r.flags=r.previousFlags;delete r.previousFlags;}
    drawTrigger();
  };
  $("#tabs").innerHTML=channels.slice(1).map(k=>'<button type="button" data-tab="'+k+'" aria-pressed="'+(k===r.kind)+'">'+icon(k)+kinds[k]+'</button>').join("");
  if (r.kind==="map") {
    $("#trigger").innerHTML='<div class="mapFields"><label>Phím nguồn'+keyMenu("from",r.from,true)+'</label><span>→</span><label>Đổi thành'+keyMenu("to",r.to,true)+'</label></div><p>Áp dụng trên toàn hệ thống khi app đang chạy. Tắt công tắc để hoàn tác.</p>';
    ["from","to"].forEach(k=>$("#"+k).onchange=e=>{r[k]=e.target.value;});
    return;
  }
  if (r.trigger==="hyper") {
    $("#trigger").innerHTML='<div class="combination hyper"><kbd>Caps Lock</kbd> + '+keyMenu("code",r.code)+'</div><p>Thay Caps Lock bằng F18 để gọi tổ hợp ⌃⌥⇧⌘ của app. Mỗi lần giữ nhận một phím trong 5 giây. Tắt mọi phím Hyper để khôi phục Caps Lock.</p>';
    $("#code").onchange=e=>{r.code=e.target.value;};
    return;
  }
  $("#trigger").innerHTML='<div class="rowHead">Tổ hợp phím<button type="button" id="record">Ghi tổ hợp</button></div>'+
    '<div class="combination">'+Engine.mods.map(([mask,symbol,name])=>'<button type="button" aria-pressed="'+!!(r.flags&mask)+'" data-mask="'+mask+'" title="'+name+'">'+symbol+' <small>'+name+'</small></button>').join("")+keyMenu("code",r.code)+'</div>';
  $("#code").onchange=e=>{ r.code=e.target.value; };
  document.querySelectorAll("[data-mask]").forEach(button=>button.onclick=()=>{
    r.flags^=Number(button.dataset.mask);
    button.setAttribute("aria-pressed",!!(r.flags&Number(button.dataset.mask)));
  });
  $("#record").onclick=()=>{
    if (recording) return stopRecording();
    recording=true;
    $("#record").textContent="Nhấn tổ hợp…";
    $("#record").focus();
    post("capture");
  };
  $("#record").onblur=stopRecording;
}
function stopRecording() {
  if (!recording) return;
  recording=false;
  if ($("#record")) $("#record").textContent="Ghi tổ hợp";
  post("restore","",Engine.compile(state));
}
document.addEventListener("keydown",e=>{
  if (recording) {
    e.preventDefault();
    if (e.repeat || /^(Shift|Control|Alt|Meta)/.test(e.code)) return;
    const flags=(e.ctrlKey?4096:0)|(e.altKey?2048:0)|(e.shiftKey?512:0)|(e.metaKey?256:0);
    stopRecording();
    if (!flags && e.code==="Escape") return;
    if (!(flags&0x1900) || Engine.keys[e.code]?.mac==null) return error("Hãy nhấn cùng Command, Option hoặc Control.");
    editing.flags=flags; editing.code=e.code;
    $("#formError").hidden=true;
    drawTrigger();
    $("#record").focus();
  } else if (!document.querySelector("dialog[open]") && (e.ctrlKey||e.metaKey) && !e.altKey && !e.shiftKey && ["KeyF","KeyN"].includes(e.code)) {
    e.preventDefault();
    if (e.code==="KeyF") $("#query").focus(); else edit();
  }
},true);
window.addEventListener("blur",stopRecording);
function drawActions() {
  const flow=editing.kind==="flow";
  $("#listMessage").hidden=true;
  if (editing.kind==="map") { $("#actions").innerHTML=""; return; }
  const steps=flow?editing.steps:editing.steps.slice(0,1);
  if (steps.some(s=>s.type==="shortcut")) {
    $("#listMessage").hidden=false;
    $("#listMessage").textContent="Đang lấy danh sách Apple Shortcuts…";
    post("shortcuts");
  }
  const items=Object.entries(types).filter(([type])=>flow || !["wait","shortcut"].includes(type));
  $("#actions").innerHTML='<div class="rowHead">'+(flow?"Các bước thực hiện":"Mở gì?")+'</div>'+steps.map((s,i)=>{
    const choose=["app","folder","file"].includes(s.type);
    const placeholder={url:"https://example.com",wait:"1",shortcut:"Tên trong Apple Shortcuts"}[s.type]||"Đường dẫn trên Mac";
    const move=(act,title,iconName,disabled)=>'<button type="button" class="icon" data-op="'+act+'" aria-label="'+title+" bước "+(i+1)+'" '+(disabled?"disabled":"")+'>'+icon(iconName)+'</button>';
    return '<div class="step" data-idx="'+i+'">'+(flow?'<b>'+(i+1)+'</b>':"")+
      '<select aria-label="Thao tác '+(i+1)+'">'+options(items,s.type)+'</select>'+
      '<input type="'+(s.type==="wait"?"number":"text")+'" '+(s.type==="wait"?'min="0.1" max="60" step="0.1"':"")+' aria-label="'+placeholder+'" placeholder="'+placeholder+'" value="'+esc(s.value)+'">'+
      (choose?'<button type="button" class="secondary" data-op="pick">Chọn…</button>':"")+
      (flow?'<div class="move">'+move("up","Đưa lên","up",i===0)+move("down","Đưa xuống","down",i===steps.length-1)+move("drop","Xóa","close",steps.length===1)+'</div>':"")+'</div>';
  }).join("")+(flow?'<button type="button" id="newStep" '+(steps.length>=30?"disabled":"")+'>'+icon("plus")+'Thêm bước</button>':"");
  document.querySelectorAll(".step").forEach((el,i)=>{
    const input=el.querySelector("input");
    if (steps[i].type==="shortcut") input.setAttribute("list","appleNames");
    input.oninput=()=>{steps[i].value=input.value;};
    el.querySelector("select").onchange=e=>{
      const type=e.target.value;
      editing.steps[i]={type,value:type==="wait"?"1":""};
      drawActions();
      document.querySelector('[data-idx="'+i+'"] input').focus();
    };
    el.querySelectorAll("button").forEach(btn=>btn.onclick=()=>{
      const op=btn.dataset.op;
      if (op==="pick") { picker=input; post("pick",steps[i].type); return; }
      if (op==="drop") steps.splice(i,1);
      else {
        const to=i+(op==="up"?-1:1);
        [steps[i],steps[to]]=[steps[to],steps[i]];
      }
      drawActions();
    });
  });
  if (flow) $("#newStep").onclick=()=>{
    editing.steps.push({type:"app",value:""});
    drawActions();
    $("#actions .step:last-of-type select").focus();
  };
}
$("#tabs").onclick=e=>{
  const kind=e.target.closest("button")?.dataset.tab;
  if (!kind || kind===editing.kind) return;
  if (kind==="open" && ["wait","shortcut"].includes(editing.steps[0].type)) {
    editing.steps.unshift({type:"app",value:""});
  }
  editing.kind=kind;
  $("#formError").hidden=true;
  drawTrigger(); drawActions();
};
function edit(rule) {
  if (!state || pending) return;
  const ids=new Set(state.rules.map(x=>x.id));
  let id=1;
  while(ids.has(id)) id++;
  editing={id,name:"",on:true,
    kind:category==="all"?"open":category,from:"CapsLock",to:"Escape",flags:2304,code:"KeyK",
    steps:[{type:"app",value:""}],...(rule?structuredClone(rule):{})};
  $("#dialogTitle").textContent=rule?"Sửa phím tắt":"Tạo phím tắt";
  $("#remove").hidden=!rule;
  $("#name").value=editing.name;
  $("#enabled").checked=editing.on;
  $("#formError").hidden=true;
  drawTrigger(); drawActions();
  $("#editor").showModal();
  $("#name").focus();
}
$("#editor").addEventListener("close",stopRecording);
document.querySelectorAll("[data-close]").forEach(el=>el.onclick=()=>el.closest("dialog").close());
$("#form").onsubmit=e=>{
  e.preventDefault();
  stopRecording();
  const {id,kind,code,flags,from,to,steps}=editing;
  const r={id,kind,name:$("#name").value.trim(),on:$("#enabled").checked};
  if (kind==="map") Object.assign(r,{from,to});
  else Object.assign(r,{code,flags,trigger:editing.trigger||"key",steps:steps.slice(0,kind==="open"?1:30).map(s=>({...s,value:s.value.trim()}))});
  const rules=state.rules.filter(x=>x.id!==id);
  if (rules.length===state.rules.length) rules.unshift(r);
  else rules.splice(state.rules.findIndex(x=>x.id===id),0,r);
  try { Engine.compile({...state,rules}); } catch (err) { return error(err.message); }
  selectCategory(category==="all"?category:kind);
  update({...state,intro:false,rules},"Đã lưu phím tắt");
};
$("#remove").onclick=()=>{
  $("#deleteText").textContent="“"+editing.name+"” sẽ bị xóa khỏi danh sách.";
  $("#confirm").showModal();
};
$("#delete").onclick=()=>{
  $("#confirm").close();
  update({...state,rules:state.rules.filter(x=>x.id!==editing.id),intro:false},"Đã xóa phím tắt");
};
post("load");
