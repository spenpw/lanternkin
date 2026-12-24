import json,subprocess,time,urllib.request as u,base64,sys
g=subprocess.Popen(["geckodriver","--port","4555"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def rq(m,p,b=None):
    r=u.Request("http://127.0.0.1:4555"+p,method=m,data=None if b is None else json.dumps(b).encode(),headers={"Content-Type":"application/json"})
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
    pos=lambda: js("return localStorage.getItem('lanternkin.controls')")
    def drag(pts,hold,name):
        r=js("const r=document.querySelector('#l').getBoundingClientRect();return [r.left,r.top]"); P=[(int(r[0]+x),int(r[1]+y)) for x,y in pts]
        A=[{"type":"pointerMove","duration":0,"x":P[0][0],"y":P[0][1]},{"type":"pointerDown","button":0}]
        for x,y in P[1:]: A+=[{"type":"pointerMove","duration":60,"x":x,"y":y},{"type":"pause","duration":hold}]
        rq("POST",S+"/actions",{"actions":[{"type":"pointer","id":"f","parameters":{"pointerType":"touch"},"actions":A}]}); shot(name)
        print(name,"stick active:",js("return document.querySelector('#stick').className"),js("return document.querySelector('#knob').style.transform"))
        rq("DELETE",S+"/actions"); time.sleep(.2)
        print("  released:",repr(js("return document.querySelector('#stick').className")),js("return document.querySelector('#knob').style.transform"))
    errs="return document.querySelector('#msg').textContent"
    rq("POST",S+"/url",{"url":sys.argv[1]}); time.sleep(1)
    base="lanternkin 1\npos 0 11 8 1\nhome 1 7 7\ncoins 200\nbag 2 0 0 0 3 0\nflags "+"0"*80+"1"+"0"*15+"\nparty 2,6,0,20,0,1.26\n"
    for name,extra in [("small",0),("full party + 40 stored",40),("large",3000)]:
        sv=base+"party 6,4,0,9,0,0.5\n"*(3 if extra else 0)+"lodge 6,4,0,9,0,0.5\n"*extra
        js("localStorage.setItem('lanternkin.save',"+json.dumps(sv)+")")
        for i in range(3):
            rq("POST",S+"/refresh",{}); time.sleep(.7); m=js(errs)
            print(name,len(sv),"reload",i,"error:",repr(m))
        shot("r1")
    press("#A",120); time.sleep(1.5); shot("r2"); print("in game, error:",repr(js(errs)),"autosaved:",js("return localStorage.getItem('lanternkin.save').split('\\n')[1]"))
    rq("POST",S+"/refresh",{}); time.sleep(.8); print("reload after autosave:",repr(js(errs)))
finally:
    if sid: rq("DELETE","/session/"+sid)
    g.terminate()
