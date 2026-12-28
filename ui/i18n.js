"use strict";
/* Bundled local messages; no translation requests or remote resources. */
globalThis.CatI18n = (() => {
  const messages = globalThis.CAT_MESSAGES;
  // WKWebView on older Monterey versions does not expose Object.hasOwn.
  const own = (obj, key) => Object.prototype.hasOwnProperty.call(obj, key);
  const names = {
    en:"English","zh-TW":"繁體中文","zh-CN":"简体中文",ja:"日本語",ko:"한국어",
    es:"Español","pt-BR":"Português (Brasil)",fr:"Français",de:"Deutsch",it:"Italiano",
    ru:"Русский",ar:"العربية",hi:"हिन्दी",id:"Bahasa Indonesia",vi:"Tiếng Việt",th:"ไทย",tr:"Türkçe"
  };
  let preference="system";
  try { const v=localStorage.getItem("cat-language"); if(v==="system" || own(names,v)) preference=v; } catch(_) {}
  const normalize = value => {
    const lower=String(value||"").toLowerCase().replaceAll("_","-");
    if(lower==="zh" || lower.startsWith("zh-")) {
      return /(^|-)hant($|-)|(^|-)(tw|hk|mo)($|-)/.test(lower)?"zh-TW":"zh-CN";
    }
    if(lower==="pt" || lower.startsWith("pt-"))return "pt-BR";
    const exact=Object.keys(names).find(k=>k.toLowerCase()===lower);
    return exact || (own(names,lower.split("-")[0])?lower.split("-")[0]:null);
  };
  let locale="en", captured=[];
  function resolve() {
    if(preference!=="system")return preference;
    return (navigator.languages||[navigator.language]).map(normalize).find(Boolean)||"en";
  }
  function t(key,values={}) {
    const k=String(key);
    const matched=own(messages.en,k)?k:Object.keys(messages.en).find(x=>x.toLowerCase()===k.toLowerCase());
    return (matched?messages[locale][matched]||messages.en[matched]:k).replace(/\{([a-z]+)\}/g,(m,p)=>own(values,p)?String(values[p]):m);
  }
  function number(value) {return new Intl.NumberFormat(locale).format(value);}
  function date(value) {return new Intl.DateTimeFormat(locale,{year:"numeric",month:"short",day:"numeric"}).format(value);}
  function capture() {
    captured=[];
    const roots=[...document.querySelectorAll("#auth,.sidebar,.items-header,.items-footer,#items")];
    for(const root of roots) {
      const walker=document.createTreeWalker(root,NodeFilter.SHOW_TEXT);
      while(walker.nextNode()){
        const node=walker.currentNode;
        if(node.parentElement?.closest("script,style,svg,select"))continue;
        const match=node.nodeValue.match(/^(\s*)(\S(?:[\s\S]*?\S)?)(\s*)$/);
        if(match && Object.keys(messages.en).some(x=>x.toLowerCase()===match[2].toLowerCase()))captured.push({node,key:match[2],prefix:match[1],suffix:match[3]});
      }
      for(const node of [root,...root.querySelectorAll("[title],[placeholder],[aria-label]")]){
        for(const attr of ["title","placeholder","aria-label"]) {const key=node.getAttribute(attr);if(key&&own(messages.en,key))captured.push({node,key,attr});}
      }
    }
  }
  function apply() {
    locale=resolve();
    document.documentElement.lang=locale;
    document.documentElement.dir=locale==="ar"?"rtl":"ltr";
    for(const c of captured) if(c.node.isConnected){
      if(c.attr)c.node.setAttribute(c.attr,t(c.key));else c.node.nodeValue=c.prefix+t(c.key)+c.suffix;
    }
    for(const select of document.querySelectorAll("[data-locale-select]")){
      select.replaceChildren();
      const auto=document.createElement("option");auto.value="system";auto.textContent=t("System default");select.append(auto);
      for(const [key,name] of Object.entries(names)){const opt=document.createElement("option");opt.value=key;opt.textContent=name;select.append(opt);}
      select.value=preference;select.title=t("Language");select.setAttribute("aria-label",t("Language"));
    }
  }
  function set(value){if(value!=="system"&&!own(names,value))return;preference=value;try{localStorage.setItem("cat-language",value);}catch(_){}apply();}
  function error(value){const raw=String(value?.message||value);if(locale==="en")return raw;const translation=t(raw);return translation===raw?t("An operation failed.")+" ("+raw+")":translation;}
  return {t,number,date,capture,apply,set,error,normalize,get locale(){return locale;},get preference(){return preference;},locales:Object.keys(names)};
})();
