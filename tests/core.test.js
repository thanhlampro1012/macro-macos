const test = require("node:test");
const assert = require("node:assert/strict");
const E = require("../ui/core.js");
test("profiles switch independently and imports disable inactive profiles",()=>{
  const state=E.defaults();
  state.rules[0].on=true;
  const other=E.switchProfile(state,"Học tập");
  assert.equal(E.compile(other),"");
  const back=E.switchProfile(other,"Cá nhân");
  assert.equal(E.compile(back),E.compile(state));
  const custom=E.switchProfile(back,"Slide",true);
  assert.throws(()=>E.switchProfile(custom,"slide",true));
  const imported=E.recover(JSON.stringify(custom),true).state;
  assert.equal(E.compile(E.switchProfile(imported,"Cá nhân")),"");
  const saved=E.recover(JSON.stringify(custom)).state;
  assert.equal(E.compile(E.switchProfile(saved,"Cá nhân")),E.compile(state));
});
test("Hyper reserves Caps Lock once and never overrides an existing remap",()=>{
  const [a,b,,map]=E.defaults().rules;
  const rules=[a,b].map(r=>({...r,on:true,trigger:"hyper",flags:0x1b00}));
  const rows=E.compile({rules}).split("\n");
  assert.equal(rows.length,3);
  assert.equal(rows[2],"map\t57\t109");
  assert.match(rows[0],/^hyper\t1\t1\t6912/);
  assert.throws(()=>E.compile({rules:[...rules,{...map,on:true}]}),/Caps Lock/);
  assert.equal(E.compile({rules,paused:true}),"");
});
test("hold and double tap use a distinct native trigger and still reject duplicate combos",()=>{
  const a=E.defaults().rules[0];
  for (const trigger of ["hold","double"]) {
    const r={...a,trigger,on:true};
    assert.ok(E.row(r).startsWith(trigger+"\t"));
    assert.throws(()=>E.compile({rules:[r,{...a,id:92,on:true}]}),/Trùng/);
  }
  assert.throws(()=>E.row({...a,trigger:"unknown"}));
});

test("system shortcuts are rejected when enabled and cross-category collisions work in either order",()=>{
  const [open,,,map]=E.defaults().rules;
  const launch={...open,on:true};
  for (const [flags,code] of [[256,"KeyQ"],[256,"Tab"],[256,"Space"],[2304,"Escape"],[4352,"KeyQ"]]) {
    assert.throws(()=>E.compile({rules:[{...launch,flags,code}]}),/macOS/);
  }
  const change={...map,on:true,from:open.code};
  for (const rules of [[launch,change],[change,launch]]) assert.throws(()=>E.compile({rules}),/đã dùng/);
  assert.doesNotThrow(()=>E.compile({rules:[launch,map]}));
});
test("recovery keeps valid rules even with invalid disabled data and duplicate IDs",()=>{
  const [a,b,c]=E.defaults().rules;
  const raw={rules:[{...a,on:true},{...b,steps:[{type:"file",value:false}]},a,{...c,on:true,code:a.code}]};
  const recovered=E.recover(JSON.stringify(raw));
  assert.equal(recovered.skipped,2);
  assert.equal(recovered.disabled,1);
  assert.deepEqual(recovered.state.rules.map(r=>r.on),[true,false]);
  assert.doesNotThrow(()=>E.compile(recovered.state));
});
test("import validates before replacing, strips extra fields and disables every rule",()=>{
  const s=E.defaults();
  s.rules.forEach(r=>{r.on=true;r.extra="ignored";});
  const data=E.recover(JSON.stringify(s),true);
  assert.equal(E.compile(data.state),"");
  assert.ok(data.state.rules.every(r=>!r.on && !r.extra));
  for (const raw of ["oops",'{"version":3,"rules":[]}','{"rules":[null]}','{"rules":false}']) assert.throws(()=>E.recover(raw,true));
});
test("invalid mapping names and malformed fields cannot enter the UI",()=>{
  const [a,,,map]=E.defaults().rules;
  for (const item of [{...map,from:"__proto__"},{...a,on:"false"},{...a,flags:"256"},{...a,name:{}},{...a,steps:[{type:"file",value:"/a\0b"}]}])
    assert.throws(()=>E.recover(JSON.stringify({rules:[item]})));
});
test("500 healthy rules survive JSON round trip",()=>{
  const rules=[];
  const keys=Object.keys(E.keys).filter(k=>E.keys[k].mac!=null);
  for (const flags of [0x1900,0x1b00,0x1800,0xa00,0x900,0x1100,0x1a00]) {
    for (const code of keys) {
      if (rules.length===500) break;
      if ((flags===0x900 && code==="Escape") || (flags===0x1100 && code==="KeyQ")) continue;
      rules.push({...E.defaults().rules[0],id:rules.length+1,on:true,code,flags});
    }
  }
  assert.equal(E.compile(E.recover(JSON.stringify({rules})).state).split("\n").length,500);
});

test("starter rules make no changes until enabled",()=>{
  const s=E.defaults();
  assert.equal(E.compile(s),"");
  s.rules.forEach(r=>r.on=true);
  const rows=E.compile(s).split("\n");
  assert.equal(rows.length,5);
  assert.equal(rows[3],"map\t57\t41");
  assert.match(rows[0],/^key\t1\t1\t2304\tpath\t%2FApplications%2FSafari.app$/);
  assert.match(rows[4],/Calendar.app\twait\t1000\tpath\t.*Notes.app/);
  assert.equal(E.compile({...s,paused:true}),"");
});

test("conflicts across launchers and workflows are detected",()=>{
  const s=E.defaults(), a=s.rules[0];
  a.on=true;
  Object.assign(s.rules[4],{code:a.code,on:true});
  assert.throws(()=>E.compile(s),/Trùng/);
  a.on=false;
  assert.doesNotThrow(()=>E.compile(s));
});
test("a physical key can have only one remap",()=>{
  const s=E.defaults();
  const a=s.rules[3];
  a.on=true;
  s.rules.push({...a,id:7,to:"Tab"});
  assert.throws(()=>E.compile(s),/Trùng/);
  assert.throws(()=>E.row({...a,from:a.to}),/khác nhau/);
});
test("keyboard codes are unique, including virtual key zero",()=>{
  const keys=Object.values(E.keys);
  for (const field of ["mac","hid"]) {
    const values=keys.map(k=>k[field]).filter(x=>x!=null);
    assert.equal(values.length,new Set(values).size);
  }
  const a=E.defaults().rules[0];
  assert.match(E.row({...a,code:"KeyA"}),/^key\t1\t0\t/);
  assert.throws(()=>E.row({...a,flags:512}),/Command/);
  assert.throws(()=>E.row({...a,code:"CapsLock"}),/Command/);
});
test("only HTTP(S), absolute paths and bounded delays are accepted",()=>{
  const r=E.defaults().rules[4];
  for(const [type,value] of [["url","javascript:alert(1)"],["url","file:///tmp"],["file","test"],["app","/bin/sh"],["shortcut","--help"],["wait","0"],["wait","61"]]) {
    assert.throws(()=>E.row({...r,steps:[r.steps[0],{type,value}]}));
  }
  assert.throws(()=>E.row({...r,steps:Array(31).fill(r.steps[0])}));
});
test("Unicode and delimiters remain a single shortcut argument",()=>{
  const name="Bắt đầu\t& Chờ\n#1";
  const line=E.row({...E.defaults().rules[4],steps:[{type:"shortcut",value:name}]});
  assert.equal(line.split("\t").length,6);
  assert.equal(decodeURIComponent(line.split("\t")[5]),name);
});
