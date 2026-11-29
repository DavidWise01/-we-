"""G135 adversarial journal qualification, disposable fixtures only. .dlw"""
import importlib.util,json,tempfile
from pathlib import Path
s=importlib.util.spec_from_file_location('trial',Path(__file__).with_name('g134-test.py')); T=importlib.util.module_from_spec(s);s.loader.exec_module(T)
U=T.U

def run():
    results=[]
    def check(name,kind,ok):
        assert ok,name
        results.append(dict(name=name,kind=kind))
    def rejects(fn,exc):
        try:fn()
        except exc:return True
        return False
    with tempfile.TemporaryDirectory() as d:
        p=Path(d); paths=[p/str(i) for i in range(3)]; lr=p/'lock'; j=p/'journal'
        for x in paths+[lr,j]:x.mkdir()
        st=lr.stat(); identity=(st.st_dev,st.st_ino)
        a=T.candidate(b'first'); b=T.candidate(b'competing')
        def publish(args):return U.publish(lr,identity,paths,j,*args)
        def recover(r,args):return U.recover(j,r['slot'],r['marker_pin'],args[0],*args[2:])
        r=publish(a); marker=j/(r['slot']+'.commit'); original=marker.read_bytes(); payload=j/(json.loads(original)['payload']+'.payload'); raw=payload.read_bytes()
        check('original recovery','guard',recover(r,a)['delta']==a[1])
        payload.write_bytes(b'substitution')
        check('payload substitution rejected','guard',rejects(lambda:recover(r,a),ValueError))
        payload.write_bytes(raw)
        marker.write_bytes(original+b' ')
        check('marker mutation rejected','guard',rejects(lambda:recover(r,a),ValueError))
        marker.write_bytes(original)
        check('occupied slot rejected','guard',rejects(lambda:publish(b),FileExistsError))
        check('losing candidate not retained','gap',len(list(j.glob('*.payload')))==1)
        with U.R.P.L.transaction(lr,identity):
            marker.unlink()
        check('noncooperating mutation bypasses lock','gap',not marker.exists())
        check('retained original pin detects missing marker','guard',rejects(lambda:recover(r,a),FileNotFoundError))
        r2=publish(b)
        check('deleted marker permits replacement publication','gap',r2['slot']==r['slot'] and r2['marker_pin']!=r['marker_pin'])
        check('old pin rejects replacement','guard',rejects(lambda:recover(r,a),ValueError))
        check('replacement pin accepts competing candidate','gap',recover(r2,b)['delta']==b[1])
        check('old payload survives replacement','guard',payload.read_bytes()==raw)
        check('live surfaces unchanged and authority reserved','guard',all(not list(x.iterdir()) for x in paths) and r2['authority']=='HOLD')
    return dict(generation=135,results=results,authority='HOLD')
if __name__=='__main__':print(json.dumps(run(),indent=2))
