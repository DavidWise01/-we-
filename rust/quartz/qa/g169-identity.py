"""G169 exact externally pinned historical identity; optional live comparison. .dlw"""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('anchor',Path(__file__).with_name('g166-anchor.py')); B=importlib.util.module_from_spec(s);s.loader.exec_module(B)
I=B.Q.I; A=B.Q.A

def validate(a):
    if type(a) is not dict or set(a)!={'ledger','genesis','generation','head','inventory'}:raise ValueError('identity schema')
    if any(not A.hex64(a[k]) or a[k]==A.ZERO for k in ('ledger','genesis','head','inventory')):raise ValueError('identity digest')
    if type(a['generation']) is not int or not 0<=a['generation']<8192:raise ValueError('generation')

def reconcile(path,key,expected):
    validate(expected)
    r=B.recover(path,key,expected['ledger'],expected['genesis'],expected['generation'])
    actual=dict(ledger=expected['ledger'],genesis=expected['genesis'],generation=r['generation'],head=r['pin'],inventory=I.fingerprint(r['manifest']))
    if actual!=expected:raise ValueError('exact identity mismatch')
    return dict(identity=actual,manifest=r['manifest'],state='VERIFIED_HISTORICAL',authority='HOLD')

def compare_live(path,receipts,key,custody_key,constitution_key,expected):
    r=reconcile(path,key,expected)
    I.verify(receipts,expected['ledger'],custody_key,constitution_key,expected['inventory'])
    return dict(identity=r['identity'],state='SEQUENTIAL_MATCH',authority='HOLD')
