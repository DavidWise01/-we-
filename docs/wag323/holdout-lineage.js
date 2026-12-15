/* WAG-323 · Phase VIII 4/8 · Holdout Lineage and Poison Attribution · .dlw
 * Synthetic ancestry graph is supplied by experiment, not an authenticated
 * independent witness. Trace upstream roots, reject common ancestors,
 * missing ancestors and cycles; preserve correlated false counterexamples.
 * Original memory, calibration and three blind frontal forms remain untouched.
 */
const WAG323=Object.freeze({phase:'VIII',turn:4,of:8,physicalActions:0,
cases:Object.freeze(['clean','shared-upstream','relabeled-shared','missing-upstream',
'ancestry-cycle','duplicate-holdout','stale-provenance','single-probe-poison',
'heldout-conflict','correlated-false-independent','coordinated-false-shared',
'poisoned-reference-root','unreported-compromise','baseline-retained'])});
function wag323Fixture(kind,seq){
 const graph={'seed-P':[],'seed-R':[],'seed-H':[],
  'probe-P':['seed-P'],'probe-R':['seed-R'],'holdout':['seed-H']};
 if(kind==='shared-upstream')graph['holdout']=['seed-P'];
 if(kind==='relabeled-shared'){graph['seed-Fake']=['seed-P'];graph['holdout']=['seed-Fake']}
 if(kind==='missing-upstream')graph['holdout']=['unrecorded-root'];
 if(kind==='ancestry-cycle')graph['seed-H']=['holdout'];
 if(kind==='duplicate-holdout')graph['holdout']=['seed-R'];
 if(kind==='coordinated-false-shared')graph['holdout']=['seed-P'];
 if(kind==='poisoned-reference-root')graph['probe-R']=['seed-H'];
 const challengeSeq=kind==='stale-provenance'?seq-1:seq;
 return {kind,seq,challengeSeq,graph,leaves:['probe-P','probe-R','holdout']};
}
function wag323Roots(graph,leaf){
 const roots=new Set(),seen=new Set(),active=new Set();
 const visit=node=>{
  if(active.has(node))throw Error('CYCLE');
  if(!Object.prototype.hasOwnProperty.call(graph,node))throw Error('MISSING');
  if(seen.has(node))return;
  active.add(node);const parents=graph[node];
  if(!Array.isArray(parents))throw Error('INVALID_PARENTS');
  if(parents.length===0)roots.add(node);else parents.forEach(visit);
  active.delete(node);seen.add(node);
 };
 visit(leaf);return [...roots].sort();
}
function wag323Lineage(f){
 const traces=[];let error=null;
 try{for(const leaf of f.leaves)traces.push(wag323Roots(f.graph,leaf))}
 catch(e){error=String(e.message)}
 const roots=traces.flat(),independent=!error&&traces.length===3&&
  traces.every(x=>x.length>0)&&new Set(roots).size===roots.length;
 return Object.freeze({traces,error,independent,fresh:f.challengeSeq===f.seq,
  sourceIdentityAuthenticated:false,truthAttested:false});
}
async function wag323Trial(kind,seq){
 const f=wag323Fixture(kind,seq),lineage=wag323Lineage(f);
 const poisoned=['correlated-false-independent','coordinated-false-shared',
  'unreported-compromise'].includes(kind);
 const inner=kind==='single-probe-poison'?'single-probe-poison':
  kind==='heldout-conflict'?'heldout-detects-poison':
  poisoned?'coordinated-poison-heldout':
  kind==='baseline-retained'?'baseline-retained':'clean';
 const earlier=await wag322Trial(inner,seq);
 const eligible=lineage.independent&&lineage.fresh&&earlier.candidate!==null;
 const candidate=eligible?earlier.candidate:null;
 return wag291DeepFreeze({kind,seq,lineage,candidate,target:poisoned?4:3,
  verdict:lineage.error?'LINEAGE_UNRESOLVED':
   !lineage.independent?'SHARED_UPSTREAM':
   !lineage.fresh?'STALE_PROVENANCE':
   earlier.candidate===null?'PRIOR_GATE_ABSTAIN':'UNVERIFIED_CANDIDATE',
  falselyPromoted:false,physicalActions:0});
}
async function wag323Evaluate(state){
 const initial=JSON.stringify(state),rows=[];
 for(const kind of WAG323.cases){
  let correct=0,wrong=0,abstain=0,lineageRejected=0;
  for(let seq=0;seq<8;seq++){
   const v=await wag323Trial(kind,seq);
   if(!v.lineage.independent||!v.lineage.fresh)lineageRejected++;
   if(v.candidate===null)abstain++;
   else if(v.candidate===v.target)correct++;else wrong++;
  }
  rows.push({kind,correct,wrong,abstain,lineageRejected,total:8});
 }
 if(JSON.stringify(state)!==initial)throw Error('original state changed');
 return wag291DeepFreeze({bound:'WAG-323',phase:'VIII',turn:4,rows,trials:112,
  independentRealWorldCustody:false,sourceIdentityAuthenticated:false,
  externalTruthAuthenticated:false,controllerPromoted:false,physicalActions:0});
}
async function wag323Audit(){
 const source=wag288Initial(),original=JSON.stringify(source),
 a=await wag323Evaluate(source),b=await wag323Evaluate(source),r=k=>a.rows.find(x=>x.kind===k);
 const checks={
 deterministic:JSON.stringify(a)===JSON.stringify(b),
 sourceReadOnly:JSON.stringify(source)===original,
 trialAccounting:a.trials===112&&a.rows.length===14&&a.rows.every(x=>x.correct+x.wrong+x.abstain===8),
 cleanCorrect:r('clean').correct===8,
 sharedDetected:r('shared-upstream').abstain===8,
 aliasesDetected:r('relabeled-shared').abstain===8,
 missingDetected:r('missing-upstream').abstain===8,
 cycleDetected:r('ancestry-cycle').abstain===8,
 duplicateHoldoutDetected:r('duplicate-holdout').abstain===8,
 staleDetected:r('stale-provenance').abstain===8,
 singlePoisonRejected:r('single-probe-poison').abstain===8,
 conflictingHoldoutRejected:r('heldout-conflict').abstain===8,
 correlatedFalseRetained:r('correlated-false-independent').wrong===8,
 sharedFalseRejected:r('coordinated-false-shared').abstain===8,
 poisonedReferenceRootRejected:r('poisoned-reference-root').abstain===8,
 undisclosedCompromiseRetained:r('unreported-compromise').wrong===8,
 baselinePreserved:r('baseline-retained').correct===8,
 limitsDeclared:!a.independentRealWorldCustody&&!a.externalTruthAuthenticated,
 threeBlindForms:WAG304.forms.join('|')==='[1]|{1}|(1)',
 immutable:Object.isFrozen(a)&&Object.isFrozen(a.rows[0]),
 noActuation:!a.controllerPromoted&&a.physicalActions===0
 };
 return {bound:'WAG-323',checks,pass:Object.values(checks).every(Boolean),rows:a.rows,progress:4/8};
}
if(typeof module!=='undefined')module.exports={WAG323,wag323Fixture,wag323Roots,wag323Lineage,wag323Trial,wag323Evaluate,wag323Audit};
