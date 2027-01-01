const vm=require("node:vm"),fs=require("node:fs"),assert=require("node:assert/strict");
const runtimeId="test-extension";
let calls=[],tab={id:1,url:"https://example.test/login",active:true},permission=true,replyHook=null,snap="doc-1",nativeResponse={origin:"https://example.test",username:"dummy",password:"fake"};
const event=()=>({addListener:()=>{}});
const chrome={
 runtime:{id:runtimeId,getURL:x=>"chrome-extension://test/"+x,onMessage:{addListener:f=>{replyHook=f}},connectNative:()=>{let handler;return {onMessage:{addListener:f=>{handler=f}},onDisconnect:event(),disconnect:()=>{},postMessage:r=>{calls.push(JSON.parse(JSON.stringify(r)));queueMicrotask(()=>handler(nativeResponse))}}}},
 tabs:{query:async()=>[tab],get:async()=>tab,onRemoved:event(),onUpdated:event()},
 permissions:{contains:async()=>permission,onRemoved:event()},
 action:{setBadgeText:async()=>{}},
 scripting:{executeScript:async x=>{calls.push(x);return x.target.documentIds?[{result:true}]:[{result:"https://example.test",documentId:snap}]}}
};
const ctx=vm.createContext({chrome,URL,TextEncoder,setTimeout:()=>1,clearTimeout:()=>{},Date});vm.runInContext(fs.readFileSync(__dirname+"/worker.js","utf8"),ctx);
const pop={id:runtimeId,url:"chrome-extension://test/popup.html"},page={id:runtimeId,url:"https://example.test/login",tab:{id:1},frameId:0};
const msg=(m,s)=>new Promise(resolve=>replyHook(m,s,resolve));
(async()=>{
 assert((await msg({action:"fill"},page)).error);
 assert.equal(calls.length,0);
 const capture={action:"capture",origin:"https://example.test",username:"fake user",password:"fake pass"};
 await msg(capture,{...page,frameId:2});assert.equal((await msg({action:"status"},pop)).suggestion,null);
 permission=false;await msg(capture,page);assert.equal((await msg({action:"status"},pop)).suggestion,null);
 permission=true;await msg(capture,page);let s=await msg({action:"status"},pop);assert.equal(s.suggestion.username,"fake user");assert(!JSON.stringify(s).includes("fake pass"));
 nativeResponse={saved:true};assert((await msg({action:"save"},pop)).ok);assert.equal(calls.at(-1).password,"fake pass");assert.equal((await msg({action:"status"},pop)).suggestion,null);
 calls=[];nativeResponse={origin:"https://wrong.test",username:"dummy",password:"fake"};assert((await msg({action:"fill"},pop)).error);assert.equal(calls.filter(x=>x.target?.documentIds).length,0);
 nativeResponse={origin:"https://example.test",username:"dummy",password:"fake"};assert((await msg({action:"fill"},pop)).ok);assert.equal(calls.at(-1).target.documentIds[0],"doc-1");
 tab={...tab,url:"http://example.test/login"};assert((await msg({action:"fill"},pop)).error);
 console.log("Pass: extension worker untrusted sender, iframe, permission, no password in suggestion, one-shot save, exact origin, exact document, HTTPS-only");
})().catch(e=>{console.error(e);process.exitCode=1});
