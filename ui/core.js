"use strict";

const Engine = (() => {
  // DOM physical key, Carbon virtual key code, USB HID usage, display name.
  const keys = {};
  function bind(code, mac, hid, label) { keys[code] = {mac, hid, label}; }
  const letters = [0,11,8,2,14,3,5,4,34,38,40,37,46,45,31,35,12,15,1,17,32,9,13,7,16,6];
  letters.forEach((mac,i) => {
    const char = String.fromCharCode(65+i);
    bind("Key"+char, mac, i+4, char);
  });
  [18,19,20,21,23,22,26,28,25,29].forEach((mac,i) => bind("Digit"+((i+1)%10),mac,30+i,String((i+1)%10)));
  [122,120,99,118,96,97,98,100,101,109,103,111].forEach((mac,i) => bind("F"+(i+1),mac,58+i,"F"+(i+1)));
  [
    ["Space",49,44,"Space"],["Backspace",51,42,"Delete"],["Escape",53,41,"Esc"],
    ["Tab",48,43,"Tab"],["Enter",36,40,"Return"],["CapsLock",null,57,"Caps Lock"],
    ["ArrowLeft",123,80,"←"],["ArrowRight",124,79,"→"],["ArrowUp",126,82,"↑"],["ArrowDown",125,81,"↓"],
    ["Home",115,74,"Home"],["End",119,77,"End"],["PageUp",116,75,"Page Up"],["PageDown",121,78,"Page Down"],
    ["Delete",117,76,"Forward Delete"],["Minus",27,45,"-"],["Equal",24,46,"="],
    ["BracketLeft",33,47,"["],["BracketRight",30,48,"]"],["Backslash",42,49,"\\"],
    ["Semicolon",41,51,";"],["Quote",39,52,"'"],["Backquote",50,53,"`"],
    ["Comma",43,54,","],["Period",47,55,"."],["Slash",44,56,"/"],
    ["ControlLeft",null,224,"Control trái"],["ShiftLeft",null,225,"Shift trái"],
    ["AltLeft",null,226,"Option trái"],["MetaLeft",null,227,"Command trái"],
    ["ControlRight",null,228,"Control phải"],["ShiftRight",null,229,"Shift phải"],
    ["AltRight",null,230,"Option phải"],["MetaRight",null,231,"Command phải"]
  ].forEach(row => bind(...row));
  const mods = [[4096,"⌃","Control"],[2048,"⌥","Option"],[512,"⇧","Shift"],[256,"⌘","Command"]];
  function defaults() {
    const app = value => ({type:"app",value:value+".app"});
    const key = (id,name,code,steps) => ({id,name,kind:steps.length>1?"flow":"open",code,flags:2304,steps,on:false});
    return {paused:false, intro:true, rules:[
      key(1,"Mở Safari","KeyS",[app("/Applications/Safari")]),
      key(2,"Máy tính","KeyC",[app("/System/Applications/Calculator")]),
      key(3,"Google Dịch","KeyG",[{type:"url",value:"https://translate.google.com/"}]),
      {id:4,name:"Caps Lock thành Esc",kind:"map",from:"CapsLock",to:"Escape",on:false},
      key(5,"Bắt đầu làm việc","KeyW",[app("/System/Applications/Calendar"),{type:"wait",value:"1"},app("/System/Applications/Notes")])
    ]};
  }
  function combination(r) {
    if (r.kind==="map") return [keys[r.from]?.label,"→",keys[r.to]?.label];
    if (r.trigger==="hyper") return ["Hyper",keys[r.code]?.label];
    return mods.filter(([mask])=>r.flags&mask).map(m=>m[1]).concat(keys[r.code]?.label || "?");
  }
  function normalize(step) {
    const value = String(step.value).trim();
    switch (step.type) {
      case "app": case "file": case "folder":
        if (!value.startsWith("/") || (step.type==="app" && !/\.app$/i.test(value)))
          throw Error("Chọn đường dẫn đầy đủ trên máy Mac.");
        return ["path",value];
      case "url": {
        let url;
        try { url = new URL(value); } catch {}
        if (!url || !["http:","https:"].includes(url.protocol) || !/^https?:\/\//i.test(value) || !url.hostname)
          throw Error("Nhập địa chỉ bắt đầu bằng https:// hoặc http://.");
        return ["url",url.href];
      }
      case "shortcut":
        if (!value || value.startsWith("-")) throw Error("Nhập đúng tên trong Apple Shortcuts.");
        return ["shortcut",value];
      case "wait":
        if (!(Number(value)>=0.1 && Number(value)<=60)) throw Error("Thời gian chờ từ 0,1 đến 60 giây.");
        return ["wait",String(Math.round(Number(value)*1000))];
      default: throw Error("Thao tác chưa được hỗ trợ.");
    }
  }
  function row(r) {
    if (!Number.isInteger(r.id) || r.id<1 || r.id>4294967295 || typeof r.name!=="string" || !r.name.trim() || r.name.length>80 || typeof r.on!=="boolean") throw Error("Tên hoặc mã phím tắt không hợp lệ.");
    if (r.kind==="map") {
      if (![r.from,r.to].every(k=>typeof k==="string" && Object.hasOwn(keys,k)) || r.from===r.to) throw Error("Chọn hai phím khác nhau.");
      return ["map",keys[r.from].hid,keys[r.to].hid].join("\t");
    }
    if (!["open","flow"].includes(r.kind) || typeof r.code!=="string" || keys[r.code]?.mac==null || !Number.isInteger(r.flags) || r.flags>0x1b00 || r.flags<0 || !(r.flags & 0x1900) || r.flags & ~0x1b00)
      throw Error("Chọn một phím cùng Command, Option hoặc Control.");
    if (!Array.isArray(r.steps) || !r.steps.length || r.steps.length>30 || (r.kind==="open" && (r.steps.length!==1 || r.steps[0].type==="shortcut")) || r.steps.every(s=>s.type==="wait"))
      throw Error("Thêm ít nhất một thao tác để chạy.");
    const trigger=r.trigger??"key";
    if (!["key","double","hold","hyper"].includes(trigger) || (trigger==="hyper" && r.flags!==0x1b00))
      throw Error("Kiểu kích hoạt không hợp lệ.");
    const args = [trigger,r.id,keys[r.code].mac,r.flags];
    r.steps.forEach((s,i)=>{
      try {
        if (typeof s.value!=="string" || s.value.includes("\0")) throw Error("Giá trị không hợp lệ.");
        const [type,value] = normalize(s);
        args.push(type,encodeURIComponent(value));
      } catch (err) { throw Error((r.kind==="flow"?"Bước "+(i+1)+". ":"")+err.message); }
    });
    return args.join("\t");
  }
  const reserved=new Set(["256-KeyQ","256-KeyW","256-KeyH","256-Tab","256-Space","2304-Escape","4352-KeyQ"]);
  function checkActive(rule,active) {
    const signature=rule.kind==="map"?rule.from:rule.flags+"-"+rule.code;
    if (reserved.has(signature)) throw Error("Tổ hợp "+combination(rule).join(" ")+" dành cho macOS. Hãy chọn tổ hợp khác.");
    if (active.has(signature)) throw Error("Trùng phím giữa “"+active.get(signature).name+"” và “"+rule.name+"”.");
    for (const prior of active.values()) {
      if ((rule.kind==="map")===(prior.kind==="map")) continue;
      const [map,key]=rule.kind==="map"?[rule,prior]:[prior,rule];
      if (map.from==="CapsLock" && key.trigger==="hyper") throw Error("Caps Lock đang được dùng cho Hyper Key hoặc đổi phím. Hãy tắt một trong hai.");
      if (map.from===key.code) throw Error("Phím "+keys[map.from].label+" đã dùng trong “"+prior.name+"”. Hãy đổi phím hoặc tắt quy tắc tương ứng.");
    }
    active.set(signature,rule);
  }
  function compile(state) {
    const active = new Map(), ids = new Set(), rows = [];
    for (const rule of state.rules) {
      const line = row(rule);
      if (ids.has(rule.id)) throw Error("Mã phím tắt bị trùng.");
      ids.add(rule.id);
      if (!rule.on) continue;
      checkActive(rule,active);
      rows.push(line);
    }
    if ([...active.values()].some(r=>r.trigger==="hyper" && r.kind!=="map")) rows.push("map\t57\t109");
    return state.paused ? "" : rows.join("\n");
  }
  function readRules(raw, imported) {
    if (!Array.isArray(raw?.rules)) throw Error("Danh sách phím tắt không hợp lệ.");
    const active=new Map(), ids=new Set(), rules=[];
    let skipped=0, disabled=0;
    for (const item of raw.rules) {
      try {
        const {id,name,kind,on}=item;
        const rule={id,name,kind,on};
        if (kind==="map") Object.assign(rule,{from:item.from,to:item.to});
        else Object.assign(rule,{code:item.code,flags:item.flags,trigger:item.trigger??"key",steps:item.steps.map(({type,value})=>({type,value}))});
        row(rule);
        if (ids.has(id)) throw Error();
        ids.add(id);
        if (imported) rule.on=false;
        if (rule.on) {
          try { checkActive(rule,active); }
          catch {rule.on=false; disabled++;}
        }
        rules.push(rule);
      } catch { skipped++; }
    }
    return {rules,skipped,disabled};
  }
  const baseProfiles=()=>["Học tập","Làm việc","Gaming"].map(name=>({name,rules:[]}));
  const profiles=s=>[{name:s.profile||"Cá nhân",rules:s.rules},...(s.profiles??baseProfiles())];
  function switchProfile(s,name,create=false) {
    const groups=profiles(s);
    const current=groups.find(p=>p.name.toLowerCase()===name.toLowerCase());
    if (create && (current || !name.trim() || name.length>40 || groups.length>=32)) throw Error("Tên trống hoặc trùng, hoặc đã đủ 32 profile.");
    if (!create && !current) throw Error("Không tìm thấy profile.");
    return {...s,version:2,profile:current?.name||name,rules:current?.rules||[],profiles:groups.filter(p=>p!==current),intro:false};
  }
  function recover(text, imported=false) {
    const raw=JSON.parse(text);
    if (!raw || ![1,2].includes(raw.version??1)) throw Error("Định dạng cấu hình không hợp lệ.");
    const current=readRules(raw,imported);
    const validName=s=>typeof s==="string" && s.trim().length>0 && s.length<=40;
    const profile=validName(raw.profile)?raw.profile:"Cá nhân";
    const groups=[],seen=new Set([profile.toLowerCase()]);
    let {skipped,disabled}=current;
    for (const group of Array.isArray(raw.profiles)?raw.profiles:baseProfiles()) {
      if (!validName(group?.name) || seen.has(group.name.toLowerCase()) || seen.size>=32 || !Array.isArray(group.rules)) {skipped++;continue;}
      const res=readRules(group,imported);
      groups.push({name:group.name,rules:res.rules});
      seen.add(group.name.toLowerCase());
      skipped+=res.skipped; disabled+=res.disabled;
    }
    if (skipped && !current.rules.length && !groups.some(p=>p.rules.length)) throw Error("Không có phím tắt hợp lệ trong file.");
    return {state:{version:2,profile,profiles:groups,paused:raw.paused===true,intro:!imported && raw.intro===true,rules:current.rules},skipped,disabled};
  }
  return {keys,mods,defaults,combination,compile,row,recover,profiles,switchProfile};
})();
if (typeof module !== "undefined") module.exports = Engine;
