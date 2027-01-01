"use strict";
const HOST="com.catpassword.desktop", pending=new Map();
const ownPopup=sender=>sender.id===chrome.runtime.id&&sender.url===chrome.runtime.getURL("popup.html");
const origin=url=>{try{const u=new URL(url);return u.protocol==="https:"&&!u.port&&!u.username&&!u.password?u.origin:null}catch{return null}};
const scriptId=site=>"cat-"+Array.from(new TextEncoder().encode(site)).map(x=>x.toString(16).padStart(2,"0")).join("");
chrome.permissions.onRemoved.addListener(async()=>{for(const [id,p] of pending){if(!await chrome.permissions.contains({origins:[p.origin+"/*"]}))drop(id)} const scripts=await chrome.scripting.getRegisteredContentScripts();for(const s of scripts)if(s.id.startsWith("cat-")&&!await chrome.permissions.contains({origins:s.matches}))await chrome.scripting.unregisterContentScripts({ids:[s.id]})});
const active=async()=>{const [tab]=await chrome.tabs.query({active:true,currentWindow:true});if(!tab?.id||!origin(tab.url))throw Error("HTTPS page required.");return tab};
const native=req=>new Promise((resolve,reject)=>{
 // connectNative keeps the MV3 worker alive while the desktop review is pending.
 const port=chrome.runtime.connectNative(HOST);let done=false,timer;
 const finish=(error,response)=>{if(done)return;done=true;clearTimeout(timer);try{port.disconnect()}catch{};error?reject(Error(error)):resolve(response)};
 port.onMessage.addListener(r=>finish(!r||r.error?(r?.error||"No desktop response."):null,r));
 port.onDisconnect.addListener(()=>finish("Desktop connection ended."));
 timer=setTimeout(()=>finish("Desktop approval expired."),65000);
 try{port.postMessage(req)}catch{finish("Cannot send desktop request.")}
});
function drop(id){const old=pending.get(id);if(old)old.password="";pending.delete(id);chrome.action.setBadgeText({tabId:id,text:""}).catch(()=>{})}
chrome.tabs.onRemoved.addListener(drop);
chrome.tabs.onUpdated.addListener((id,change)=>{const p=pending.get(id);if(p&&change.url&&origin(change.url)!==p.origin)drop(id)});
async function capture(msg,sender){
 if(sender.frameId!==0||!sender.tab?.id||origin(sender.url)!==msg.origin||typeof msg.password!=="string"||!msg.password||msg.password.length>65536||typeof msg.username!=="string"||msg.username.length>4096)return;
 const pattern=msg.origin+"/*";
 if(!await chrome.permissions.contains({origins:[pattern]}))return;
 const id=sender.tab.id;const record={origin:msg.origin,username:msg.username,password:msg.password,expires:Date.now()+60000};
 const old=pending.get(id);if(old)old.password="";pending.set(id,record);chrome.action.setBadgeText({tabId:id,text:"+"});setTimeout(()=>{if(pending.get(id)===record)drop(id)},60000)
}
async function handle(msg,sender){
 if(msg.action==="capture"){await capture(msg,sender);return {ok:true}}
 if(!ownPopup(sender))throw Error("Untrusted caller.");
 const tab=await active(),site=origin(tab.url),p=pending.get(tab.id),pattern=site+"/*";
 if(p&&(p.expires<Date.now()||p.origin!==site))drop(tab.id);
 if(msg.action==="status"){const p=pending.get(tab.id);return {origin:site,enabled:await chrome.permissions.contains({origins:[pattern]}),suggestion:p?{username:p.username}:null}}
 if(msg.action==="enable"){
  // Permission requested from the popup's direct user click; verify again here.
  if(!await chrome.permissions.contains({origins:[pattern]}))throw Error("Site permission missing.");
  const id=scriptId(site);
  if(!(await chrome.scripting.getRegisteredContentScripts({ids:[id]})).length)await chrome.scripting.registerContentScripts([{id,matches:[pattern],js:["content.js"],allFrames:false,persistAcrossSessions:true,runAt:"document_idle"}]);
  await chrome.scripting.executeScript({target:{tabId:tab.id},files:["content.js"]});
  return {ok:true}
 }
 if(msg.action==="disable"){drop(tab.id);const id=scriptId(site);if((await chrome.scripting.getRegisteredContentScripts({ids:[id]})).length)await chrome.scripting.unregisterContentScripts({ids:[id]});await chrome.permissions.remove({origins:[pattern]});return {ok:true}}
 if(msg.action==="decline"){drop(tab.id);return {ok:true}}
 if(msg.action==="save"){
  const p=pending.get(tab.id);if(!p||p.expires<Date.now()||p.origin!==site||!await chrome.permissions.contains({origins:[pattern]}))throw Error("Suggestion expired or permission revoked.");const req={action:"save",origin:site,username:p.username,password:p.password};drop(tab.id);
  try{const response=await native(req);return {ok:response.saved===true}}finally{req.password=""}
 }
 if(msg.action==="fill"){
  // Snapshot top document, not just tab ID. Target the exact same document after approval.
  const [snap]=await chrome.scripting.executeScript({target:{tabId:tab.id,frameIds:[0]},func:()=>location.origin});
  if(snap?.result!==site||!snap.documentId)throw Error("Page changed.");
  const r=await native({action:"fill",origin:site});
  if(r.origin!==site||typeof r.password!=="string"||typeof r.username!=="string")throw Error("Invalid desktop response.");
  try{
   const current=await chrome.tabs.get(tab.id);if(origin(current.url)!==site||!current.active)throw Error("Page changed.");
   const [done]=await chrome.scripting.executeScript({target:{tabId:tab.id,documentIds:[snap.documentId]},func:(site,username,password)=>{
    if(location.origin!==site||window.top!==window)return false;
    const visible=x=>!x.disabled&&!x.readOnly&&x.getClientRects().length>0;
    const pass=[...document.querySelectorAll('input[type=password]')].filter(visible);
    if(pass.length!==1||pass[0].autocomplete==="new-password"||!pass[0].form)return false;
    const form=pass[0].form;try{if(new URL(form.action,location.href).origin!==site||form.method.toLowerCase()!=="post")return false;for(const x of form.querySelectorAll("[formaction],[formmethod]")){if(x.hasAttribute("formaction")&&new URL(x.formAction,location.href).origin!==site)return false;if(x.hasAttribute("formmethod")&&x.formMethod.toLowerCase()!=="post")return false}}catch{return false}
    const list=[...form.querySelectorAll("input")].filter(x=>["text","email","tel"].includes(x.type)&&visible(x));
    const user=list.find(x=>x.autocomplete==="username")||(list.length===1?list[0]:null);
    if(!user)return false;
    const set=(x,v)=>{Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,"value").set.call(x,v);x.dispatchEvent(new Event("input",{bubbles:true}));x.dispatchEvent(new Event("change",{bubbles:true}))};
    set(user,username);set(pass[0],password);return true;
   },args:[site,r.username,r.password]});
   if(!done?.result)throw Error("No unambiguous login form.");return {ok:true};
  }finally{r.password=""}
 }
 throw Error("Unknown action.");
}
chrome.runtime.onMessage.addListener((message,sender,reply)=>{handle(message,sender).then(reply,e=>reply({error:String(e.message||"Operation failed.")}));return true});
