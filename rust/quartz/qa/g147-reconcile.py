"""G147 mandatory competing payload reconciliation; read-only. .dlw"""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('successor',Path(__file__).with_name('g146-successor.py')); S=importlib.util.module_from_spec(s);s.loader.exec_module(S)
H=S.H;G=S.G

def complete(manifest):
    payloads={n[:-8] for n,_ in manifest['files'] if n.endswith('.payload')}
    indexes={n[:-6] for n,_ in manifest['files'] if n.endswith('.index')}
    linked={h for _,h in manifest['indexes']}
    if indexes!={i for i,_ in manifest['indexes']} or payloads!=linked:raise ValueError('incomplete competing evidence')
    return manifest

def verify(journal,store,ledger,prior,prior_sig,prior_pin,prior_j,prior_d,current,sig,pin,key,minimum):
    d=complete(G.D.snapshot(journal,store,ledger))
    if G.U.R.digest(b'G145-discovery\0'+G.U.R.canonical(d))!=current['discovery']:raise ValueError('discovery root')
    result=S.verify(journal,store,ledger,prior,prior_sig,prior_pin,prior_j,prior_d,current,sig,pin,key,minimum)
    if complete(G.D.snapshot(journal,store,ledger))!=d:raise ValueError('discovery changed')
    return dict(result,completeness='LINKED',authority='HOLD')
