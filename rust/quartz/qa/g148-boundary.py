"""G148 single cooperative writer boundary; no live adoption. .dlw"""
import importlib.util,base64,json
from pathlib import Path
s=importlib.util.spec_from_file_location('reconcile',Path(__file__).with_name('g147-reconcile.py')); Q=importlib.util.module_from_spec(s);s.loader.exec_module(Q)
H=Q.H;G=Q.G;U=G.U;R=U.R

def admit(lockroot,identity,paths,journal,store,before,delta,ledger,inventory,pin,checkpoint,sig,key,highwater,minimum):
    if len(paths)!=3 or len({Path(p).resolve() for p in [*paths,lockroot,journal,store]})!=6:raise ValueError('distinct roots')
    with R.P.L.transaction(lockroot,identity):
        H.verify(journal,store,ledger,checkpoint,sig,key,highwater,minimum)
        prior_j=G.C.I.snapshot(journal,ledger);prior_d=Q.complete(G.D.snapshot(journal,store,ledger))
        if G.C.I.fingerprint(prior_j)!=checkpoint['journal'] or R.digest(b'G145-discovery\0'+R.canonical(prior_d))!=checkpoint['discovery']:raise ValueError('preflight changed')
        if checkpoint['generation']==H.MAX:raise ValueError('generation exhausted')
        c=R.claim(before,delta,ledger,inventory)
        if R.fingerprint(c)!=pin:raise ValueError('candidate pin')
        budget=[R.P.MAX_BYTES,R.P.MAX_FILES]
        if [R.P.capture(p,budget) for p in paths]!=before:raise ValueError('stale base')
        slot=R.digest(b'G132-base\0'+R.canonical([ledger,c['base']]))
        payload=R.canonical([c,[{k:base64.b64encode(v).decode('ascii') for k,v in x.items()} for x in delta]])
        if len(payload)>U.MAX_PAYLOAD:raise ValueError('payload bound')
        h=R.digest(payload);name=h+'.payload';marker=slot+'.commit'
        def put(root,n,b,limit):
            try:U.put(root,n,b)
            except FileExistsError:
                if U.read(root,n,limit)!=b:raise ValueError('retained bytes mismatch')
        markers={n:d for n,_,d in prior_j['files'] if n.endswith('.commit')}
        if marker in markers:
            raw=U.read(journal,marker,4096);m=json.loads(raw);wp=markers[marker]
            w=U.read(journal,m['payload']+'.payload',U.MAX_PAYLOAD);wc,_=json.loads(w)
            U.recover(journal,slot,wp,before,ledger,wc['inventory'],m['candidate'])
            if m['candidate']==pin:result=dict(state='IDENTICAL_WINNER')
            else:
                index=R.canonical(dict(kind='G139_COMPETING',ledger=ledger,slot=slot,winner=wp,candidate=pin,payload=h,authority='HOLD'))
                ih=R.digest(index);put(store,name,payload,U.MAX_PAYLOAD);put(store,ih+'.index',index,4096)
                result=dict(state='COMPETING_RETAINED',index=ih,payload=h)
        else:
            put(journal,name,payload,U.MAX_PAYLOAD)
            body=R.canonical(dict(slot=slot,candidate=pin,payload=h));U.put(journal,marker,body)
            result=dict(state='PUBLISHED_UNSIGNED',slot=slot,marker_pin=R.digest(body))
        j=G.C.advance(journal,prior_j,checkpoint['journal']);d=Q.complete(G.D.snapshot(journal,store,ledger))
        new=dict(d['files'])
        if any(new.get(n)!=v for n,v in prior_d['files']) or not set(map(tuple,prior_d['indexes']))<=set(map(tuple,d['indexes'])):raise ValueError('historical discovery omission')
        successor=H.observe(journal,store,ledger,checkpoint['generation']+1,highwater)
        if successor['journal']!=j['claim']['current'] or successor['discovery']!=R.digest(b'G145-discovery\0'+R.canonical(d)):raise ValueError('postflight changed')
        return dict(result=result,successor=successor,journal=j['manifest'],discovery=d,authority='HOLD')
