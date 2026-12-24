"""Waits for a commit's GitHub build and prints each step's result: ci.py [SHA] [SECONDS]"""
import json,subprocess,sys,time,urllib.request as u
sha=subprocess.check_output(["git","rev-parse",sys.argv[1] if len(sys.argv)>1 else "HEAD"],text=True).strip(); end=time.time()+int(sys.argv[2] if len(sys.argv)>2 else 540)
api=lambda p: json.load(u.urlopen("https://api.github.com/repos/spenpw/lanternkin/actions/"+p,timeout=20))
while True:
    runs=[r for r in api(f"runs?head_sha={sha}")["workflow_runs"] if r["name"]=="Build"]
    if runs and all(r["status"]=="completed" for r in runs) or time.time()>end: break
    time.sleep(25)
for r in runs:
    print(r["head_branch"],r["status"],r["conclusion"],r["html_url"])
    for j in api(f"runs/{r['id']}/jobs")["jobs"]: print(" ",j["name"],j["conclusion"] or j["status"],[s["name"] for s in j["steps"] if s["conclusion"]=="failure"] or "")
