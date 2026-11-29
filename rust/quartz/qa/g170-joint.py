"""G170 repeated exact observations, not atomic custody. .dlw"""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('identity',Path(__file__).with_name('g169-identity.py')); D=importlib.util.module_from_spec(s);s.loader.exec_module(D)

def observe(anchor,receipts,key,custody_key,constitution_key,expected,hook=lambda _:None):
    if Path(anchor).samefile(receipts):raise ValueError('separate stores required')
    D.reconcile(anchor,key,expected);hook('anchor1')
    D.I.verify(receipts,expected['ledger'],custody_key,constitution_key,expected['inventory']);hook('receipt1')
    D.reconcile(anchor,key,expected);hook('anchor2')
    D.I.verify(receipts,expected['ledger'],custody_key,constitution_key,expected['inventory']);hook('receipt2')
    D.reconcile(anchor,key,expected)
    return dict(identity=dict(expected),state='REPEATED_MATCH',atomic=False,authority='HOLD')
