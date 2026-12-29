import json,os,glob,math
def c(i,F):
    L=[json.loads(x) for x in open(f'/tmp/essai/journaux/{i}.jsonl')]; t=0;a=os.path.getsize(f'/tmp/essai/prompts/{i}.txt')
    for x in [min(d['car'],30000)+len(d['cmd']) for d in L]+[0]: t+=F+a/3.5; a+=x
    return t/1e3,len(L),sum(d['car'] for d in L)
ids=sorted(os.path.basename(f)[2:-6] for f in glob.glob('/tmp/essai/journaux/R-*.jsonl'))
for i in ids: print(i,'R',c('R-'+i,30000),'M',c('M-'+i,30000))
for F in (15000,30000,60000):
    r=[math.log(c('M-'+i,F)[0]/c('R-'+i,F)[0]) for i in ids]
    print(F,'rapport M/R total %.2f'%(sum(c('M-'+i,F)[0] for i in ids)/sum(c('R-'+i,F)[0] for i in ids)),'moyenne géométrique %.2f'%math.exp(sum(r)/len(r)),['%.2f'%math.exp(x) for x in r])
for b in 'RM': print(b,'commandes',sum(c(f'{b}-{i}',0)[1] for i in ids),'texte',sum(c(f'{b}-{i}',0)[2] for i in ids))
