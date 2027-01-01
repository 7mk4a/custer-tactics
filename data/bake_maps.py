# Merges data/real_paths.txt (callouts and walking lines traced on the official minimaps) into src/maps.txt.
import re
real={}
for l in open('data/real_paths.txt'):
    n,v,N,e=l.rstrip('\n').split('@'); real[n]=(v,N.split(' '),{k:p for k,p in (x.split(':') for x in e.split('/'))})
out=[];names=[];cur=None
for l in open('src/maps.txt'):
    p=l.rstrip('\n').split('|')
    if p[0]=='M': cur=real[p[1]];names=[];out.append('|'.join(p[:5]+[cur[0]]))
    elif p[0]=='N': names.append(p[1]);x,y=cur[1][len(names)-1].split(',');out.append(f'N|{p[1]}|{x}|{y}')
    elif p[0]=='E': out.append('|'.join(p[:3]+[cur[2][f'{names.index(p[1])}-{names.index(p[2])}']]))
open('src/maps.txt','w').write('\n'.join(out)+'\n')
