"""Browser-level fixture/test. No user credentials and no desktop IPC; test only."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import json, os

root=Path(__file__).resolve().parents[1]
records=[
    dict(id="1",title="Apple Account",username="alex@example.invalid",password="example-only-not-a-password",website="account.apple.com",notes="Personal account. Recovery information is stored separately.",category="Login",tags="personal, essential",public_key="",totp="",favorite=True,updated_at=1766667000),
    dict(id="2",title="Build server",username="deploy@dev.example.invalid",password="FAKE SSH KEY EXAMPLE",website="dev.example.invalid",notes="Development environment only.",category="SSH key",tags="work",public_key="ssh-ed25519 EXAMPLE",totp="",favorite=False,updated_at=1766667000),
    dict(id="3",title="Design notes",username="",password="",website="",notes="Example design research.",category="Secure note",tags="design",public_key="",totp="",favorite=False,updated_at=1766667000),
    dict(id="4",title="GitHub",username="alex-builds",password="illustrative-secret-123",website="github.com",notes="Development account.",category="Login",tags="work, design",public_key="",totp="EXAMPLE",favorite=True,updated_at=1766667000),
    dict(id="5",title="Home Wi-Fi",username="Home network",password="example-wifi-123",website="",notes="Guest access is separate.",category="Wi-Fi",tags="home",public_key="",totp="",favorite=False,updated_at=1766667000),
    dict(id="6",title="Studio API",username="studio-dev",password="fake-token-demo",website="api.example.invalid",notes="Development only.",category="API credential",tags="work",public_key="",totp="",favorite=False,updated_at=1766667000),
]
for r in records:
    r["has_totp"]=bool(r["totp"])
    if r["id"] in {"2","4","6"}: r["tags"]+=", team-qa"
mock=r"""
(() => {
 let items = RECORDS, unlocked=true, lockCallback=null, touchId=false;
 window.qaBrowser={enabled:false,pending:null,approved:null};
 window.__TAURI__={event:{listen:async(_,fn)=>{lockCallback=fn;return ()=>{};}}, core:{invoke:async(cmd,a={})=>{
  const i=()=>items.find(x=>x.id===a.id);
  if(cmd==='status')return {exists:true,unlocked,idle_seconds:300};
  if(cmd==='touch_id_status')return [true,touchId];
  if(cmd==='browser_status')return [true,window.qaBrowser.enabled,window.qaBrowser.pending?.id??null];
  if(cmd==='browser_setup'){window.qaBrowser.enabled=true;return;}
  if(cmd==='browser_disable'){window.qaBrowser.enabled=false;window.qaBrowser.pending=null;return;}
  if(cmd==='browser_review')return window.qaBrowser.pending;
  if(cmd==='browser_approve'){if(!unlocked||window.qaBrowser.pending?.id!==a.id)throw Error('Approval expired.');window.qaBrowser.approved=a;window.qaBrowser.pending=null;return;}
  if(cmd==='browser_decline'){if(window.qaBrowser.pending?.id===a.id)window.qaBrowser.pending=null;return;}

  if(cmd==='touch_id_enable'){if(!unlocked||a.password!=='example-only-fixture')throw Error('Wrong dummy passphrase');touchId=true;return;}
  if(cmd==='touch_id_disable'){if(!unlocked)throw Error('The vault is locked.');touchId=false;return;}
  if(cmd==='touch_id_unlock'){if(!touchId)throw Error('Touch ID is unavailable.');unlocked=true;return;}

  if(cmd==='unlock_vault'||cmd==='create_vault'){unlocked=true;return;}
  if(cmd==='lock_vault'){unlocked=false;return;}
  if(!unlocked)throw Error('The vault is locked.');
  if(cmd==='list_items')return items.map(({password,totp,public_key,notes,website,...x})=>x);
  if(cmd==='item_detail'){let {password,totp,...x}=i();return {...x,has_secret:!!password};}
  if(cmd==='edit_item')return {...i()};
  if(cmd==='reveal_secret')return i().password;
  if(cmd==='save_item'){const item={...a.item,id:a.item.id||String(Date.now()),has_totp:!!a.item.totp};items=items.filter(x=>x.id!==item.id);items.push(item);return item.id;}
  if(cmd==='delete_item'){items=items.filter(x=>x.id!==a.id);return;}
  if(cmd==='set_favorite'){i().favorite=a.value;return;}
  if(cmd==='generate')return 'ExampleFake!3GeneratedOnly';
  if(cmd==='totp')return {code:'123456',remaining:20};
  if(cmd==='security_report')return {count:items.length,weak:[items[0]],reused:[]};
  if(cmd==='backup_vault')return '/example/backup.cat';
  if(cmd==='copy_value'){window.qaLastCopy={field:a.field,value:i()[a.field]};return;}
  if(['activity','copy_generated','copy_totp'].includes(cmd))return;
  throw Error('Unimplemented mock command '+cmd);
 }}};
})();
""".replace("RECORDS",json.dumps(records))
with sync_playwright() as p:
    browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),args=["--no-sandbox"])
    page=browser.new_page(viewport={"width":1280,"height":820},device_scale_factor=1)
    errors=[]
    page.on("pageerror",lambda e: errors.append(str(e)))
    page.add_init_script(mock)
    page.goto((root/"ui/index.html").as_uri())
    page.locator("#detail h2").wait_for()
    assert page.locator("#detail h2").inner_text()=="Apple Account"
    page.wait_for_timeout(250)
    page.screenshot(path=str(root/"docs/ui-light.png"))
    page.get_by_role("button",name="Toggle appearance").click()
    page.wait_for_timeout(250)
    page.screenshot(path=str(root/"docs/ui-dark.png"))
    page.get_by_role("button",name="Toggle appearance").click()
    # Keep the filtered result set stable when comparing entries.
    # Browser panel UI, mocked native transport. Explicit save/update and fill
    # approval are separate from actual Chrome/macOS integration.
    page.get_by_role("button",name="Browser companion",exact=True).click()
    page.get_by_role("button",name="Enable companion",exact=True).click()
    page.locator("#overlay").wait_for(state="hidden")
    page.evaluate("qaBrowser.pending={id:1,action:'fill',origin:'https://example.test',username:'',candidates:[{id:'1',title:'Dummy account',username:'fake user'}]}")
    page.get_by_role("button",name="Review browser request",exact=True).click()
    assert page.locator(".browser-origin").inner_text()=="https://example.test"
    assert page.evaluate("qaBrowser.approved")==None
    page.get_by_role("button",name="Fill login",exact=True).click()
    page.locator("#overlay").wait_for(state="hidden")
    assert page.evaluate("qaBrowser.approved")=={"id":1,"selected":"1"}
    page.evaluate("qaBrowser.pending={id:2,action:'save',origin:'https://example.test',username:'fake user',candidates:[{id:'1',title:'Dummy account',username:'fake user'}]}")
    page.get_by_role("button",name="Review browser request",exact=True).click()
    page.get_by_role("button",name="Update login",exact=True).click()
    page.locator("#overlay").wait_for(state="hidden")
    assert page.evaluate("qaBrowser.approved")=={"id":2,"selected":"1"}
    page.evaluate("qaBrowser.pending={id:3,action:'save',origin:'https://example.test',username:'another fake',candidates:[]}")
    page.get_by_role("button",name="Review browser request",exact=True).click()
    page.get_by_role("button",name="Decline",exact=True).click()
    page.wait_for_function("qaBrowser.pending===null")
    assert page.evaluate("qaBrowser.approved")=={"id":2,"selected":"1"}
    page.locator("#search").fill("team-qa")
    page.locator(".item-row").first.focus()
    page.keyboard.press("ArrowDown")
    assert page.locator("#search").input_value()=="team-qa"
    assert page.locator(".item-row").count()==3
    page.keyboard.press("ArrowDown")
    assert page.evaluate("document.activeElement.getAttribute('aria-label')")=="Studio API"
    assert page.locator(".item-row").count()==3
    page.locator("#search").fill("ＧｉｔＨｕｂ")
    page.get_by_role("heading",name="GitHub",exact=True).wait_for()
    assert page.locator(".item-row").count()==1
    page.locator('[data-view="codes"]').click()
    assert page.locator("#list-title").inner_text()=="Verification codes"
    assert page.locator(".item-row").count()==1
    assert page.locator(".item-row").first.get_attribute("aria-label")=="GitHub"
    page.get_by_role("button",name="Copy verification code").click()
    page.wait_for_function("document.querySelector('#status-announcer').textContent.includes('Code copied')")
    assert page.locator("#status-announcer").inner_text().find("123456")==-1
    page.locator('[data-view="all"]').click()
    page.get_by_role("button",name="Build server",exact=True).click()
    page.get_by_role("button",name="Copy public key",exact=True).click()
    assert page.evaluate("qaLastCopy")=={"field":"public_key","value":"ssh-ed25519 EXAMPLE"}
    assert "FAKE SSH KEY EXAMPLE" not in page.locator("#secret-text").inner_text()
    assert page.get_by_role("button",name="Copy private key",exact=True).is_visible()
    page.locator("#search").fill("GitHub")
    page.get_by_role("heading",name="GitHub",exact=True).wait_for()
    page.locator("#reveal").click()
    assert page.locator("#secret-text").inner_text()=="illustrative-secret-123"
    page.locator("#reveal").click()
    assert "illustrative" not in page.locator("#secret-text").inner_text()
    assert page.get_by_text("123 456",exact=True).is_visible()
    assert page.locator(".otp-progress").is_visible()
    assert 0 <= int(page.locator(".otp-progress").get_attribute("value")) <= 30
    page.wait_for_timeout(200)
    page.screenshot(path=str(root/"docs/ui-authenticator.png"))
    page.get_by_role("button",name="Edit",exact=True).click()
    page.locator("#edit-title").fill("GitHub Dev")
    page.evaluate("""document.querySelector('#edit-title').dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',isComposing:true,bubbles:true,cancelable:true}))""")
    assert page.locator(".discard-warning").count()==0
    assert page.locator("#edit-title").input_value()=="GitHub Dev"
    page.get_by_role("button",name="Save changes").click()
    page.get_by_role("heading",name="GitHub Dev",exact=True).wait_for()
    page.locator("#search").fill("")
    page.locator("#new-item").click()
    page.locator("#edit-type").select_option("SSH key")
    assert page.locator("textarea#edit-secret").is_visible()
    page.locator("#edit-title").fill("QA demo key")
    page.locator("#edit-secret").fill("FAKE KEY ONLY")
    page.get_by_role("button",name="Create item").click()
    page.get_by_role("heading",name="QA demo key",exact=True).wait_for()
    page.get_by_role("button",name="Delete item").click()
    page.locator("#modal").get_by_role("button",name="Delete item").click()
    page.locator("#modal").wait_for(state="hidden")
    page.get_by_role("button",name="Security center").click()
    page.get_by_role("heading",name="Security center").wait_for()
    # UI state machine only; no Keychain or biometric prompt in this fixture.
    page.get_by_role("button",name="Enable Touch ID",exact=True).click()
    page.locator("#touch-id-master").fill("wrong-dummy")
    page.locator("#modal").get_by_role("button",name="Enable Touch ID",exact=True).click()
    page.locator(".form-error").get_by_text("Wrong dummy passphrase").wait_for()
    page.locator("#touch-id-master").fill("example-only-fixture")
    page.locator("#modal").get_by_role("button",name="Enable Touch ID",exact=True).click()
    page.get_by_role("button",name="Disable Touch ID",exact=True).wait_for()
    page.locator("#lock").click()
    page.get_by_role("button",name="Unlock with Touch ID",exact=True).wait_for()
    page.get_by_role("button",name="Unlock with Touch ID",exact=True).click()
    page.locator("#shell").wait_for(state="visible")
    page.get_by_role("button",name="Security center").click()
    page.get_by_role("button",name="Disable Touch ID",exact=True).click()
    page.get_by_role("button",name="Enable Touch ID",exact=True).wait_for()
    page.wait_for_timeout(3500)
    page.screenshot(path=str(root/"docs/ui-security.png"))
    page.get_by_role("button",name="Generator",exact=True).click()
    page.get_by_text("ExampleFake!3GeneratedOnly",exact=True).wait_for()
    page.get_by_role("button",name="Backups",exact=True).click()
    page.get_by_role("button",name="Create encrypted backup").click()
    page.get_by_text("Saved: /example/backup.cat",exact=True).wait_for()
    page.locator("#lock").click()
    page.get_by_role("heading",name="Welcome back.").wait_for()
    assert page.locator("#detail").inner_text()==""
    page.wait_for_timeout(250)
    page.screenshot(path=str(root/"docs/ui-lock.png"))
    page.locator("#master").fill("example-only")
    page.get_by_role("button",name="Unlock vault").click()
    page.locator("#shell").wait_for(state="visible")
    # Localized UI: all supported locales, stable vault IDs and literal user data.
    langs=page.evaluate("CatI18n.locales")
    assert len(langs)==17
    for locale in langs:
        page.locator("#app-locale").select_option(locale)
        assert page.locator("html").get_attribute("lang")==locale
        expected=page.evaluate("CAT_MESSAGES[CatI18n.locale]['All items']")
        page.wait_for_function("(expected) => document.querySelector('#list-title').textContent===expected",arg=expected)
        assert "Apple Account" in page.locator("#items").inner_text()
        if locale in ["zh-TW","ar"]:
            assert page.locator("html").get_attribute("dir")==("rtl" if locale=="ar" else "ltr")
            page.wait_for_timeout(250)
            page.screenshot(path=str(root/("docs/ui-"+locale+".png")))
        page.locator("#new-item").click()
        page.locator("#edit-type").wait_for()
        assert page.locator("#modal-title").inner_text()==page.evaluate("CAT_MESSAGES[CatI18n.locale]['New item']")
        assert page.locator("#edit-type option").first.get_attribute("value")=="Login"
        page.keyboard.press("Escape")
        page.locator("#modal").wait_for(state="hidden")
    page.locator("#app-locale").select_option("en")
    page.get_by_role("button",name="Security center").click()
    page.get_by_role("heading",name="Security center").wait_for()
    page.locator("#app-locale").select_option("zh-TW")
    page.get_by_role("heading",name="安全中心").wait_for()
    # OS locale matching and persistence are independent of content.
    assert page.evaluate("CatI18n.normalize('zh-HK')")== "zh-TW"
    assert page.evaluate("CatI18n.normalize('zh-Hans-SG')")== "zh-CN"
    assert page.evaluate("CatI18n.normalize('es-MX')")== "es"
    assert page.evaluate("CatI18n.normalize('pt-PT')")== "pt-BR"
    assert page.evaluate("CatI18n.normalize('ar-SA')")== "ar"
    assert page.evaluate("CatI18n.normalize('sv-SE')")==None
    # Refresh preserves the non-secret language preference; fallback remains English.
    page.reload()
    page.locator("#shell").wait_for(state="visible")
    assert page.locator("html").get_attribute("lang")=="zh-TW"
    assert page.locator("#app-locale").input_value()=="zh-TW"
    context=browser.new_context(locale="zh-HK",viewport={"width":1180,"height":780})
    os_page=context.new_page()
    os_page.add_init_script(mock)
    os_page.goto((root/"ui/index.html").as_uri())
    os_page.locator("#shell").wait_for(state="visible")
    assert os_page.locator("html").get_attribute("lang")=="zh-TW"
    context.close()
    compact=browser.new_context(locale="de-DE",viewport={"width":900,"height":620})
    cp=compact.new_page()
    cp.add_init_script(mock)
    cp.goto((root/"ui/index.html").as_uri())
    cp.locator("#shell").wait_for(state="visible")
    assert cp.locator("#lock").is_visible()
    assert cp.locator("#new-item").is_visible()
    assert cp.locator("#detail h2").is_visible()
    assert cp.evaluate("document.documentElement.scrollWidth <= window.innerWidth")
    compact.close()
    # Older WKWebView lacks Object.hasOwn (Safari before 15.4). Remove only
    # that API before startup, and exercise first-run creation in each locale.
    # This simulates one compatibility condition; it is not a native Mac test.
    fresh_mock=mock.replace("let items = "+json.dumps(records)+", unlocked=true, lockCallback=null, touchId=false;",
                            "let items = [], unlocked=false, exists=false, lockCallback=null, touchId=false;")
    assert fresh_mock != mock
    fresh_mock=fresh_mock.replace("exists:true,unlocked", "exists,unlocked")
    fresh_mock=fresh_mock.replace("if(cmd==='unlock_vault'||cmd==='create_vault'){unlocked=true;return;}", "if(cmd==='unlock_vault'||cmd==='create_vault'){exists=true;unlocked=true;return;}")
    for locale in langs:
        legacy=browser.new_context(locale=locale,viewport={"width":900,"height":620})
        lp=legacy.new_page()
        lp.on("pageerror",lambda e: errors.append(str(e)))
        lp.add_init_script("delete Object.hasOwn")
        lp.add_init_script(fresh_mock)
        lp.goto((root/"ui/index.html").as_uri())
        assert lp.evaluate("typeof Object.hasOwn")== "undefined"
        lp.locator("#confirm").wait_for(state="visible",timeout=5000)
        assert lp.locator("html").get_attribute("lang")==locale
        assert lp.locator("html").get_attribute("dir")==("rtl" if locale=="ar" else "ltr")
        assert lp.locator("#auth-title").inner_text()==lp.evaluate("CAT_MESSAGES[CatI18n.locale]['Create vault']")
        assert lp.locator("#search").get_attribute("placeholder")==lp.evaluate("CAT_MESSAGES[CatI18n.locale]['Search your vault…']")
        lp.locator("#master").fill("example-only-legacy")
        lp.locator("#confirm").fill("example-only-legacy")
        lp.locator("#auth-submit").click()
        lp.locator("#shell").wait_for(state="visible",timeout=5000)
        assert lp.locator("#list-title").inner_text()==lp.evaluate("CAT_MESSAGES[CatI18n.locale]['All items']")
        legacy.close()
    print("17-locale first-run compatibility passed without Object.hasOwn.")
    # Query normalization is only for matching; literal titles stay unchanged.
    multilingual=[]
    for i,name in enumerate(["測試銀行 ABC","カフェ","Café","İSTANBUL"]):
        item=dict(records[0]);item.update(id=str(70+i),title=name,username="",tags="",favorite=False,has_totp=False)
        multilingual.append(item)
    search_mock=mock.replace(json.dumps(records),json.dumps(multilingual))
    search_context=browser.new_context(locale="zh-TW",viewport={"width":900,"height":620})
    sp=search_context.new_page();sp.on("pageerror",lambda e:errors.append(str(e)))
    sp.add_init_script(search_mock);sp.goto((root/"ui/index.html").as_uri())
    sp.locator("#shell").wait_for(state="visible")
    for locale,query,title in [("zh-TW","ＡＢＣ","測試銀行 ABC"),("ja","ｶﾌｪ","カフェ"),("fr","Cafe\u0301","Café"),("tr","istanbul","İSTANBUL")]:
        sp.locator("#app-locale").select_option(locale)
        sp.locator("#search").fill(query)
        sp.get_by_role("heading",name=title,exact=True).wait_for()
        assert sp.locator(".item-row").count()==1
        assert sp.locator(".item-row").first.get_attribute("aria-label")==title
    sp.set_viewport_size({"width":390,"height":844})
    sp.locator("#search").fill("istanbul")
    sp.locator(".item-row").first.click()
    sp.locator(".compact-back").click()
    assert sp.locator("#search").input_value()=="istanbul"
    assert sp.locator(".item-row").count()==1
    search_context.close()
    assert not errors, errors
    print("17-language UI switch and category/RTL/system-locale checks passed.")
    print("UI fixture passed: search, masked/revealed secret, TOTP, edit, create SSH, delete, security center, generator, backup, lock/unlock, theme.")
    browser.close()
