"use strict";
const $=x=>document.getElementById(x);let site=null,busy=false;
const prefs=(navigator.languages||[navigator.language]).map(x=>String(x).toLowerCase());
const locale=prefs.map(l=>l.startsWith("zh")?(/hant|-(tw|hk|mo)/.test(l)?"zh-TW":"zh-CN"):l.startsWith("pt")?"pt-BR":Object.keys(CAT_BROWSER_MESSAGES).find(k=>k.toLowerCase()===l)||l.split("-")[0]).find(l=>CAT_BROWSER_MESSAGES[l])||"en";
const t=k=>CAT_BROWSER_MESSAGES[locale][k]||CAT_BROWSER_MESSAGES.en[k]||k;
document.documentElement.lang=locale;document.documentElement.dir=locale==="ar"?"rtl":"ltr";
document.querySelectorAll("[data-text]").forEach(n=>n.textContent=t(n.dataset.text));
async function call(action){const r=await chrome.runtime.sendMessage({action});if(r?.error)throw Error(r.error);return r}
async function refresh(){const r=await call("status");site=r.origin;$("site").textContent=site;$("enable").hidden=r.enabled;$("disable").hidden=!r.enabled;$("suggestion").hidden=!r.suggestion;$("account").textContent=r.suggestion?t("Account")+": "+r.suggestion.username:""}
async function run(action){if(busy)return;busy=true;document.querySelectorAll("button").forEach(b=>b.disabled=true);try{$("status").textContent=t("Review in Cat Password");const r=await call(action);if(!r?.ok)throw Error("Operation not confirmed.");$("status").textContent=t("Done");await refresh()}catch(e){$("status").textContent=e.message}finally{busy=false;document.querySelectorAll("button").forEach(b=>b.disabled=false)}}
$("enable").onclick=async()=>{try{if(site&&await chrome.permissions.request({origins:[site+"/*"]}))await run("enable")}catch(e){$("status").textContent=e.message}};
for(const action of ["fill","save","decline","disable"])$(action).onclick=()=>run(action);
refresh().catch(e=>{$("status").textContent=e.message;["fill","enable","save"].forEach(x=>$(x).disabled=true)});
