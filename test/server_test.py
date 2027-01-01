import subprocess,os,time,urllib.request as r,urllib.error,tempfile,socket
d=tempfile.mkdtemp(); env=dict(os.environ,LISTEN="127.0.0.1:8096",DATA_FILE=d+"/c.txt",ADMIN_KEY="boss",BLOCKED_WORDS="badword",PER_MINUTE="100000"); X="server/target/release/custer-community"
p=subprocess.Popen([X],env=env); time.sleep(.5); op=r.build_opener(r.ProxyHandler({}))
def q(m,u,key="a"*32,b=""):
    try: x=op.open(r.Request("http://127.0.0.1:8096"+u,data=b.encode() if m!="GET" else None,method=m,headers={"X-Custer-Key":key})); return x.status,x.read().decode()
    except urllib.error.HTTPError as e: return e.code,e.read().decode()
lib=open("src/tactics.txt").read(); one="\n".join(lib.split("\n")[:6])+"\nQ|1|kleo\nP|go\nO|1|S|2|10,20|\n"
ok=lambda a,b:(print("ok  " if a==b else "FAIL",b if a==b else (a,b)),)
ok(q("GET","/v1/tactics","")[0],401); ok(q("POST","/v1/tactics",b="junk")[0],400); ok(q("POST","/v1/tactics",b=one)[0],200); ok(q("POST","/v1/tactics",b=one)[1],"Already public.\n"); ok(q("POST","/v1/tactics","b"*32,one)[0],409); ok(q("POST","/v1/tactics",b=one.replace("go","BADWORD"))[0],400)
t=q("GET","/v1/tactics")[1]; ok("kleo" in t and "O|1|S|2|10,20|" in t,True)
q("POST","/v1/ratings",b="W|1\nV|00000000000000aa|500|0\n"); q("POST","/v1/ratings","b"*32,"W|2\nV|00000000000000aa|1|3\n"); q("POST","/v1/ratings","b"*32,"W|2\nV|00000000000000aa|1|3\n"); ok("V|00000000000000aa|41|3" in q("GET","/v1/tactics")[1],True)
p.kill(); p.wait(); s=open(d+"/c.txt").read(); ok("a"*32 in s,False); i=s.split()[1]; p=subprocess.Popen([X],env=env); time.sleep(.5); ok("kleo" in q("GET","/v1/tactics")[1],True)
ok(q("DELETE","/v1/tactics/"+i,"b"*32)[0],403)
for k in "bcc": q("POST","/v1/report/"+i,k*32)
ok("kleo" in q("GET","/v1/tactics")[1],True); q("POST","/v1/report/"+i,"d"*32); ok("kleo" in q("GET","/v1/tactics")[1],False); q("POST","/v1/report/"+i,"e"*32,"boss"); ok("kleo" in q("GET","/v1/tactics")[1],True)
ok(q("DELETE","/v1/tactics/"+i)[0],200); ok("kleo" in q("GET","/v1/tactics")[1],False); q("POST","/v1/tactics",b=one); q("DELETE","/v1/me"); ok(open(d+"/c.txt").read().count("#T"),0); ok(q("GET","/../../etc/passwd")[0],404)
for junk in (b"\x00"*50+b"\r\n\r\n",b"GET\r\n\r\n",b"POST /v1/tactics HTTP/1.1\r\nContent-Length: 99999999999\r\nX-Custer-Key: "+b"a"*32+b"\r\n\r\n"):
    c=socket.create_connection(("127.0.0.1",8096)); c.sendall(junk); c.settimeout(2)
    try:c.recv(100)
    except Exception:pass
ok(q("GET","/")[0],200); p.kill()
