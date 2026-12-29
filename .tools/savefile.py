"""Save export/import in a real browser: savefile.py URL touch|mouse PORT"""
import json,subprocess,time,urllib.request as u,base64,sys,os,glob,tempfile
MODE,PORT=sys.argv[2],sys.argv[3]
g=subprocess.Popen(["geckodriver","--port",PORT],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def rq(m,p,b=None):
    r=u.Request("http://127.0.0.1:"+PORT+p,method=m,data=None if b is None else json.dumps(b).encode(),headers={"Content-Type":"application/json"})
    try: return json.load(u.urlopen(r,timeout=30))["value"]
    except u.HTTPError as e: print(e.read()[:400]); raise
os.makedirs("shots/dl",exist_ok=True); dl=tempfile.mkdtemp(dir=os.path.abspath("shots/dl")); K="element-6066-11e4-a52e-4f735466cecf"
bad=0
def ok(n,c,x=""):
    global bad; bad+=not c; print("ok  " if c else "FAIL",n,x)
def run(touch,part,extra={}):
    prefs={"browser.download.folderList":2,"browser.download.dir":dl,"browser.download.useDownloadDir":True}
    if touch: prefs.update({"dom.w3c_touch_events.enabled":1,"ui.primaryPointerCapabilities":1,"ui.allPointerCapabilities":1})
    else: prefs.update({"ui.primaryPointerCapabilities":6,"ui.allPointerCapabilities":6})
    prefs.update(extra)
    size=["--width=500","--height=760"] if touch else ["--width=1100","--height=800"]
    sid=rq("POST","/session",{"capabilities":{"alwaysMatch":{"moz:firefoxOptions":{"args":["-headless"]+size,"prefs":prefs}}}})["sessionId"]; S="/session/"+sid
    try:
        js=lambda s:rq("POST",S+"/execute/sync",{"script":s,"args":[]})
        pg=lambda s:js("return window.eval("+json.dumps("(()=>{"+s+"})()")+")") # sees the page's own variables
        tag="t" if touch else "d"
        shot=lambda n: open(f"shots/sf_{tag}{n}.png","wb").write(base64.b64decode(rq("GET",S+"/screenshot")))
        def tap(sel):
            r=js(f"const r=document.querySelector('{sel}').getBoundingClientRect();return [Math.round(r.left+r.width/2),Math.round(r.top+r.height/2)]")
            rq("POST",S+"/actions",{"actions":[{"type":"pointer","id":"f","parameters":{"pointerType":"touch" if touch else "mouse"},"actions":[{"type":"pointerMove","duration":0,"x":r[0],"y":r[1]},{"type":"pointerDown","button":0},{"type":"pause","duration":60},{"type":"pointerUp","button":0}]}]}); time.sleep(.3)
        def pick(name,data):
            p=os.path.join(dl,name); open(p,"wb").write(data)
            js("document.querySelector('#pick').value='';document.querySelector('#pick').hidden=false")
            e=rq("POST",S+"/element",{"using":"css selector","value":"#pick"})[K]
            rq("POST",S+f"/element/{e}/value",{"text":p}); js("document.querySelector('#pick').hidden=true"); time.sleep(.4)
        sv=lambda: js("return localStorage.getItem('lanternkin.save')")
        note=lambda: js("return document.querySelector('#note').textContent")
        op="#opts .settings" if touch else "#corner"
        def key(k): rq("POST",S+"/actions",{"actions":[{"type":"key","id":"k","actions":[{"type":"keyDown","value":k},{"type":"pause","duration":90},{"type":"keyUp","value":k},{"type":"pause","duration":60}]}]})
        def size(w,h): rq("POST",S+"/window/rect",{"width":w,"height":h}); time.sleep(.5)
        fits=lambda: js("const r=dlg.getBoundingClientRect();return r.top>=0&&r.left>=0&&r.right<=innerWidth&&r.bottom<=innerHeight&&dlg.scrollHeight<=dlg.clientHeight+1&&dlg.scrollWidth<=dlg.clientWidth+1")
        load=lambda: (rq("POST",S+"/refresh",{}),time.sleep(1.2))
        def menu_save():
            key("\ue006"); [key("\ue013") for _ in range(3)]; key("z"); time.sleep(.3)
        a="lanternkin 1\npos 0 11 8 1\nhome 1 7 7\ncoins 1234\nbag 2 0 0 0 3 0\nflags "+"0"*80+"1"+"0"*15+"\nfriend 101\nparty 2,6,0,20,0,1.26\n"
        old=lambda n="": js(f"return localStorage.getItem('lanternkin.save.old{n}')")
        if part=="blocked":
            rq("POST",S+"/url",{"url":sys.argv[1]}); time.sleep(1.2); shot("b0"); ok("blocked: starts anyway",pg("return !!wasm&&document.querySelector('#msg').textContent===''"))
            key("z"); time.sleep(1.2); [key("z") for _ in range(12)]; menu_save(); time.sleep(1.2); shot("b1")
            ok("blocked: failure noticed",pg("return unsaved.startsWith('lanternkin 1')"))
            tap(op:="#opts .settings" if touch else "#corner"); shot("b2"); ok("blocked: said in settings","failed" in pg("return document.querySelector('#have').textContent"),pg("return document.querySelector('#have').textContent"))
            was=set(os.listdir(dl)); tap("#export"); time.sleep(1); new=set(os.listdir(dl))-was
            ok("blocked: progress can still be exported",len(new)==1 and open(os.path.join(dl,new.pop())).read()==pg("return unsaved")); return
        if part=="trouble":
            op="#opts .settings" if touch else "#corner"
            rq("POST",S+"/url",{"url":sys.argv[1]}); time.sleep(1)
            # a damaged save: said on the title, kept, exportable, never overwritten
            hurt=a[:-9]; pg("localStorage.setItem('lanternkin.save',"+json.dumps(hurt)+")"); load(); load(); shot("x0")
            ok("damaged: copied once, original untouched",old()==hurt and old(".2") is None and pg("return localStorage.getItem('lanternkin.save')")==hurt)
            key("z"); time.sleep(1.2); [key("z") for _ in range(14)]; time.sleep(.5); menu_save(); shot("x1")
            sv=pg("return localStorage.getItem('lanternkin.save')"); ok("damaged: new game saves, copy stays",sv!=hurt and "coins 200" in sv and old()==hurt)
            tap(op); shot("x2"); was=set(os.listdir(dl)); tap("#oldsave"); time.sleep(1); new=set(os.listdir(dl))-was
            ok("damaged: copy exports",len(new)==1 and open(os.path.join(dl,new.pop())).read()==hurt); tap("#close")
            pg("localStorage.setItem('lanternkin.save','other junk')"); load(); ok("damaged: a second one gets its own key",old()==hurt and old(".2")=="other junk")
            tap(op); t1=pg("return document.querySelector('#oldsave').textContent"); ok("damaged: both are offered","1 of 2" in t1,t1); tap("#close")
            # full storage: say so once, keep the old save, recover
            pg("localStorage.setItem('lanternkin.save',"+json.dumps(a)+")"); load()
            pg("let n=1<<22;while(n){try{localStorage.setItem('fill'+n+Math.random(),'x'.repeat(n))}catch{n>>=1}}")
            key("z"); time.sleep(2); shot("x3")
            ok("full: old save kept",pg("return localStorage.getItem('lanternkin.save')")==a and pg("return why(failed)")=="Browser storage is full.")
            [key("z") for _ in range(5)]; time.sleep(.3); shot("x4"); tap(op); tap("#update"); ok("full: no silent update loss",pg("return document.querySelector('#main').hidden===false&&!!unsaved")); tap("#close")
            pg("for(const k of Object.keys(localStorage))if(k.startsWith('fill'))localStorage.removeItem(k)"); menu_save(); shot("x5")
            ok("full: works again after making room",pg("return localStorage.getItem('lanternkin.save')")!=a and pg("return unsaved")=="")
            # the controls list
            pg("const p={buttons:Array.from({length:17},()=>({pressed:false})),axes:[0,0]};window.pad=p;navigator.getGamepads=()=>[p]")
            names=lambda: pg("return [...document.querySelectorAll('#lists dd')].map(e=>e.textContent)")
            tap(op); tap("#controls"); t=" ".join(names()); ok("controls: every key and pad button is named",pg("return [...KEYS,...PADS].every(r=>document.querySelector('#lists').textContent.includes(r[2]))"),t)
            for w,h in ([(500,760),(500,640),(700,420),(667,375)] if touch else [(1100,800),(700,460)]):
                size(w,h); ok(f"whole picture on screen {w}x{h}",js("const r=document.querySelector('canvas').getBoundingClientRect();return r.top>=0&&r.left>=0&&r.right<=innerWidth+1&&r.bottom<=innerHeight+1")); ok(f"controls fit {w}x{h}",fits(),pg("return [innerWidth,innerHeight]")); shot(f"c{w}x{h}")
                tap("#back"); ok(f"settings fit {w}x{h}",fits()); shot(f"s{w}x{h}"); tap("#controls")
            pg("dlg.close();pad.buttons[13].pressed=true"); time.sleep(.2); ok("pad buttons read",pg("return pads()")==2); pg("pad.buttons[13].pressed=false;pad.axes=[-1,0]"); ok("stick reads",pg("return pads()")==4)
            pg("navigator.getGamepads=()=>[];typed=false"); tap(op); ok("list only where it is needed",pg("return document.querySelector('#controls').hidden")==touch)
            ok("trouble: no page error",pg("return document.querySelector('#msg').textContent")==""); return
        rq("POST",S+"/url",{"url":sys.argv[1]}); time.sleep(1.2); shot(0)
        tap(op); ok("opens",js("return dlg.open")); ok("export off with no save",js("return document.querySelector('#export').disabled"))
        tap("#close"); ok("closes",not js("return dlg.open"))
        a="lanternkin 1\npos 0 11 8 1\nhome 1 7 7\ncoins 1234\nbag 2 0 0 0 3 0\nflags "+"0"*80+"1"+"0"*15+"\nfriend 101\nparty 2,6,0,20,0,1.26\n"
        js("localStorage.setItem('lanternkin.save',"+json.dumps(a)+")"); rq("POST",S+"/refresh",{}); time.sleep(1.2)
        tap(op); shot(1); before=set(os.listdir(dl)); tap("#export")
        for _ in range(40):
            time.sleep(.25)
            if any(not f.endswith(".part") for f in set(os.listdir(dl))-before): break
        time.sleep(.25); new=[f for f in set(os.listdir(dl))-before]; ok("one file exported",len(new)==1,new)
        ok("file equals save",open(os.path.join(dl,new[0])).read()==a); shot(2)
        for n,d in [("photo.txt",os.urandom(5000)),("empty.txt",b""),("cut.txt",a[:-9].encode()),("wall.txt",a.replace("pos 0 11 8","pos 0 0 0").encode())]:
            pick(n,d); ok("refuses "+n,"Nothing was changed" in note() and sv()==a)
        b=a.replace("coins 1234","coins 777").replace("friend 101","friend 111")
        pick("new.txt",b.encode()); shot(3); ok("asks first",js("return !document.querySelector('#ask').hidden") and sv()==a,js("return document.querySelector('#cmp').textContent"))
        tap("#no"); ok("keep leaves save",sv()==a)
        pick("crlf.txt",b.replace("\n","\r\n").encode()); js("dlg.close()"); ok("closing leaves save",sv()==a); tap(op)
        pick("new.txt",b.encode()); tap("#yes"); time.sleep(1.5); ok("replaced and reloaded",sv()==b and not js("return dlg.open"))
        if touch: tap("#A")
        else: rq("POST",S+"/actions",{"actions":[{"type":"key","id":"k","actions":[{"type":"keyDown","value":"z"},{"type":"pause","duration":80},{"type":"keyUp","value":"z"}]}]})
        time.sleep(1.5); shot(4); ok("game took the imported save","coins 777" in sv() and sv()!=b)
        ok("no error",js("return document.querySelector('#msg').textContent")=="")
        if touch:
            tap(op); tap("#mode"); ok("joystick switch still works",js("return document.querySelector(\"#l\").classList.contains(\"joy\")")); tap("#mode"); tap("#close")
            rq("POST",S+"/window/rect",{"width":700,"height":420}); time.sleep(.5); shot(5); ok("landscape controls apart",js("const b=q=>document.querySelector(q).getBoundingClientRect(),p=b('#pad'),l=b('#l');return p.left>=l.left&&p.right<=l.right&&p.top>=0&&['#opts .settings'].every(q=>b(q).top>=p.bottom)")); tap(op); shot(6); ok("panel fits landscape",js("const r=dlg.getBoundingClientRect();return r.top>=0&&r.bottom<=innerHeight"))
    finally: rq("DELETE",S)
try:
    for _ in range(40):
        try: rq("GET","/status"); break
        except OSError: time.sleep(.25)
    run(MODE=="touch","files"); run(MODE=="touch","trouble"); run(MODE=="touch","blocked",{"network.cookie.cookieBehavior":2})
finally: g.terminate()
print("failures:",bad)
