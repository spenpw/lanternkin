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
    prefs={"layout.css.devPixelsPerPx":"3.0","dom.w3c_touch_events.enabled":1,"ui.primaryPointerCapabilities":1,"ui.allPointerCapabilities":1}
    sid=rq("POST","/session",{"capabilities":{"alwaysMatch":{"moz:firefoxOptions":{"args":["-headless","--width=1290","--height=2600"],"prefs":prefs}}}})["sessionId"]; S="/session/"+sid
    js=lambda s:rq("POST",S+"/execute/sync",{"script":s,"args":[]})
    def shot(n): open(f"shots/{n}.png","wb").write(base64.b64decode(rq("GET",S+"/screenshot")))
    def press(sel,ms):
        r=js(f"const r=document.querySelector('{sel}').getBoundingClientRect();return [Math.round(r.left+r.width/2),Math.round(r.top+r.height/2)]")
        rq("POST",S+"/actions",{"actions":[{"type":"pointer","id":"f","parameters":{"pointerType":"touch"},"actions":[{"type":"pointerMove","duration":0,"x":r[0],"y":r[1]},{"type":"pointerDown","button":0},{"type":"pause","duration":ms},{"type":"pointerUp","button":0}]}]})
    st=lambda: js("const c=document.querySelector('#c');return [innerWidth,innerHeight,devicePixelRatio,c.width,c.height,c.clientWidth,c.clientHeight,document.querySelector('#msg').textContent]")
    rq("POST",S+"/url",{"url":sys.argv[1]}); time.sleep(1.5); print("phone",st()); shot("h0")
    sv="lanternkin 1\npos 3 13 6 1\nhome 1 7 7\ncoins 200\nbag 2 0 0 0 3 0\nflags "+"1"*3+"0"*77+"11"+"0"*14+"\nparty 3,16,0,40,0,1.26\nparty 10,6,0,20,0,15\n"
    js("localStorage.setItem('lanternkin.save',"+json.dumps(sv)+")"); rq("POST",S+"/refresh",{}); time.sleep(1.2)
    press("#A",120); time.sleep(1.2); press(".d",450); time.sleep(.2); shot("h1")
    print("after reload",st(),"saved",js("return localStorage.getItem('lanternkin.save').split('\\n')[1]"))
    fps=rq("POST",S+"/execute/async",{"script":"const d=arguments[0];let n=0,t=performance.now();const f=()=>{n++;performance.now()-t<2000?requestAnimationFrame(f):d(n/2)};requestAnimationFrame(f)","args":[]}); print("fps",fps)
finally:
    if sid: rq("DELETE","/session/"+sid)
    g.terminate()
