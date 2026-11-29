"""G133 read-only marker recovery; pinned candidate, no adoption. .dlw"""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('publish',Path(__file__).with_name('g132-publish.py')); U=importlib.util.module_from_spec(s);s.loader.exec_module(U)
def inspect(journal,before,delta,ledger,inventory,pin):
    import base64
    c=U.R.claim(before,delta,ledger,inventory)
    if U.R.fingerprint(c)!=pin:raise ValueError('candidate pin')
    slot=U.R.digest(b'G132-base\0'+U.R.canonical([ledger,c['base']]))
    payload=U.R.canonical([c,[{k:base64.b64encode(v).decode('ascii') for k,v in x.items()} for x in delta]])
    h=U.R.digest(payload)
    body=U.R.canonical(dict(slot=slot,candidate=pin,payload=h))
    try:
        U.recover(journal,slot,U.R.digest(body),before,ledger,inventory,pin)
    except FileNotFoundError:
        # A visible marker with missing payload is invalid, not unpublished.
        try: U.read(journal,slot+'.commit',4096)
        except FileNotFoundError:
            try: raw=U.read(journal,h+'.payload',U.MAX_PAYLOAD)
            except FileNotFoundError: return dict(state='NO_VISIBLE_PUBLICATION',authority='HOLD')
            if raw!=payload: raise ValueError('payload mismatch')
            return dict(state='PAYLOAD_ONLY',authority='HOLD')
        raise ValueError('marker without payload')
    return dict(state='PUBLISHED_UNSIGNED',authority='HOLD')
