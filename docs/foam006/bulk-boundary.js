/* FOAM-006 · periodic vs open boundaries and bulk-only observables · .dlw
 * Two-dimensional dimensionless, prescribed CLASSICAL hopping disorder.
 * Exact disjoint two-site unitary gates. Periodic boundary wraps the
 * parity-one bonds, while open boundaries omit them. Even L only.
 * Initial state, seeds and all interior couplings are identical.
 * Conditional bulk fidelity is NOT a conserved probability and can mask
 * large bulk loss, so raw bulk mass is reported alongside it.
 * No gravity, Planck-length assignment, or actuation.
 */
(function(root,factory){
 const api=factory(root.FoamFiniteSize);
 if(typeof module==='object'&&module.exports)module.exports=api;
 root.FoamBoundary=api;
})(typeof globalThis!=='undefined'?globalThis:this,function(prior){
'use strict';
const SIZES=Object.freeze([32,48,64,80]),DT=.18;
function hash(a,b,axis,seed){
 let v=(Math.imul(a+1,0x9e3779b1)^Math.imul(b+1,0x85ebca6b)^Math.imul(axis+1,0xc2b2ae35)^seed)>>>0;
 v=Math.imul(v^(v>>>16),0x7feb352d);v=Math.imul(v^(v>>>15),0x846ca68b);
 return ((v^(v>>>16))>>>0)/4294967296;
}
function noise(x,y,axis,seed,spatial){
 const z=2*hash(x,y,axis,seed)-1;if(spatial<.001)return z;
 let total=0;for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++)total+=2*hash(x+dx,y+dy,axis,seed)-1;
 return (1-spatial)*z+spatial*(total/9)*2;
}
function timeNoise(x,y,axis,seed,spatial,t,tau){
 if(tau===0)return noise(x,y,axis,seed,spatial);
 const e=Math.floor(t/tau),u=(t%tau)/tau;
 const a=noise(x,y,axis,(seed^Math.imul(e,0x9e3779b9))>>>0,spatial);
 const b=noise(x,y,axis,(seed^Math.imul(e+1,0x9e3779b9))>>>0,spatial);
 return a*(1-u)+b*u;
}
function initial(L){
 const re=new Float64Array(L*L),im=new Float64Array(L*L);
 const x0=L/2-13,y0=L/2;let sum=0;
 for(let y=0;y<L;y++)for(let x=0;x<L;x++){
  const p=y*L+x,a=Math.exp(-((x-x0)**2+(y-y0)**2)/100),phase=.82*(x-L/2)+.08*(y-L/2);
  re[p]=a*Math.cos(phase);im[p]=a*Math.sin(phase);sum+=a*a;
 }
 for(let i=0;i<re.length;i++){re[i]/=Math.sqrt(sum);im[i]/=Math.sqrt(sum)}
 return {re,im};
}
function gate(s,a,b,theta){
 const c=Math.cos(theta),t=Math.sin(theta),ar=s.re[a],ai=s.im[a],br=s.re[b],bi=s.im[b];
 s.re[a]=c*ar+t*bi;s.im[a]=c*ai-t*br;s.re[b]=c*br+t*ai;s.im[b]=c*bi-t*ar;
}
function advance(s,L,mode,strength,seed,spatial,t,tau){
 const offset=L/2;
 for(let axis=0;axis<2;axis++)for(let parity=0;parity<2;parity++){
  if(axis===0)for(let y=0;y<L;y++)for(let x=parity;x<L;x+=2){
   const other=x+1===L?0:x+1;
   if(other===0&&mode==='open')continue;
   const z=strength?timeNoise(x-offset,y-offset,axis,seed,spatial,t,tau):0;
   gate(s,y*L+x,y*L+other,DT*Math.max(.05,1+strength*z));
  }
  else for(let y=parity;y<L;y+=2)for(let x=0;x<L;x++){
   const other=y+1===L?0:y+1;
   if(other===0&&mode==='open')continue;
   const z=strength?timeNoise(x-offset,y-offset,axis,seed,spatial,t,tau):0;
   gate(s,y*L+x,other*L+x,DT*Math.max(.05,1+strength*z));
  }
 }
}
function metrics(a,b,L,margin){
 let normA=0,normB=0,bulkA=0,bulkB=0,crossRe=0,crossIm=0,fullRe=0,fullIm=0;
 let boundaryA=0,boundaryB=0;
 for(let y=0;y<L;y++)for(let x=0;x<L;x++){
  const i=y*L+x,pa=a.re[i]**2+a.im[i]**2,pb=b.re[i]**2+b.im[i]**2;
  normA+=pa;normB+=pb;
  const re=a.re[i]*b.re[i]+a.im[i]*b.im[i],im=a.re[i]*b.im[i]-a.im[i]*b.re[i];
  fullRe+=re;fullIm+=im;
  if(x>=margin&&x<L-margin&&y>=margin&&y<L-margin){
   bulkA+=pa;bulkB+=pb;crossRe+=re;crossIm+=im;
  }
  if(x<3||y<3||x>=L-3||y>=L-3){boundaryA+=pa;boundaryB+=pb}
 }
 return {normA,normB,bulkMassStatic:bulkA,bulkMassDynamic:bulkB,
  bulkFidelityConditional:bulkA*bulkB>1e-20?Math.min(1,(crossRe**2+crossIm**2)/(bulkA*bulkB)):null,
  fullFidelity:Math.min(1,fullRe**2+fullIm**2),
  edgeStatic:boundaryA,edgeDynamic:boundaryB,
  zeroBulkMass:bulkA*bulkB<=1e-20};
}
function compare(config={}){
 const {L=48,seed=731,steps=36,margin=8,tau=12,strength=.65,spatial=.4}=config;
 if(!SIZES.includes(L)||!Number.isInteger(steps)||steps<1||steps>100||
 !Number.isInteger(margin)||margin<1||margin>=L/2||
 !Number.isInteger(tau)||tau<0||tau>100||
 !Number.isFinite(strength)||strength<0||strength>1.2||
 !Number.isFinite(spatial)||spatial<0||spatial>1||
 !Number.isFinite(Number(seed)))throw Error('invalid comparison parameters');
 const states={};
 for(const mode of ['open','periodic']){
  const stat=initial(L),dyn=initial(L);
  for(let t=0;t<steps;t++){
   advance(stat,L,mode,strength,seed>>>0,spatial,t,0);
   advance(dyn,L,mode,strength,seed>>>0,spatial,t,tau);
  }
  states[mode]={static:stat,dynamic:dyn,measurement:metrics(stat,dyn,L,margin)};
 }
 const cross=metrics(states.open.dynamic,states.periodic.dynamic,L,margin);
 return {L,seed:seed>>>0,steps,margin,tau,strength,spatial,
  open:states.open.measurement,periodic:states.periodic.measurement,
  openPeriodicDynamicFidelity:cross.fullFidelity,
  openPeriodicDynamicBulkConditionalFidelity:cross.bulkFidelityConditional,
  openPeriodicBulkMass:[cross.bulkMassStatic,cross.bulkMassDynamic],
  noExternalTruth:true,controllerPromoted:false};
}
function stat(values){
 const n=values.length,mean=values.reduce((s,x)=>s+x,0)/n;
 return {mean,sd:n>1?Math.sqrt(values.reduce((s,x)=>s+(x-mean)**2,0)/(n-1)):0};
}
function ensemble(config={}){
 const sizes=config.sizes??SIZES,seeds=Number(config.seeds??3),steps=Number(config.steps??36),
  startSeed=Number(config.startSeed??731),margin=Number(config.margin??8),
  tau=Number(config.tau??12),strength=Number(config.strength??.65),spatial=Number(config.spatial??.4);
 if(!Array.isArray(sizes)||!sizes.length||sizes.some(L=>!SIZES.includes(L))||
 !Number.isInteger(seeds)||seeds<2||seeds>8||
 !Number.isInteger(steps)||steps<1||steps>100||
 !Number.isInteger(margin)||margin<1||margin>=Math.min(...sizes)/2||
 !Number.isFinite(startSeed)||!Number.isInteger(tau)||tau<0||tau>100||
 !Number.isFinite(strength)||strength<0||strength>1.2||
 !Number.isFinite(spatial)||spatial<0||spatial>1)throw Error('invalid ensemble parameters');
 const rows=[];
 for(const L of sizes){
  const trials=Array.from({length:seeds},(_,i)=>compare({L,seed:(startSeed+i)>>>0,steps,margin,tau,strength,spatial}));
  const field=(getter)=>stat(trials.map(getter));
  rows.push({L,trials,
   openEdge:field(t=>t.open.edgeDynamic),
   periodicEdge:field(t=>t.periodic.edgeDynamic),
   openBulk:field(t=>t.open.bulkMassDynamic),
   periodicBulk:field(t=>t.periodic.bulkMassDynamic),
   openBulkFidelity:field(t=>t.open.bulkFidelityConditional),
   periodicBulkFidelity:field(t=>t.periodic.bulkFidelityConditional),
   openPeriodicBulkFidelity:field(t=>t.openPeriodicDynamicBulkConditionalFidelity),
   openPeriodicFullFidelity:field(t=>t.openPeriodicDynamicFidelity),
   maxNormError:Math.max(...trials.flatMap(t=>[
    Math.abs(t.open.normA-1),Math.abs(t.open.normB-1),
    Math.abs(t.periodic.normA-1),Math.abs(t.periodic.normB-1)]))});
 }
 return {model:'FOAM-006',params:{sizes:[...sizes],seeds,steps,startSeed,margin,tau,strength,spatial},
  rows,claim:'Unitary tight-binding toy model with prescribed classical hopping disorder; no Planck-foam proof.',
  bulkConditionalWarning:'Conditional fidelity divides by both bulk probabilities; inspect bulk mass before interpreting.',
  hostedExecutionVerified:false,physicalActions:0};
}
function test(){
 const checks={};
 const input={sizes:[32,48,64,80],seeds:2,steps:24,margin:8,tau:12,spatial:.4,strength:.65,startSeed:731};
 const e=ensemble(input),getL=L=>e.rows.find(r=>r.L===L);
 checks.fourSizes=e.rows.length===4;
 checks.twoSeeds=e.rows.every(r=>r.trials.length===2);
 checks.conservation=e.rows.every(r=>r.maxNormError<1e-10);
 checks.nonnegativeBulk=e.rows.every(r=>r.trials.every(t=>[t.open.bulkMassDynamic,t.periodic.bulkMassDynamic].every(x=>x>=0&&x<=1+1e-10)));
 checks.fidelitiesBounded=e.rows.every(r=>r.trials.every(t=>[t.open.bulkFidelityConditional,t.periodic.bulkFidelityConditional,t.openPeriodicDynamicFidelity].every(x=>x!==null&&x>=0&&x<=1+1e-10)));
 checks.determinism=JSON.stringify(e)===JSON.stringify(ensemble(input));
 checks.periodicChangesSmallBox=getL(32).trials.some(t=>t.openPeriodicDynamicFidelity<.99999);
 checks.zeroDisorderEquivalence=(()=>{const a=compare({L:32,steps:16,strength:0});
  return Math.abs(a.open.fullFidelity-1)<1e-10&&Math.abs(a.periodic.fullFidelity-1)<1e-10})();
 checks.staticTau0=(()=>{const a=compare({L:64,steps:18,tau:0});return Math.abs(a.open.fullFidelity-1)<1e-10&&Math.abs(a.periodic.fullFidelity-1)<1e-10})();
 checks.inheritedOpenParity=(()=>{
  if(!prior||!prior.one)return false;
  const p=prior.one({L:48,seed:731,steps:24,tau:12,spatial:.4,strength:.65});
  const q=compare({L:48,seed:731,steps:24,tau:12,spatial:.4,strength:.65});
  return Math.abs(p.fidelityStaticDynamic-q.open.fullFidelity)<1e-10&&Math.abs(p.dynamic.edge-q.open.edgeDynamic)<1e-10;
 })();
 checks.smallBoxHasMoreEdge=getL(32).openEdge.mean>getL(80).openEdge.mean;
 checks.bulkMassReported=e.rows.every(r=>r.openBulk.mean>0&&r.periodicBulk.mean>0);
 checks.noActuation=e.physicalActions===0;
 return {pass:Object.values(checks).every(Boolean),checks,
   example:e.rows.map(r=>({L:r.L,openEdge:r.openEdge.mean,periodicEdge:r.periodicEdge.mean,
    openBulk:r.openBulk.mean,periodicBulk:r.periodicBulk.mean,
    boundaryConditionalFidelity:r.openPeriodicBulkFidelity.mean})),
   config:e.params};
}
return {SIZES,compare,ensemble,test};
});
