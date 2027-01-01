#!/usr/bin/env python3
"""Real renderer + real Rust core over test-only stdio, isolated dummy data.

Build: cargo build --locked -p cat-vault --example qa_bridge
Run: QA_BRIDGE=target/debug/examples/qa_bridge CHROMIUM_PATH=/path/to/chromium python3 tests/qa-journey.py
Desktop IPC, native clipboard, Mac signing and native WebKit are not covered.
"""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import json, os, re, subprocess, tempfile

ROOT = Path(__file__).resolve().parents[1]
BRIDGE = os.environ.get("QA_BRIDGE", str(ROOT/"target/debug/examples/qa_bridge"))
OUT = Path(os.environ.get("QA_SCREENSHOTS", tempfile.mkdtemp(prefix="cat-qa-")))
OUT.mkdir(parents=True,exist_ok=True)
PASS = "only fictional QA vault passphrase"
SEED = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"  # RFC 6238 public test vector
FAKE = "QA-dummy-secret-not-real"
proc = subprocess.Popen([BRIDGE], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
trace = []
def bridge(cmd, args):
    trace.append(cmd)
    proc.stdin.write(json.dumps({"cmd":cmd,"args":args})+"\n")
    proc.stdin.flush()
    result = proc.stdout.readline()
    assert result, "bridge exited"
    return json.loads(result)

INIT = """(() => {
 let onLock;
 window.qaDelayTotp = 0;
 window.__TAURI__ = {core:{invoke:async(cmd,args={})=>{
   const response = await window.qaInvoke(cmd,args);
   if(cmd==='totp' && window.qaDelayTotp) await new Promise(r=>setTimeout(r,window.qaDelayTotp));
   if(response.error) throw Error(response.error);
   return response.ok;
 }},event:{listen:async(name,fn)=>{onLock=fn;return ()=>{};}}};
 window.qaFireLock=()=>onLock?.();
})();"""

def install(page):
    page.expose_function("qaInvoke", bridge)
    page.add_init_script(INIT)
    page.goto((ROOT/"ui/index.html").as_uri())
def shot(page,name): page.screenshot(path=str(OUT/(name+".png")))
def filled(page, selector, value): page.locator(selector).fill(value)
def click(page, name): page.get_by_role("button",name=name,exact=True).click()
def title(page, name): expect(page.locator("#detail h2").first).to_have_text(name)
def no_overflow(page):
    assert page.evaluate("document.documentElement.scrollWidth <= window.innerWidth"), "horizontal page clipping"
    assert page.evaluate("""() => [...document.querySelectorAll('#detail,.items-pane,.modal,.auth-card')].filter(e=>e.getBoundingClientRect().width>0).every(e=>e.scrollWidth<=e.clientWidth+2)"""), "horizontal panel clipping"
def make(page, category, name, secret=FAKE, totp=None, public=None, notes="Dummy notes"):
    page.locator("#new-item").click()
    page.locator("#edit-type").select_option(category)
    filled(page,"#edit-title",name)
    filled(page,"#edit-user","qa@example.invalid")
    filled(page,"#edit-secret",secret)
    filled(page,"#edit-website","example.invalid")
    if totp: filled(page,"#edit-totp",totp)
    if public: filled(page,"#edit-public",public)
    filled(page,"#edit-tags","QA, test")
    filled(page,"#edit-notes",notes)
    click(page,"Create item")
    expect(page.locator("#overlay")).to_be_hidden(timeout=10000)
    title(page,name)

try:
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),args=["--no-sandbox"])
        ctx = browser.new_context(locale="en-US",viewport={"width":1180,"height":780})
        page = ctx.new_page()
        errors=[]
        page.on("pageerror",lambda e: errors.append(str(e)))
        install(page)
        expect(page.locator("#auth-title")).to_have_text("Create vault")
        shot(page,"01-first-run")
        filled(page,"#master","short")
        filled(page,"#confirm","short")
        click(page,"Create vault")
        expect(page.locator("#auth-message")).to_contain_text("12 characters")
        filled(page,"#master",PASS)
        filled(page,"#confirm",PASS+"x")
        click(page,"Create vault")
        expect(page.locator("#auth-message")).to_contain_text("do not match")
        page.locator("#master-toggle").click()
        expect(page.locator("#master")).to_have_attribute("type","text")
        page.locator("#master-toggle").click()
        filled(page,"#confirm",PASS)
        click(page,"Create vault")
        expect(page.locator("#shell")).to_be_visible(timeout=15000)
        expect(page.locator("#items")).to_contain_text("first item")
        shot(page,"02-empty-vault")
        make(page,"Login","QA Login",totp=SEED,notes="Dummy login notes")
        expect(page.locator(".code-value")).to_have_text(re.compile(r"^\d{3} \d{3}$"))
        expect(page.locator("#secret-text")).not_to_contain_text(FAKE)
        click(page,"Reveal secret")
        expect(page.locator("#secret-text")).to_have_text(FAKE)
        click(page,"Copy secret")
        expect(page.locator("#toast")).to_contain_text("Copied")
        page.keyboard.press("Escape")
        expect(page.locator("#secret-text")).not_to_contain_text(FAKE)
        click(page,"Copy verification code")
        expect(page.locator("#toast")).to_contain_text("Code copied")
        shot(page,"03-authenticator")
        # Real core-derived TOTP presence, dedicated codes filter, and lock-safe copy.
        page.locator('[data-view="codes"]').click()
        expect(page.locator("#list-title")).to_have_text("Verification codes")
        expect(page.locator(".item-row")).to_have_count(1)
        title(page,"QA Login")
        click(page,"Copy verification code")
        expect(page.locator("#status-announcer")).to_contain_text("Code copied")
        page.locator('[data-view="all"]').click()
        # Search and save a title that no longer matches the old query.
        filled(page,"#search","QA Login")
        click(page,"Edit")
        filled(page,"#edit-title","Renamed Login")
        click(page,"Save changes")
        title(page,"Renamed Login")
        expect(page.locator("#search")).to_have_value("")
        # Cancel accidental dismissal without losing edits; discard on explicit action.
        click(page,"Edit")
        filled(page,"#edit-title","Unsaved draft")
        page.keyboard.press("Escape")
        expect(page.locator(".discard-warning")).to_be_visible()
        click(page,"Keep editing")
        expect(page.locator("#edit-title")).to_have_value("Unsaved draft")
        page.keyboard.press("Control+k")
        assert page.evaluate("document.querySelector('#modal').contains(document.activeElement)")
        page.keyboard.press("Escape")
        click(page,"Discard")
        expect(page.locator("#overlay")).to_be_hidden()
        title(page,"Renamed Login")
        # Invalid TOTP is validated by Rust, retains input for correction.
        click(page,"Edit")
        filled(page,"#edit-totp","invalid!")
        click(page,"Save changes")
        expect(page.locator(".form-error")).to_contain_text("TOTP")
        expect(page.locator("#edit-totp")).to_have_value("invalid!")
        filled(page,"#edit-totp",SEED)
        click(page,"Save changes")
        title(page,"Renamed Login")
        click(page,"Add to favorites")
        page.locator('[data-view="favorites"]').click()
        title(page,"Renamed Login")
        click(page,"Remove from favorites")
        expect(page.locator("#detail")).to_contain_text("No items in this section")
        page.locator('[data-view="all"]').click()
        for cat,name in [("API credential","API QA"),("SSH key","SSH QA"),("Secure note","Note QA"),("Credit card","Card QA"),("Identity","Identity QA"),("Wi-Fi","Wi-Fi QA"),("Software license","License QA"),("Other","Other QA")]:
            make(page,cat,name,public="ssh-ed25519 FAKE QA" if cat=="SSH key" else None)
        expect(page.locator("#all-count")).to_have_text("9")
        page.get_by_role("button",name="SSH QA",exact=True).click()
        click(page,"Copy public key")
        expect(page.locator("#toast")).to_contain_text("Copied")
        expect(page.locator("#secret-text")).not_to_contain_text(FAKE)
        expect(page.get_by_role("button",name="Copy private key",exact=True)).to_be_visible()
        # Query none and recovery. Sort honors the label.
        filled(page,"#search","not-present")
        expect(page.locator("#detail")).to_contain_text("No matching items.")
        page.locator("#clear-search").click()
        expect(page.locator("#item-count")).to_have_text("9 ITEMS")
        first=page.locator(".item-row").first.get_attribute("aria-label")
        page.locator("#sort-name").click()
        page.locator(".item-row").first.focus()
        page.keyboard.press("ArrowDown")
        expect(page.locator(".item-row").nth(1)).to_be_focused()
        expect(page.locator(".item-row").nth(1)).to_have_attribute("aria-current","true")
        assert page.locator(".item-row").first.get_attribute("aria-label") != first
        # Rapid navigation while TOTP is still resolving must never append previous notes.
        page.evaluate("window.qaDelayTotp=700")
        page.get_by_role("button",name="Renamed Login",exact=True).click()
        page.get_by_role("button",name="SSH QA",exact=True).click()
        page.wait_for_timeout(900)
        title(page,"SSH QA")
        expect(page.locator("#detail")).not_to_contain_text("Dummy login notes")
        assert page.locator(".note-sheet").count()==1
        # Lock during delayed OTP, confirm sensitive DOM removed and no late render.
        page.get_by_role("button",name="Renamed Login",exact=True).click()
        page.locator("#lock").click()
        expect(page.locator("#auth-title")).to_have_text("Welcome back.")
        page.wait_for_timeout(900)
        assert page.locator("#detail").inner_text()==""
        assert page.locator("#items").inner_text()==""
        filled(page,"#master","wrong-dummy")
        click(page,"Unlock vault")
        expect(page.locator("#auth-message")).not_to_have_text("Unlocking securely…",timeout=15000)
        expect(page.locator("#auth")).to_be_visible()
        filled(page,"#master",PASS)
        click(page,"Unlock vault")
        expect(page.locator("#shell")).to_be_visible(timeout=15000)
        expect(page.locator("#all-count")).to_have_text("9")
        page.evaluate("window.qaDelayTotp=0")
        click(page,"Security center")
        title(page,"Security center")
        click(page,"Generator")
        output=page.locator(".generator-output")
        expect(output).to_have_text(re.compile(r"^.{24}$"))
        page.locator("input[type=range]").fill("64")
        expect(output).to_have_text(re.compile(r"^.{64}$"))
        page.locator("input[type=checkbox]").uncheck()
        expect(output).to_have_text(re.compile(r"^[A-Za-z0-9]{64}$"))
        click(page,"Copy password")
        click(page,"Backups")
        click(page,"Create encrypted backup")
        expect(page.get_by_text(re.compile(r"Saved: .*\.cat"))).to_be_visible()
        backup=Path(page.get_by_text(re.compile(r"Saved: .*\.cat")).inner_text().split("Saved: ",1)[1])
        assert backup.is_file()
        raw=backup.read_bytes()
        for value in [PASS,FAKE,SEED,"Renamed Login","qa@example.invalid"]:
            assert value.encode() not in raw
        page.get_by_role("button",name="Other QA",exact=True).click()
        click(page,"Delete item")
        click(page,"Cancel")
        title(page,"Other QA")
        click(page,"Delete item")
        page.locator("#modal").get_by_role("button",name="Delete item",exact=True).click()
        expect(page.locator("#overlay")).to_be_hidden()
        expect(page.locator("#all-count")).to_have_text("8")
        # Native lock-event analogue while an edit form is open.
        page.get_by_role("button",name="SSH QA",exact=True).click()
        click(page,"Edit")
        filled(page,"#edit-title","Draft should be erased")
        assert "ok" in bridge("lock_vault",{})
        page.evaluate("window.qaFireLock()")
        expect(page.locator("#auth")).to_be_visible()
        assert page.locator("#modal").inner_text()==""
        assert page.locator("#detail").inner_text()==""
        filled(page,"#master",PASS)
        click(page,"Unlock vault")
        expect(page.locator("#shell")).to_be_visible(timeout=15000)
        # No viewport collapse, across 6 window/physical-device approximations.
        for w,h,scale,touch,scheme in [(2560,1440,1,False,"light"),(1440,900,2,False,"dark"),(900,620,1,False,"light"),(768,1024,2,True,"dark"),(390,844,3,True,"light"),(320,568,2,True,"dark")]:
            device=browser.new_context(viewport={"width":w,"height":h},device_scale_factor=scale,has_touch=touch,is_mobile=touch,color_scheme=scheme,locale="en-US",reduced_motion="reduce" if touch else "no-preference")
            p=device.new_page()
            p.on("pageerror",lambda e: errors.append(str(e)))
            install(p)
            expect(p.locator("#shell")).to_be_visible()
            no_overflow(p)
            if w<=860:
                p.locator("#nav-toggle").click()
                expect(p.locator("#sidebar")).to_be_visible()
                p.locator("#nav-close").click()
            p.get_by_role("button",name="Renamed Login",exact=True).click()
            title(p,"Renamed Login")
            no_overflow(p)
            shot(p,f"device-{w}x{h}-{scheme}")
            if w<=640:
                click(p,"Back to items")
                expect(p.locator("#items")).to_be_visible()
            p.locator("#new-item").click()
            expect(p.locator("#edit-title")).to_be_visible()
            no_overflow(p)
            p.keyboard.press("Escape")
            expect(p.locator("#overlay")).to_be_hidden()
            device.close()
        # Long, multilingual fields and 150% text/UI zoom; no real credentials.
        stress=browser.new_context(viewport={"width":900,"height":620},locale="de-DE")
        p=stress.new_page(); p.on("pageerror",lambda e: errors.append(str(e))); install(p)
        expect(p.locator("#shell")).to_be_visible()
        p.locator("#app-locale").select_option("en")
        long_title="測試 العربية long credential " + "X"*90
        make(p,"Secure note",long_title,secret="",notes="LongNote-"+"測試"*125+"\n"+"A"*400)
        assert p.locator("#secret-text").count()==0
        no_overflow(p)
        p.locator("#app-locale").select_option("ar")
        expect(p.locator("html")).to_have_attribute("dir","rtl")
        no_overflow(p)
        shot(p,"rtl-long-text")
        p.locator("#app-locale").select_option("en")
        p.evaluate("document.documentElement.style.zoom='1.5'")
        # Layout adapts to the equivalent narrower CSS viewport.
        p.set_viewport_size({"width":600,"height":700})
        no_overflow(p)
        stress.close()
        assert not errors,errors
        ctx.close()
        browser.close()
        print("PASS: first-run validation, real encrypted vault CRUD for nine types, search, sort, edit recovery, favorites, TOTP validation/copy, delayed navigation/lock race, incorrect unlock, generator, encrypted backup, deletion, simulated auto-lock; six device sizes (DPR, touch, light/dark, reduced motion).")
        print("Screenshots:",OUT)
finally:
    proc.stdin.close()
    proc.wait(timeout=10)
