/* FOAM-003 · Seed-ensemble sensitivity of a unitary 2D lattice walk
 * Depends on ../foam002/temporal-foam.js, unchanged.
 * Descriptive ensemble statistics: not a calibrated prediction of spacetime foam.
 * Different tau values share the same deterministic seed set.
 * No controller promotion or physical action. .dlw
 */
(function(root,factory){
 const api=factory(typeof module==='object'&&module.exports&&module.exports.TemporalExperiment?module.exports:root.FoamLab);
 if(typeof module==='object'&&module.exports)module.exports=api;
 root.FoamEnsemble=api;
})(typeof globalThis!=='undefined'?globalThis:this,function(FoamLab){
 'use strict';
 if(!FoamLab||!FoamLab.TemporalExperiment)throw Error('FOAM-002 engine required');
 const TAUS=Object.freeze([0,4,12,40]);
 const clamp=(x,lo,hi)=>Math.max(lo,Math.min(hi,x));
 function moments(samples){
  const count=samples.length;
  if(!count)throw Error('empty ensemble');
  const mean=samples.reduce((a,x)=>a+x,0)/count;
  const variance=count>1?samples.reduce((a,x)=>a+(x-mean)**2,0)/(count-1):0;
  return {n:count,mean,sd:Math.sqrt(variance),min:Math.min(...samples),max:Math.max(...samples),
    sem:Math.sqrt(variance/count)};
 }
 function boundaryProbability(density,thickness=3){
  let total=0;for(let y=0;y<FoamLab.H;y++)for(let x=0;x<FoamLab.W;x++){
   if(x<thickness||y<thickness||x>=FoamLab.W-thickness||y>=FoamLab.H-thickness)
    total+=density[y*FoamLab.W+x];
  }
  return total;
 }
 function one({seed,strength,spatial,tau,steps}){
  const ex=new FoamLab.TemporalExperiment({strength,seed,spatial,temporal:tau});
  ex.step(steps);const s=ex.stats();
  return {seed,tau,steps,
   fidelity:s.fidelityStaticDynamic,
   uniformDynamicFidelity:s.fidelityUniformDynamic,
   dynamicSpread:s.dynamic.spread,
   staticSpread:s.static.spread,
   dynamicTransmission:s.dynamic.transmission,
   staticTransmission:s.static.transmission,
   boundaryDynamic:boundaryProbability(ex.density('dynamic')),
   boundaryStatic:boundaryProbability(ex.density('static')),
   normResidual:Math.max(Math.abs(s.normUniform-1),Math.abs(s.normStatic-1),Math.abs(s.normDynamic-1))};
 }
 function ensemble(input={}){
  const seeds=clamp(Math.trunc(Number(input.seeds??8)),2,24);
  const steps=clamp(Math.trunc(Number(input.steps??60)),1,120);
  const startSeed=Number(input.startSeed??731)>>>0;
  const strength=clamp(Number(input.strength??.65),0,1.2);
  const spatial=clamp(Number(input.spatial??.4),0,1);
  const taus=input.taus??TAUS;
  if(!Number.isFinite(seeds)||!Number.isFinite(steps)||!Number.isFinite(strength)||!Number.isFinite(spatial)||
     !Array.isArray(taus)||!taus.length||taus.some(t=>!Number.isInteger(t)||t<0||t>100))throw Error('invalid ensemble parameters');
  const rows=[];
  for(const tau of taus){
   const trials=[];
   for(let i=0;i<seeds;i++)trials.push(one({seed:(startSeed+i)>>>0,strength,spatial,tau,steps}));
   const fields=['fidelity','uniformDynamicFidelity','dynamicSpread','staticSpread','dynamicTransmission',
    'staticTransmission','boundaryDynamic','boundaryStatic','normResidual'];
   const summary={};for(const field of fields)summary[field]=moments(trials.map(t=>t[field]));
   rows.push({tau,summary,trials});
  }
  const result={model:'FOAM-003',phase:'ensemble',parameters:{seeds,steps,startSeed,strength,spatial,taus:[...taus]},
    rows,confidenceMeaning:'Descriptive seed sampling only; SEM is not an externally validated uncertainty bound.',
    interpretation:'Tau=0 is static by construction. Temporal patterns interpolate seeded classical hopping disorder.',
    noQuantumGravityEvidence:true,noRealWorldUnits:true,controllerPromoted:false};
  return result;
 }
 function tests(){
  const checks={};
  const d=FoamLab.temporalTest();
  checks.inheritedEnginePass=d.pass;
  const e=ensemble({seeds:6,steps:48,startSeed:731,taus:[0,4,12]});
  checks.expectedScenarios=e.rows.length===3;
  checks.expectedSeedSamples=e.rows.every(r=>r.trials.length===6&&r.summary.fidelity.n===6);
  checks.zeroTauStatic=e.rows[0].trials.every(r=>Math.abs(r.fidelity-1)<1e-12);
  checks.normConserved=e.rows.every(r=>r.trials.every(t=>t.normResidual<1e-10));
  checks.boundaryProbability=e.rows.every(r=>r.trials.every(t=>t.boundaryDynamic>=0&&t.boundaryDynamic<=1+1e-10));
  checks.nonzeroTemporalEffect=e.rows[1].trials.some(r=>r.fidelity<.999);
  checks.correlationsChangeEnsemble=Math.abs(e.rows[1].summary.fidelity.mean-e.rows[2].summary.fidelity.mean)>1e-6;
  checks.seedVariation=e.rows[2].summary.fidelity.sd>1e-7;
  checks.varianceNonnegative=e.rows.every(r=>r.summary.fidelity.sd>=0&&r.summary.dynamicSpread.sd>=0);
  const repeat=ensemble({seeds:6,steps:48,startSeed:731,taus:[0,4,12]});
  checks.bitwiseRepeatable=JSON.stringify(e)===JSON.stringify(repeat);
  const step0=ensemble({seeds:2,steps:1,startSeed:1,taus:[0]});
  checks.singleStepFinite=Number.isFinite(step0.rows[0].summary.dynamicSpread.mean);
  checks.noPromotion=e.controllerPromoted===false&&e.noQuantumGravityEvidence;
  return {pass:Object.values(checks).every(Boolean),checks,
    example:e.rows.map(x=>({tau:x.tau,fidelityMean:x.summary.fidelity.mean,
      fidelitySD:x.summary.fidelity.sd,spreadMean:x.summary.dynamicSpread.mean,
      boundaryMean:x.summary.boundaryDynamic.mean})),testParameters:e.parameters};
 }
 return {TAUS,one,moments,boundaryProbability,ensemble,tests};
});
