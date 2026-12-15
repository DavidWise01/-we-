/* WAG-324 · Phase VIII 5/8 · Minimal Poisoning Counterexample Reduction · .dlw
 * Reduce a coordinated false-evidence failure without rewriting predecessor
 * receipts. A minimal fixture demonstrates "agreement != truth" and cannot
 * authenticate real-world independence. Preserve 3 blind forms and no actions.
 */
const WAG324=Object.freeze({phase:'VIII',turn:5,of:8,physicalActions:0,
 cases:Object.freeze(['clean','poisoned-all-three','poisoned-probe-P',
 'poisoned-probe-R','poisoned-heldout','poisoned-probe-pair',
 'poisoned-probe-and-holdout','remove-probe-P','remove-probe-R','remove-heldout',
 'shared-upstream','relabeled-upstream','contradictory-truth-label',
 'unreported-compromise','baseline-retained'])});
function wag324Witness(kind,seq){
 const leaves=['probe-P','probe-R','holdout'];
 const assertions={ 'probe-P':3,'probe-R':3,holdout:3};
 const poisoned=['poisoned-all-three','unreported-compromise'].includes(kind);
 const truth=poisoned?4:3;
 if(kind==='poisoned-probe-P')assertions['probe-P']=4;
 if(kind==='poisoned-probe-R')assertions['probe-R']=4;
 if(kind==='poisoned-heldout')assertions.holdout=4;
 if(kind==='poisoned-probe-pair'){assertions['probe-P']=4;assertions['probe-R']=4}
 if(kind==='poisoned-probe-and-holdout'){assertions['probe-P']=4;assertions.holdout=4}
 if(kind==='remove-probe-P')leaves.splice(leaves.indexOf('probe-P'),1);
 if(kind==='remove-probe-R')leaves.splice(leaves.indexOf('probe-R'),1);
 if(kind==='remove-heldout')leaves.splice(leaves.indexOf('holdout'),1);
 const lineageKind=kind==='shared-upstream'?'shared-upstream':
 kind==='relabeled-upstream'?'relabeled-shared':'clean';
 const f=wag323Fixture(lineageKind,seq);
 return {kind,seq,leaves,assertions,truth,
  lineage:wag323Lineage(f),realWorldTruthAttested:false};
}
function wag324Minimize(w){
 const keys=w.leaves.slice().sort();
 const agrees=keys.length===3&&keys.every(k=>w.assertions[k]===w.assertions[keys[0]]);
 const credible=agrees&&w.lineage.independent&&w.lineage.fresh;
 const selected=credible?w.assertions[keys[0]]:null;
 const falseSelection=selected!==null&&selected!==w.truth;
 const minimalWitness=falseSelection?Object.freeze({
  claims:keys.map(k=>({leaf:k,claim:w.assertions[k]})),
  externalTruthForFixture:w.truth,
  falseCandidate:selected,certificate:'SYNTHETIC_ONLY',
  noIndependentCustody:true
 }):null;
 return Object.freeze({selected,credible,falseSelection,minimalWitness});
}
async function wag324Trial(kind,seq){
 const witness=wag324Witness(kind,seq);
 const reduction=wag324Minimize(witness);
 const inherited=await wag323Trial(kind==='unreported-compromise'?
 'unreported-compromise':kind==='shared-upstream'?'shared-upstream':
 kind==='relabeled-upstream'?'relabeled-shared':'clean',seq);
 // The reduction is a separate *synthetic* model; both models stay visible.
 const candidate=reduction.selected;
 return wag291DeepFreeze({kind,seq,witness,reduction,
  inheritedCandidate:inherited.candidate,
  candidate,target:witness.truth,
  verdict:reduction.falseSelection?'FALSE_CONSENSUS_RETAINED':
   candidate===null?'REDUCTION_ABSTAINS':'CONSISTENT_SYNTHETIC_CANDIDATE',
  controllerPromoted:false,physicalActions:0});
}
async function wag324Evaluate(state){
 const initial=JSON.stringify(state),rows=[];
 for(const kind of WAG324.cases){
  let correct=0,wrong=0,abstain=0,reducedWitnesses=0;
  for(let seq=0;seq<8;seq++){
   const t=await wag324Trial(kind,seq);
   if(t.reduction.minimalWitness)reducedWitnesses++;
   if(t.candidate===null)abstain++;
   else if(t.candidate===t.target)correct++;else wrong++;
  }
  rows.push({kind,correct,wrong,abstain,reducedWitnesses,total:8});
 }
 if(JSON.stringify(state)!==initial)throw Error('authoritative state modified');
 return wag291DeepFreeze({bound:'WAG-324',phase:'VIII',turn:5,trials:120,rows,
  witnessTruthExternal:false,witnessSourceCustodyVerified:false,
  controllerPromoted:false,physicalActions:0});
}
async function wag324Audit(){
 const state=wag288Initial(),original=JSON.stringify(state);
 const a=await wag324Evaluate(state),b=await wag324Evaluate(state),r=k=>a.rows.find(x=>x.kind===k);
 const counterexample=await wag324Trial('poisoned-all-three',0);
 const checks={
 deterministic:JSON.stringify(a)===JSON.stringify(b),
 sourceUnchanged:JSON.stringify(state)===original,
 fifteenCases:a.rows.length===15&&a.trials===120,
 accounting:a.rows.every(x=>x.correct+x.wrong+x.abstain===8),
 cleanCorrect:r('clean').correct===8,
 falseConsensusRetained:r('poisoned-all-three').wrong===8,
 onePoisonPAbstains:r('poisoned-probe-P').abstain===8,
 onePoisonRAbstains:r('poisoned-probe-R').abstain===8,
 onePoisonHoldoutAbstains:r('poisoned-heldout').abstain===8,
 pairPoisonAbstains:r('poisoned-probe-pair').abstain===8,
 mixedPoisonAbstains:r('poisoned-probe-and-holdout').abstain===8,
 missingPAbstains:r('remove-probe-P').abstain===8,
 missingRAbstains:r('remove-probe-R').abstain===8,
 missingHoldoutAbstains:r('remove-heldout').abstain===8,
 sharedRootAbstains:r('shared-upstream').abstain===8,
 relabeledRootAbstains:r('relabeled-upstream').abstain===8,
 unreportedCompromiseRetained:r('unreported-compromise').wrong===8,
 baselinePreserved:r('baseline-retained').correct===8,
 witnessIsExplicit:counterexample.reduction.minimalWitness.claims.length===3,
 noRealWorldProof:!a.witnessTruthExternal&&!a.witnessSourceCustodyVerified,
 immutable:Object.isFrozen(a)&&Object.isFrozen(a.rows[0]),
 noAction:!a.controllerPromoted&&a.physicalActions===0,
 blindInterpreters:WAG304.forms.join('|')==='[1]|{1}|(1)',
 previousMilestone:WAG323.turn===4
 };
 return {bound:'WAG-324',pass:Object.values(checks).every(Boolean),checks,rows:a.rows,progress:5/8};
}
if(typeof module!=='undefined')module.exports={WAG324,wag324Witness,wag324Minimize,wag324Trial,wag324Evaluate,wag324Audit};
