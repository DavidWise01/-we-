"""G139 competing candidate retention in a separate store. .dlw"""
import base64, importlib.util, json
from pathlib import Path
s=importlib.util.spec_from_file_location('publish',Path(__file__).with_name('g132-publish.py')); U=importlib.util.module_from_spec(s);s.loader.exec_module(U)

def retain(lockroot,identity,paths,journal,store,before,delta,ledger,inventory,pin,winner_pin):
    if len(paths)!=3 or len({Path(p).resolve() for p in [*paths,lockroot,journal,store]})!=6:raise ValueError('distinct roots')
    with U.R.P.L.transaction(lockroot,identity):
        c=U.R.claim(before,delta,ledger,inventory)
        if U.R.fingerprint(c)!=pin:raise ValueError('candidate pin')
        budget=[U.R.P.MAX_BYTES,U.R.P.MAX_FILES]
        if [U.R.P.capture(p,budget) for p in paths]!=before:raise ValueError('stale base')
        slot=U.R.digest(b'G132-base\0'+U.R.canonical([ledger,c['base']]))
        marker=U.read(journal,slot+'.commit',4096)
        if U.R.digest(marker)!=winner_pin:raise ValueError('winner pin')
        m=json.loads(marker)
        if set(m)!={'slot','candidate','payload'} or m['slot']!=slot or any(not isinstance(v,str) or len(v)!=64 or any(x not in '0123456789abcdef' for x in v) for v in m.values()):raise ValueError('marker schema')
        w=U.read(journal,m['payload']+'.payload',U.MAX_PAYLOAD)
        if U.R.digest(w)!=m['payload']:raise ValueError('winner payload')
        wc,_=json.loads(w)
        U.recover(journal,slot,winner_pin,before,ledger,wc['inventory'],m['candidate'])
        if m['candidate']==pin:return dict(state='IDENTICAL_WINNER',authority='HOLD')
        payload=U.R.canonical([c,[{k:base64.b64encode(v).decode('ascii') for k,v in x.items()} for x in delta]])
        if len(payload)>U.MAX_PAYLOAD:raise ValueError('payload bound')
        h=U.R.digest(payload)
        index=U.R.canonical(dict(kind='G139_COMPETING',ledger=ledger,slot=slot,winner=winner_pin,candidate=pin,payload=h,authority='HOLD'))
        ih=U.R.digest(index)
        for name,raw,limit in [(h+'.payload',payload,U.MAX_PAYLOAD),(ih+'.index',index,4096)]:
            try:U.put(store,name,raw)
            except FileExistsError:
                if U.read(store,name,limit)!=raw:raise ValueError('retained bytes mismatch')
        return dict(state='COMPETING_RETAINED',index=ih,payload=h,authority='HOLD')
