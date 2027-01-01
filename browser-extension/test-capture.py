"""Chromium DOM fixture for same-origin, user-submitted save suggestions. No network."""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright
source=Path(__file__).with_name("content.js").read_text()
html='<form method="post" action="/login"><input autocomplete="username" name="user"><input type="password" name="password"><button>Sign in</button></form>'
with sync_playwright() as p:
    browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),args=["--no-sandbox"])
    page=browser.new_page()
    # All navigation intercepted; credentials are fictional. Prevent navigation after capture.
    page.route("**/*",lambda route: route.fulfill(status=200,content_type="text/html",body=html))
    page.add_init_script("window.__capture=[]; window.chrome={runtime:{sendMessage:async m=>window.__capture.push(m)}};")
    page.add_init_script(source)
    page.goto("https://example.test/login")
    page.evaluate("document.addEventListener('submit',e=>e.preventDefault())")
    page.locator("[name=user]").fill("fake account");page.locator("[name=password]").fill("dummy password")
    page.locator("button").click()
    assert page.evaluate("window.__capture") == [dict(action="capture",origin="https://example.test",username="fake account",password="dummy password")]
    page.evaluate("window.__capture=[];document.querySelector('form').action='https://another.test/login'")
    page.locator("button").click()
    assert not page.evaluate("window.__capture")
    page.evaluate("document.querySelector('form').action='/login';document.querySelector('button').setAttribute('formaction','https://another.test/login')")
    page.locator("button").click()
    assert not page.evaluate("window.__capture")
    page.evaluate("document.querySelector('button').removeAttribute('formaction');document.querySelector('form').dispatchEvent(new Event('submit',{bubbles:true,cancelable:true}))")
    assert not page.evaluate("window.__capture")
    page.evaluate("document.querySelector('form').append(Object.assign(document.createElement('input'),{type:'password',value:'dummy second'}))")
    page.locator("button").click()
    assert not page.evaluate("window.__capture")
    print("Pass: trusted submit, exact form origin, synthetic-submit rejection, ambiguous-password rejection")
    browser.close()
