// Opt-in desktop review for the experimental Chrome companion. No secret
// enters this renderer. The native backend binds each approval to one request.
(() => {
  let activeId=null, polling=false;
  const panel=el("div","browser-panel");
  const launch=button("Browser companion","secondary","shield",()=>action(reviewOrSetup));
  launch.hidden=true;panel.hidden=true;panel.append(launch);
  document.querySelector(".sidebar-bottom").prepend(panel);

  document.addEventListener("cat-modal-closed",()=>{
    if(activeId!==null){const id=activeId;activeId=null;void invoke("browser_decline",{id}).catch(()=>{});}
  });
  async function reviewOrSetup(){
    if(locked||!$("overlay").hidden)return;
    const [available,enabled,pending]=await invoke("browser_status");
    if(!available||locked||!$("overlay").hidden)return;
    if(pending!==null){
      const review=await invoke("browser_review");
      if(!review||review.id!==pending||locked||!$("overlay").hidden)return;
      const m=openModal("Browser approval");
      activeId=review.id;
      m.append(el("p","tool-desc",t("Approve only a request you initiated. Check the exact site.")));
      const site=el("p","browser-origin",review.origin);site.dir="ltr";m.append(site);
      const error=el("p","form-error");error.setAttribute("role","alert");
      const controls=el("div","browser-choices");
      const approve=async selected=>{
        if(activeId!==review.id||locked||modalSaving)return;
        modalSaving=true;controls.querySelectorAll("button").forEach(b=>b.disabled=true);
        try{
          await invoke("browser_approve",{id:review.id,selected});
          if(locked||activeId!==review.id)return;
          activeId=null;closeModal(true);await reload();await renderView();
          toast("Browser request approved.");
        }catch(e){
          if(activeId===review.id&&!locked){error.textContent=I.error(e);modalSaving=false;controls.querySelectorAll("button").forEach(b=>b.disabled=false);}
        }
      };
      if(review.action==="fill"){
        if(!review.candidates.length)controls.append(el("p","",t("No matching login.")));
        for(const c of review.candidates){
          const row=el("div","browser-choice");const meta=el("div","");meta.append(el("strong","",c.title),el("small","",c.username));
          row.append(meta,button("Fill login","primary",null,()=>approve(c.id)));controls.append(row);
        }
      }else{
        controls.append(el("p","",t("Account")+": "+review.username),el("p","form-hint",t("Confirm saving only after you know sign-in succeeded.")));
        if(review.candidates.length){
          for(const c of review.candidates){
            const row=el("div","browser-choice");const meta=el("div","");meta.append(el("strong","",c.title),el("small","",c.username));
            row.append(meta,button("Update login","primary",null,()=>approve(c.id)));controls.append(row);
          }
        }else controls.append(button("Save new login","primary",null,()=>approve(null)));
      }
      m.append(controls,error);
      const decline=button("Decline","secondary",null,()=>closeModal(true));m.append(decline);decline.focus();
    }else{
      const m=openModal("Browser companion");
      m.append(el("p","tool-desc",t("Use the Chrome companion only with test data. Each save or fill requires approval here.")));
      m.append(el("p","form-hint",t("Install the companion from the release and load it in Chrome. The bridge is disabled when the app quits.")));
      const controls=el("div","modal-actions");
      controls.append(button("Cancel","secondary",null,()=>closeModal()),button(enabled?"Disable companion":"Enable companion",enabled?"secondary":"primary","shield",()=>action(async()=>{
        if(enabled)await invoke("browser_disable");else await invoke("browser_setup");
        if(!locked){closeModal(true);toast(enabled?"Browser companion disabled.":"Browser companion enabled.");}
      })));
      m.append(controls);controls.querySelector("button").focus();
    }
  }
  async function tick(){
    if(polling)return;polling=true;
    try{
      if(locked){launch.hidden=true;panel.hidden=true;return;}
      const [available,enabled,pending]=await invoke("browser_status");
      if(locked)return;
      launch.hidden=!available;panel.hidden=!available;
      launch.textContent=t(pending!==null?"Review browser request":"Browser companion");
      launch.classList.toggle("primary",pending!==null);
      launch.setAttribute("aria-label",launch.textContent);
      if(activeId!==null&&activeId!==pending&&!modalSaving)closeModal(true);
    }catch(_){launch.hidden=true;panel.hidden=true;}finally{polling=false;}
  }
  void tick();setInterval(tick,1000);
})();
