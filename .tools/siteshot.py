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
    for nm,w,h in [("sm",500,900),("lg",1240,900)]:
        rq("POST",S+"/window/rect",{"width":w,"height":h}); rq("POST",S+"/url",{"url":sys.argv[1]}); time.sleep(.8)
        js("document.querySelectorAll('.shelf button')[15].click(); const r=document.querySelector('.cmp input'); r.value=35; r.dispatchEvent(new Event('input'))")
        print(nm,js("return [innerWidth,document.documentElement.scrollWidth,[...document.images].every(i=>i.naturalWidth>0),document.querySelector('.card b').textContent,document.querySelectorAll('h2 svg').length]"))
        open(f"shots/site_{nm}.png","wb").write(base64.b64decode(rq("GET",S+"/moz/screenshot/full")))
    print("bar",js("return [...document.querySelectorAll('.bar s')].map(e=>[e.offsetWidth,e.offsetHeight,getComputedStyle(e).backgroundColor])"),"ratio",js("return [...document.images].map(i=>(i.offsetWidth/i.offsetHeight).toFixed(2))"))
    print(js("return [...new Set([...document.links].map(a=>a.href))]"))
finally:
    if sid: rq("DELETE","/session/"+sid)
    g.terminate()
