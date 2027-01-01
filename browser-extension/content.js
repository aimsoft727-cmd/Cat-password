// Registered only after site permission. Observe explicit native form submissions.
(()=>{if(globalThis.catPasswordCapture)return;globalThis.catPasswordCapture=true;
document.addEventListener("submit",e=>{
 if(!e.isTrusted||window.top!==window||location.protocol!=="https:"||!(e.target instanceof HTMLFormElement))return;
 const form=e.target;
 let action;const submitter=e.submitter;try{action=new URL(submitter?.hasAttribute("formaction")?submitter.formAction:form.action,location.href)}catch{return}
 const method=submitter?.hasAttribute("formmethod")?submitter.formMethod:form.method;if(method.toLowerCase()!=="post")return;
 if(action.origin!==location.origin)return;
 const pw=[...form.querySelectorAll('input[type=password]')].filter(x=>!x.disabled&&!x.readOnly&&x.getClientRects().length>0);
 if(pw.length!==1||pw[0].autocomplete==="one-time-code"||!pw[0].value||pw[0].value.length>65536)return;
 const inputs=[...form.querySelectorAll("input")].filter(x=>["text","email","tel"].includes(x.type)&&!x.disabled&&!x.readOnly&&x.getClientRects().length>0);
 const user=inputs.find(x=>x.autocomplete==="username")||(inputs.length===1?inputs[0]:null);
 if(!user||user.value.length>4096)return;
 chrome.runtime.sendMessage({action:"capture",origin:location.origin,username:user.value,password:pw[0].value}).catch(()=>{});
},true);
})();
