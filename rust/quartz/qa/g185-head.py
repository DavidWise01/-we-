"""G185 mandatory retained-head expectation. .dlw"""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('recovery',Path(__file__).with_name('g182-recovery.py')); X=importlib.util.module_from_spec(s);s.loader.exec_module(X)

def inspect(journal,path,ledger,ck,rk,trust,key,minimum,prior,expected_successor,required):
    if type(required) is not bool or not X.T.A.hex64(expected_successor) or expected_successor==X.T.A.ZERO:raise ValueError('expectation schema')
    result=X.inspect(journal,path,ledger,ck,rk,trust,key,minimum,prior,expected_successor)
    retained=result['state'] in ('SUCCESSOR_RETAINED','SUCCESSOR_WITH_UNANCHORED_ADDITIONS')
    if required and not retained:raise ValueError('expected retained head missing')
    return dict(result,required=required,retained=retained,atomic=False)
