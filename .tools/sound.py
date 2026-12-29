import json,subprocess,time,urllib.request as u,base64,sys
g=subprocess.Popen(["geckodriver","--port","4481"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def rq(m,p,b=None):
    r=u.Request("http://127.0.0.1:4481"+p,method=m,data=None if b is None else json.dumps(b).encode(),headers={"Content-Type":"application/json"})
    try: return json.load(u.urlopen(r,timeout=30))["value"]
    except u.HTTPError as e: print(e.read()[:400]); raise
sid=None
try:
    for _ in range(40):
        try: rq("GET","/status"); break
        except OSError: time.sleep(.25)
    prefs={"dom.w3c_touch_events.enabled":1,"ui.primaryPointerCapabilities":1,"ui.allPointerCapabilities":1}
    sid=rq("POST","/session",{"capabilities":{"alwaysMatch":{"moz:firefoxOptions":{"args":["-headless","--width=500","--height=900"],"prefs":prefs}}}})["sessionId"]; S="/session/"+sid
    js=lambda s:rq("POST",S+"/execute/sync",{"script":s,"args":[]})
    def shot(n): open(f"shots/{n}.png","wb").write(base64.b64decode(rq("GET",S+"/screenshot")))
    def press(sel,ms):
        r=js(f"const r=document.querySelector('{sel}').getBoundingClientRect();return [Math.round(r.left+r.width/2),Math.round(r.top+r.height/2)]")
        rq("POST",S+"/actions",{"actions":[{"type":"pointer","id":"f","parameters":{"pointerType":"touch"},"actions":[{"type":"pointerMove","duration":0,"x":r[0],"y":r[1]},{"type":"pointerDown","button":0},{"type":"pause","duration":ms},{"type":"pointerUp","button":0}]}]})
    # The page's own variables, which a WebDriver script can't see.
    def page(e): return js("const s=document.createElement('script');s.textContent='document.documentElement.dataset.t=JSON.stringify('+"+json.dumps(e)+"+')';document.body.append(s);s.remove();return JSON.parse(document.documentElement.dataset.t)")
    bad=0
    # Give it a function to wait for something to come true: other checks may be keeping the machine busy.
    def check(name,ok):
        global bad
        for _ in range(40):
            if not callable(ok) or ok(): break
            time.sleep(.2)
        ok=ok() if callable(ok) else ok
        bad+=not ok; print("ok  " if ok else "FAIL",name)
    state=lambda: page("[quiet,actx?actx.state:null,nextT>0]")
    session=lambda: page("navigator.audioSession.type")
    face=lambda: js("return [document.querySelector('#opts .sound').getAttribute('aria-pressed'),document.querySelector('#sound').textContent]")
    fits=lambda: js("const v=e=>e.getBoundingClientRect(),a=v(document.querySelector('#opts .sound')),b=v(document.querySelector('#opts .settings')),p=v(document.querySelector('#l'));return [a,b].every(q=>q.width>30&&q.left>=p.left&&q.right<=p.right&&q.bottom<=innerHeight)&&(a.left>=b.right||a.bottom<=b.top||b.bottom<=a.top)")
    rq("POST",S+"/url",{"url":sys.argv[1]}); time.sleep(1.5)
    page("Object.defineProperty(navigator,'audioSession',{value:{type:'auto'}})&&1") # only iOS has a real one
    check("nothing is held before the first touch",state()==[False,None,False])
    press("#A",120); time.sleep(.6)
    check("sound starts at a touch",lambda:page("!!actx") and session()=="playback"); check("the button says so",face()==["true","Turn sound off"]); shot("snd_on")
    press("#opts .sound",60); time.sleep(.4)
    check("off lets go of the audio",lambda:state()==[True,None,False]); check("and says so",face()==["false","Turn sound on"]); check("quiet session",session()=="ambient"); shot("snd_off")
    press("#A",120); press(".d",300); time.sleep(.4)
    check("playing on doesn't take it back",state()==[True,None,False])
    rq("POST",S+"/refresh",{}); time.sleep(1.5); press("#A",120); time.sleep(.4)
    check("still off after a reload",state()==[True,None,False] and face()[0]=="false")
    press("#opts .settings",60); time.sleep(.3); shot("snd_menu"); press("#sound",60); time.sleep(.4)
    check("on again from Settings",lambda:page("!quiet&&!!actx") and face()==["true","Turn sound off"])
    press("#close",60); time.sleep(.3)
    for w,h in [(500,900),(860,480),(667,460)]:
        rq("POST",S+"/window/rect",{"width":w,"height":h}); time.sleep(.4)
        for words in ["Settings","Update ready"]:
            js(f"document.querySelector('#opts .settings').textContent={json.dumps(words)}"); check(f"buttons fit {w}x{h} {words}",fits())
        shot(f"snd_{w}")
    check("no error",js("return document.querySelector('#msg').textContent")=="")
    print("failures:",bad)
finally:
    if sid: rq("DELETE","/session/"+sid)
    g.terminate()
