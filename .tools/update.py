"""The Update button in a real browser: update.py DIR touch|mouse PORT. Serves a copy of DIR and publishes a new build to it."""
import base64,functools,http.server,json,pathlib,shutil,subprocess,sys,tempfile,threading,time,urllib.request as u
SRC,TOUCH,PORT=sys.argv[1],sys.argv[2]=="touch",sys.argv[3]
D=pathlib.Path(tempfile.mkdtemp()); [shutil.copy(f,D) for f in pathlib.Path(SRC).iterdir() if f.is_file()]
class H(http.server.SimpleHTTPRequestHandler):
    def end_headers(self): self.send_header("Cache-Control","max-age=600"); super().end_headers()
    def log_message(self,*a): pass
srv=http.server.ThreadingHTTPServer(("127.0.0.1",0),functools.partial(H,directory=D)); threading.Thread(target=srv.serve_forever,daemon=True).start()
g=subprocess.Popen(["geckodriver","--port",PORT],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def rq(m,p,b=None):
    r=u.Request("http://127.0.0.1:"+PORT+p,method=m,data=None if b is None else json.dumps(b).encode(),headers={"Content-Type":"application/json"})
    return json.load(u.urlopen(r,timeout=30))["value"]
bad=0
def ok(n,c,x=""):
    global bad; bad+=not c; print("ok  " if c else "FAIL",n,x)
S=None
try:
    for _ in range(40):
        try: rq("GET","/status"); break
        except OSError: time.sleep(.25)
    n=1 if TOUCH else 6; prefs={"ui.primaryPointerCapabilities":n,"ui.allPointerCapabilities":n,"dom.w3c_touch_events.enabled":int(TOUCH)}
    size=["--width=500","--height=760"] if TOUCH else ["--width=1100","--height=800"]
    S="/session/"+rq("POST","/session",{"capabilities":{"alwaysMatch":{"moz:firefoxOptions":{"args":["-headless"]+size,"prefs":prefs}}}})["sessionId"]
    js=lambda s:rq("POST",S+"/execute/sync",{"script":s,"args":[]})
    shot=lambda n:open(f"shots/up_{sys.argv[2]}{n}.png","wb").write(base64.b64decode(rq("GET",S+"/screenshot")))
    def tap(sel,wait=.4):
        r=js(f"const r=document.querySelector('{sel}').getBoundingClientRect();return [Math.round(r.left+r.width/2),Math.round(r.top+r.height/2)]")
        rq("POST",S+"/actions",{"actions":[{"type":"pointer","id":"f","parameters":{"pointerType":"touch" if TOUCH else "mouse"},"actions":[{"type":"pointerMove","duration":0,"x":r[0],"y":r[1]},{"type":"pointerDown","button":0},{"type":"pause","duration":60},{"type":"pointerUp","button":0}]}]}); time.sleep(wait)
    def key(k): rq("POST",S+"/actions",{"actions":[{"type":"key","id":"k","actions":[{"type":"keyDown","value":k},{"type":"pause","duration":200},{"type":"keyUp","value":k}]}]}); time.sleep(.4)
    B="#opts .settings" if TOUCH else "#corner"
    text=lambda: js(f"return document.querySelector('{B}').textContent")
    count=0
    def publish():
        global count; count+=1; old=(D/"version.txt").read_text().strip(); new=f"testbuild{count}"
        (D/"shell.js").write_text((D/"shell.js").read_text().replace(old,new)); (D/"version.txt").write_text(new+"\n"); return new
    build=lambda: js("return document.documentElement.dataset.build")
    sv=lambda: js("return localStorage.getItem('lanternkin.save')")
    rq("POST",S+"/url",{"url":f"http://127.0.0.1:{srv.server_port}/"}); time.sleep(1.2)
    a="lanternkin 1\npos 0 11 8 1\nhome 1 7 7\ncoins 1234\nbag 2 0 0 0 3 0\nflags "+"0"*80+"1"+"0"*15+"\nparty 2,6,0,20,0,1.26\n"
    js("localStorage.setItem('lanternkin.save',"+json.dumps(a)+")"); rq("POST",S+"/refresh",{}); time.sleep(1.2)
    note=lambda: js("return document.querySelector('#note').textContent")
    risk=lambda: js("return dlg.open&&!document.querySelector('#risk').hidden")
    ok("quiet when current",text()=="Settings"); shot(0)
    js("window.mark=1"); tap(B); shot(1); tap("#update"); ok("says newest, no reload","newest" in note() and js("return window.mark")==1,note()); tap("#close")
    new=publish(); js("document.dispatchEvent(new Event('visibilitychange'))"); time.sleep(.5); ok("lights up when you come back",text()=="Update ready"); shot(2)
    tap(B); shot(3); tap("#update",1.5); ok("updates from the title",build()==new and text()=="Settings" and not js("return dlg.open")); ok("title keeps save",sv()==a)
    key("z"); time.sleep(1.5); s0=sv(); key("\ue012"); key("\ue012"); time.sleep(.4); new=publish(); tap(B); tap("#update",1.5)
    ok("updates while playing",build()==new); s1=sv(); ok("saved the spot first",s0.split("\n")[1]!=s1.split("\n")[1],s0.split("\n")[1]+" -> "+s1.split("\n")[1])
    js("localStorage.setItem('lanternkin.save','')"); rq("POST",S+"/refresh",{}); time.sleep(1.2); key("z"); time.sleep(1.2); js("localStorage.setItem('lanternkin.save',"+json.dumps(a)+")")
    old=build(); new=publish(); tap(B); tap("#update"); ok("warns when it can't save",risk() and build()==old); shot(4)
    tap("#wait"); ok("keep playing",not js("return dlg.open") and build()==old); tap(B); ok("menu opens on its first page",not risk()); tap("#update"); tap("#force",1.5); ok("update anyway keeps last save",build()==new and sv()==a)
    ok("no error",js("return document.querySelector('#msg').textContent")=="")
    ok("control switch only on touch",js("return getComputedStyle(document.querySelector('#mode')).display!='none'")==TOUCH)
    if TOUCH:
        for w,h in [(700,420),(667,375),(500,700),(500,760)]:
            rq("POST",S+"/window/rect",{"width":w,"height":h}); time.sleep(.5); js(f"document.querySelector('{B}').textContent='Update ready'")
            ok(f"button clear of the pad {w}x{h}",js(f"const b=q=>document.querySelector(q).getBoundingClientRect(),r=b('{B}');return r.top>=b('#pad').bottom&&r.bottom<=innerHeight"),js("return [innerWidth,innerHeight]")); shot(f"_{w}x{h}")
            tap(B); ok("  menu fits",js("const r=dlg.getBoundingClientRect();return r.top>=0&&r.bottom<=innerHeight&&dlg.scrollHeight<=dlg.clientHeight+1")); shot(f"_m{w}x{h}"); js("dlg.close()")
    tap(B); srv.shutdown(); srv.server_close(); tap("#update",.8); ok("offline is explained, no reload","reach" in note() and js("return dlg.open"),note())
finally:
    if S: rq("DELETE",S)
    g.terminate(); shutil.rmtree(D)
print("failures:",bad)
