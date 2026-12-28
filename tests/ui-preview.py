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
for r in records:r["has_totp"]=bool(r["totp"])
mock=r"""
(() => {
 let items = RECORDS, unlocked=true, lockCallback=null;
 window.__TAURI__={event:{listen:async(_,fn)=>{lockCallback=fn;return ()=>{};}}, core:{invoke:async(cmd,a={})=>{
  const i=()=>items.find(x=>x.id===a.id);
  if(cmd==='status')return {exists:true,unlocked,idle_seconds:300};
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
  if(['activity','copy_value','copy_generated','copy_totp'].includes(cmd))return;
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
    fresh_mock=mock.replace("let items = "+json.dumps(records)+", unlocked=true, lockCallback=null;",
                            "let items = [], unlocked=false, exists=false, lockCallback=null;")
    assert fresh_mock != mock
    fresh_mock=fresh_mock.replace("exists:true,unlocked", "exists,unlocked")
    fresh_mock=fresh_mock.replace("unlocked=true;return;", "exists=true;unlocked=true;return;",1)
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
    assert not errors, errors
    print("17-language UI switch and category/RTL/system-locale checks passed.")
    print("UI fixture passed: search, masked/revealed secret, TOTP, edit, create SSH, delete, security center, generator, backup, lock/unlock, theme.")
    browser.close()
