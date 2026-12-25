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
  if(cmd==='item_detail'){let {password,totp,...x}=i();return x;}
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
    assert not errors, errors
    print("UI fixture passed: search, masked/revealed secret, TOTP, edit, create SSH, delete, security center, generator, backup, lock/unlock, theme.")
    browser.close()
