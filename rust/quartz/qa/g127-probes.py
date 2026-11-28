"""G127 controlled temporal-gap diagnostic probe; requires G126 fixture. .dlw"""
def probe(J,R,P,objects,root,nd,ledger,key,pub,ref,sig,pin,np,npi,make_unified,check,reject):
    orphan=P.S.put(objects,b'unrelated'); op=objects/orphan
    prior=J.I.snapshot(objects,ledger); ip=J.I.fingerprint(prior)
    dc=dict(ledger=ledger,inventory=ip,indexes=[]); ds=key.sign(J.D.message(dc)); dp=J.D.fingerprint(dc,ds)
    unified=make_unified(prior,ip,dc,ds,dp)
    op.unlink();check('guard: committed omission rejected',reject(unified));op.write_bytes(b'unrelated')
    original=J.G.ingest
    def race(*a,**k):
        op.unlink();return original(*a,**k)
    J.G.ingest=race
    try:
        check('gap: postflight raises after admission',reject(unified))
        check('gap: successor published despite postflight rejection',(root/'0001.json').exists())
        check('guard: old signed prefix recoverable',len(P.recover(root,objects,ref,sig,pub,pin,ledger))==1)
    finally:
        J.G.ingest=original
        op.write_bytes(b'unrelated')
    check('guard: restored historical object passes transition',J.T.advance(objects,prior,ip)['authority']=='HOLD')
    check('guard: recovery retains hold',R.inspect(root,objects,nd,ref,sig,pub,pin,ledger,prior,ip,np,npi)['authority']=='HOLD')
