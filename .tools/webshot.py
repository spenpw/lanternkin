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
    rq("POST",S+"/url",{"url":sys.argv[1]}); time.sleep(1.5); shot("w1")
    press("#A",120); time.sleep(1)
    for _ in range(12): press("#A",60); time.sleep(.12)
    press(".le",500); shot("w2")
    print("msg:",js("return document.querySelector('#msg').textContent"),"size:",js("return [innerWidth,innerHeight]"))
    rq("POST",S+"/window/rect",{"width":860,"height":480}); time.sleep(.5); shot("w3")
finally:
    if sid: rq("DELETE","/session/"+sid)
    g.terminate()
