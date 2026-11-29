"""G154 signed policy-bound writer boundary; no live adoption. .dlw"""
import importlib.util,base64,json
from pathlib import Path
s=importlib.util.spec_from_file_location('reconcile',Path(__file__).with_name('g147-reconcile.py')); Q=importlib.util.module_from_spec(s);s.loader.exec_module(Q)
H=Q.H;G=Q.G;U=G.U;R=U.R

p=importlib.util.spec_from_file_location('policy',Path(__file__).with_name('g153-policy.py')); P=importlib.util.module_from_spec(p);p.loader.exec_module(P)

def admit(lockroot,identity,paths,journal,store,before,delta,ledger,inventory,pin,checkpoint,sig,key,highwater,minimum,*,policy,policy_sig,policy_key,policy_pin,policy_minimum):
    if len(paths)!=3 or len({Path(p).resolve() for p in [*paths,lockroot,journal,store]})!=6:raise ValueError('distinct roots')
    with R.P.L.transaction(lockroot,identity):
        limits=P.verify(policy,policy_sig,policy_key,policy_pin,ledger,policy_minimum)['policy']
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
        def reserve(root,pending):
            prefix='journal' if root==journal else 'store'
            max_bytes=limits[prefix+'_bytes'];max_files=limits[prefix+'_entries']
            rows={n:v for n,v,*_ in prior_j['files']} if root==journal else dict(prior_d['files'])
            added={}
            for n,b,limit in pending:
                if n in rows:
                    if U.read(root,n,limit)!=b:raise ValueError('retained bytes mismatch')
                else:added[n]=len(b)
            if len(rows)+len(added)>max_files or sum(rows.values())+sum(added.values())>max_bytes:raise ValueError('capacity hold')
            return dict(used=sum(rows.values()),added=sum(added.values()),entries=len(rows),new_entries=len(added))
        reserve(journal,[]);reserve(store,[])
        demand=None
        markers={n:d for n,_,d in prior_j['files'] if n.endswith('.commit')}
        if marker in markers:
            raw=U.read(journal,marker,4096);m=json.loads(raw);wp=markers[marker]
            w=U.read(journal,m['payload']+'.payload',U.MAX_PAYLOAD);wc,_=json.loads(w)
            U.recover(journal,slot,wp,before,ledger,wc['inventory'],m['candidate'])
            if m['candidate']==pin:
                demand=reserve(store,[]);result=dict(state='IDENTICAL_WINNER')
            else:
                index=R.canonical(dict(kind='G139_COMPETING',ledger=ledger,slot=slot,winner=wp,candidate=pin,payload=h,authority='HOLD'))
                ih=R.digest(index);demand=reserve(store,[(name,payload,U.MAX_PAYLOAD),(ih+'.index',index,4096)]);put(store,name,payload,U.MAX_PAYLOAD);put(store,ih+'.index',index,4096)
                result=dict(state='COMPETING_RETAINED',index=ih,payload=h)
        else:
            body=R.canonical(dict(slot=slot,candidate=pin,payload=h));demand=reserve(journal,[(name,payload,U.MAX_PAYLOAD),(marker,body,4096)]);put(journal,name,payload,U.MAX_PAYLOAD);U.put(journal,marker,body)
            result=dict(state='PUBLISHED_UNSIGNED',slot=slot,marker_pin=R.digest(body))
        j=G.C.advance(journal,prior_j,checkpoint['journal']);d=Q.complete(G.D.snapshot(journal,store,ledger))
        new=dict(d['files'])
        if any(new.get(n)!=v for n,v in prior_d['files']) or not set(map(tuple,prior_d['indexes']))<=set(map(tuple,d['indexes'])):raise ValueError('historical discovery omission')
        successor=H.observe(journal,store,ledger,checkpoint['generation']+1,highwater)
        if successor['journal']!=j['claim']['current'] or successor['discovery']!=R.digest(b'G145-discovery\0'+R.canonical(d)):raise ValueError('postflight changed')
        return dict(result=result,demand=demand,policy_pin=policy_pin,policy_generation=limits['generation'],successor=successor,journal=j['manifest'],discovery=d,authority='HOLD')
