/* FOAM-005 · includes preserved FOAM-004 engine · finite-size scaling of a 2D unitary quantum walk · .dlw
 * Independent clean-room extension of the numerical FOAM-002 bond-gate
 * algorithm. Dimensions 32/48/64/80; same centered initial packet, same
 * local disorder realization at each size, open boundaries.
 * Classical prescribed hopping noise, NOT Planck geometry. No actuation.
 */
(function(root,factory){const api=factory();
 if(typeof module==='object'&&module.exports)module.exports=api;
 root.FoamFiniteSize=api;
})(typeof globalThis!=='undefined'?globalThis:this,function(){
'use strict';
const DT=.18,DEFAULT_SIZES=Object.freeze([32,48,64,80]);
function hash(a,b,axis,seed){
 let v=(Math.imul(a+1,0x9e3779b1)^Math.imul(b+1,0x85ebca6b)^Math.imul(axis+1,0xc2b2ae35)^seed)>>>0;
 v=Math.imul(v^(v>>>16),0x7feb352d);v=Math.imul(v^(v>>>15),0x846ca68b);
 return ((v^(v>>>16))>>>0)/4294967296;
}
function field(x,y,axis,seed,spatial){
 const z=2*hash(x,y,axis,seed)-1;
 if(spatial<.001)return z;
 let sum=0;for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++)
  sum+=2*hash(x+dx,y+dy,axis,seed)-1;
 return (1-spatial)*z+spatial*(sum/9)*2;
}
function temporalField(x,y,axis,seed,spatial,t,tau){
 if(tau===0)return field(x,y,axis,seed,spatial);
 const epoch=Math.floor(t/tau),u=(t%tau)/tau;
 const a=field(x,y,axis,(seed^Math.imul(epoch,0x9e3779b9))>>>0,spatial);
 const b=field(x,y,axis,(seed^Math.imul(epoch+1,0x9e3779b9))>>>0,spatial);
 return a*(1-u)+b*u;
}
function packet(L){
 const re=new Float64Array(L*L),im=new Float64Array(L*L);
 let norm=0;const x0=L/2-13,y0=L/2,spread=5,kx=.82,ky=.08;
 for(let y=0;y<L;y++)for(let x=0;x<L;x++){
  const i=y*L+x,amp=Math.exp(-((x-x0)**2+(y-y0)**2)/(4*spread*spread));
  re[i]=amp*Math.cos(kx*(x-L/2)+ky*(y-L/2));
  im[i]=amp*Math.sin(kx*(x-L/2)+ky*(y-L/2));norm+=amp*amp;
 }
 const root=Math.sqrt(norm);
 for(let i=0;i<re.length;i++){re[i]/=root;im[i]/=root}
 return {re,im};
}
function gate(s,a,b,theta){
 const c=Math.cos(theta),t=Math.sin(theta);
 const ar=s.re[a],ai=s.im[a],br=s.re[b],bi=s.im[b];
 s.re[a]=c*ar+t*bi;s.im[a]=c*ai-t*br;
 s.re[b]=c*br+t*ai;s.im[b]=c*bi-t*ar;
}
function advance(s,L,strength,seed,spatial,step,tau){
 const shift=L/2;
 for(let axis=0;axis<2;axis++)for(let parity=0;parity<2;parity++){
  if(axis===0){
   for(let y=0;y<L;y++)for(let x=parity;x<L-1;x+=2){
    const z=strength?temporalField(x-shift,y-shift,axis,seed,spatial,step,tau):0;
    gate(s,y*L+x,y*L+x+1,DT*Math.max(.05,1+strength*z));
   }
  }else{
   for(let y=parity;y<L-1;y+=2)for(let x=0;x<L;x++){
    const z=strength?temporalField(x-shift,y-shift,axis,seed,spatial,step,tau):0;
    gate(s,y*L+x,(y+1)*L+x,DT*Math.max(.05,1+strength*z));
   }
  }
 }
}
function metric(state,L){
 let norm=0,meanX=0,meanY=0,edge=0,trans=0,spread=0;
 for(let y=0;y<L;y++)for(let x=0;x<L;x++){
  const i=y*L+x,p=state.re[i]**2+state.im[i]**2;
  norm+=p;meanX+=x*p;meanY+=y*p;
  if(x<3||y<3||x>=L-3||y>=L-3)edge+=p;
  if(x>=L/2)trans+=p;
 }
 meanX/=norm;meanY/=norm;
 for(let y=0;y<L;y++)for(let x=0;x<L;x++){
  const i=y*L+x,p=state.re[i]**2+state.im[i]**2;
  spread+=p*((x-meanX)**2+(y-meanY)**2);
 }
 return {norm,edge,trans,spread,meanX,meanY};
}
function fidelity(a,b){
 let re=0,im=0;
 for(let i=0;i<a.re.length;i++){
  re+=a.re[i]*b.re[i]+a.im[i]*b.im[i];
  im+=a.re[i]*b.im[i]-a.im[i]*b.re[i];
 }
 return Math.min(1,re*re+im*im);
}
function one({L=48,seed=731,steps=50,strength=.65,spatial=.4,tau=12}={}){
 if(![32,48,64,80].includes(L))throw Error('unsupported lattice size');
 const uniform=packet(L),staticState=packet(L),dynamic=packet(L);
 for(let t=0;t<steps;t++){
  advance(uniform,L,0,seed,spatial,t,0);
  advance(staticState,L,strength,seed,spatial,t,0);
  advance(dynamic,L,strength,seed,spatial,t,tau);
 }
 const u=metric(uniform,L),s=metric(staticState,L),d=metric(dynamic,L);
 return {L,seed,steps,tau,strength,spatial,uniform:u,static:s,dynamic:d,
  fidelityStaticDynamic:fidelity(staticState,dynamic),
  fidelityUniformDynamic:fidelity(uniform,dynamic),
  worstNormResidual:Math.max(Math.abs(u.norm-1),Math.abs(s.norm-1),Math.abs(d.norm-1)),
  density:dynamic.re.map((x,i)=>x*x+dynamic.im[i]**2)};
}
function moments(values){
 const mean=values.reduce((s,x)=>s+x,0)/values.length;
 const sd=values.length>1?Math.sqrt(values.reduce((s,x)=>s+(x-mean)**2,0)/(values.length-1)):0;
 return {mean,sd,min:Math.min(...values),max:Math.max(...values)};
}
function ensemble(config={}){
 const sizes=config.sizes??DEFAULT_SIZES;
 const seeds=Math.trunc(Number(config.seeds??4)),steps=Math.trunc(Number(config.steps??50));
 const startSeed=Number(config.startSeed??731)>>>0;
 const tau=Math.trunc(Number(config.tau??12));
 const strength=Number(config.strength??.65),spatial=Number(config.spatial??.4);
 if(!Array.isArray(sizes)||!sizes.length||sizes.some(x=>![32,48,64,80].includes(x))||
  !Number.isFinite(seeds)||seeds<2||seeds>12||!Number.isFinite(steps)||steps<1||steps>100||
  !Number.isFinite(tau)||tau<0||tau>100||!Number.isFinite(strength)||strength<0||strength>1.2||
  !Number.isFinite(spatial)||spatial<0||spatial>1)throw Error('parameters outside qualification range');
 const rows=[];
 for(const L of sizes){
  const trials=[];
  for(let i=0;i<seeds;i++){
   const t=one({L,seed:(startSeed+i)>>>0,steps,strength,spatial,tau});
   delete t.density;trials.push(t);
  }
  rows.push({L,trialCount:seeds,trials,
   fidelity:moments(trials.map(t=>t.fidelityStaticDynamic)),
   spread:moments(trials.map(t=>t.dynamic.spread)),
   edge:moments(trials.map(t=>t.dynamic.edge)),
   transmission:moments(trials.map(t=>t.dynamic.trans)),
   normError:Math.max(...trials.map(t=>t.worstNormResidual))});
 }
 return {model:'FOAM-004',params:{sizes:[...sizes],seeds,steps,startSeed,tau,strength,spatial},
  rows,limits:'Dimensionless, finite, open-boundary classical bond noise. Translationally aligned seeds and packet; initial state normalized separately for each finite lattice.',
  actionAuthority:false,quantumGravityEvidence:false};
}
function test(){
 const checks={};
 const e=ensemble({sizes:[32,48,64,80],seeds:3,steps:32,tau:12});
 const baseline=JSON.stringify(e);
 checks.fourSizes=e.rows.length===4;
 checks.sampleCounts=e.rows.every(r=>r.trialCount===3);
 checks.completeNorm=e.rows.every(r=>r.normError<1e-10);
 checks.rangeBounds=e.rows.every(r=>r.trials.every(t=>t.dynamic.edge>=0&&t.dynamic.edge<=1+1e-10&&t.dynamic.trans>=0&&t.dynamic.trans<=1+1e-10));
 checks.finiteMeans=e.rows.every(r=>Number.isFinite(r.fidelity.mean)&&Number.isFinite(r.spread.mean));
 checks.repeatable=JSON.stringify(ensemble({sizes:[32,48,64,80],seeds:3,steps:32,tau:12}))===baseline;
 checks.zeroTauStatic=ensemble({sizes:[32,64],seeds:2,steps:30,tau:0}).rows.every(r=>r.trials.every(t=>Math.abs(t.fidelityStaticDynamic-1)<1e-10));
 checks.zeroStrength=ensemble({sizes:[32,80],seeds:2,steps:20,strength:0}).rows.every(r=>r.trials.every(t=>Math.abs(t.fidelityUniformDynamic-1)<1e-10));
 checks.sizeChangesEdge=e.rows[0].edge.mean>e.rows[3].edge.mean;
 checks.seedVariation=e.rows.some(r=>r.fidelity.sd>1e-7);
 checks.boundaryFinite=e.rows.every(r=>r.edge.max<1.000001);
 checks.noPromotion=!e.actionAuthority&&!e.quantumGravityEvidence;
 return {pass:Object.values(checks).every(Boolean),checks,
  example:e.rows.map(r=>({L:r.L,meanFidelity:r.fidelity.mean,meanEdge:r.edge.mean,meanSpread:r.spread.mean})),
  testParameters:e.params};
}

/* FOAM-005: descriptive time-resolved transport and guarded finite-size fit.
 * Extrapolation is deliberately WITHHELD unless >=3 sizes have mean edge
 * probability <= threshold and all fits are finite. Passing this diagnostic
 * does not establish an infinite-volume limit or quantum-gravity physics.
 */
function slope(xs,ys){
 const n=xs.length;if(n<2)throw Error('need two points');
 const xm=xs.reduce((a,b)=>a+b,0)/n,ym=ys.reduce((a,b)=>a+b,0)/n;
 let cov=0,varX=0;
 for(let i=0;i<n;i++){cov+=(xs[i]-xm)*(ys[i]-ym);varX+=(xs[i]-xm)**2}
 return varX>1e-20?cov/varX:null;
}
function fitInverseSize(points){
 if(points.length<3)return {status:'WITHHELD_INSUFFICIENT_SIZES',count:points.length};
 const x=points.map(p=>1/p.L),y=points.map(p=>p.value);
 const b=slope(x,y);
 if(b===null)return {status:'WITHHELD_SINGULAR',count:points.length};
 const xbar=x.reduce((a,v)=>a+v,0)/x.length;
 const ybar=y.reduce((a,v)=>a+v,0)/y.length;
 const intercept=ybar-b*xbar;
 const residuals=y.map((v,i)=>v-(intercept+b*x[i]));
 const rmse=Math.sqrt(residuals.reduce((a,v)=>a+v*v,0)/residuals.length);
 // This fit is a descriptive diagnostic, not a justified asymptotic ansatz.
 return {status:'PROVISIONAL_FIT_ONLY',count:points.length,intercept,slope:b,rmse,
   formula:'observable(L)=intercept+slope/L',
   notEvidenceOfLimit:true};
}
function diagnostic(config={}){
 const sizes=config.sizes??DEFAULT_SIZES,steps=Math.trunc(Number(config.steps??36));
 const seeds=Math.trunc(Number(config.seeds??3)),startSeed=Number(config.startSeed??731)>>>0;
 const tau=Math.trunc(Number(config.tau??12)),strength=Number(config.strength??.65),spatial=Number(config.spatial??.4);
 const threshold=Number(config.edgeThreshold??.02);
 const fractions=config.fractions??[1/3,2/3,1];
 if(!Array.isArray(sizes)||sizes.length<3||sizes.some(x=>![32,48,64,80].includes(x))||
   !Number.isFinite(seeds)||seeds<2||seeds>8||!Number.isFinite(steps)||steps<6||steps>72||
   !Number.isFinite(tau)||tau<0||tau>100||!Number.isFinite(strength)||strength<0||strength>1.2||
   !Number.isFinite(spatial)||spatial<0||spatial>1||
   !Number.isFinite(threshold)||threshold<0||threshold>1||
   !Array.isArray(fractions)||fractions.length!==3||
   fractions.some(x=>!Number.isFinite(x)||x<=0||x>1))throw Error('outside qualified diagnostic range');
 const times=[...new Set(fractions.map(f=>Math.max(1,Math.round(steps*f))))].sort((a,b)=>a-b);
 if(times.length!==3)throw Error('time checkpoints must be distinct');
 const rows=[];
 for(const L of sizes){
  const samples=[];
  for(let j=0;j<seeds;j++){
   const seed=(startSeed+j)>>>0,trajectory=[];
   for(const t of times){
    const result=one({L,seed,steps:t,tau,strength,spatial});
    delete result.density;
    trajectory.push({time:t,fidelity:result.fidelityStaticDynamic,
      dynamicSpread:result.dynamic.spread,staticSpread:result.static.spread,
      edge:result.dynamic.edge,normResidual:result.worstNormResidual});
   }
   const t0=trajectory[0],t1=trajectory[trajectory.length-1];
   // Exponent measures only the finite-window growth of variance; negative or
   // flat growth is reported as unavailable, never forced positive.
   const delta=t1.dynamicSpread-t0.dynamicSpread;
   const localRate=delta/(t1.time-t0.time);
   samples.push({seed,trajectory,localRate,delta});
  }
  const final=samples.map(x=>x.trajectory[2]);
  const mean=x=>moments(final.map(v=>v[x]));
  rows.push({L,seeds,steps,times,samples,finalFidelity:mean('fidelity'),
    finalSpread:mean('dynamicSpread'),finalEdge:mean('edge'),
    localSpreadRate:moments(samples.map(x=>x.localRate)),
    worstNormResidual:Math.max(...final.map(x=>x.normResidual)),
    boundaryQualified:final.every(x=>x.edge<=threshold)});
 }
 const qualified=rows.filter(r=>r.boundaryQualified);
 const extrapolation=fitInverseSize(qualified.map(r=>({L:r.L,value:r.finalFidelity.mean})));
 const result={model:'FOAM-005',params:{sizes:[...sizes],steps,seeds,startSeed,tau,strength,spatial,threshold,times},
   rows,extrapolation,qualifiedSizes:qualified.map(r=>r.L),
   limits:'Finite-time descriptive fit only. No demonstrated asymptotic scaling. Boundary exclusion is based on each sample, not just the average.',
   threeBlindInterpretersNotApplicable:true,quantumGravityEvidence:false,
   controllerPromoted:false,physicalActions:0};
 return result;
}
function diagnosticTest(){
 const checks={};
 const prior=test();checks.inheritedFOAM004Checks=prior.pass;
 const config={sizes:[32,48,64,80],steps:24,seeds:2,startSeed:731,tau:12};
 const d=diagnostic(config);
 checks.fourSizes=d.rows.length===4;
 checks.threeTimeChecks=d.rows.every(r=>r.times.length===3&&r.samples.every(s=>s.trajectory.length===3));
 checks.timeOrdering=d.params.times.every((t,i)=>i===0||t>d.params.times[i-1]);
 checks.probabilityConservation=d.rows.every(r=>r.worstNormResidual<1e-10);
 checks.boundaryValid=d.rows.every(r=>r.samples.every(s=>s.trajectory.every(t=>t.edge>=0&&t.edge<=1+1e-10)));
 checks.finiteRates=d.rows.every(r=>Number.isFinite(r.localSpreadRate.mean));
 checks.replay=JSON.stringify(d)===JSON.stringify(diagnostic(config));
 checks.noBlindExtrapolation=d.extrapolation.status==='WITHHELD_INSUFFICIENT_SIZES'||d.extrapolation.status==='PROVISIONAL_FIT_ONLY';
 checks.strictThresholdWithholds=diagnostic({...config,edgeThreshold:0}).extrapolation.status==='WITHHELD_INSUFFICIENT_SIZES';
 checks.syntheticFitCase=(()=>{
   const fit=fitInverseSize([{L:32,value:2+4/32},{L:48,value:2+4/48},{L:64,value:2+4/64}]);
   return fit.status==='PROVISIONAL_FIT_ONLY'&&Math.abs(fit.intercept-2)<1e-10&&Math.abs(fit.slope-4)<1e-10;
 })();
 checks.syntheticFitStillProvisional=fitInverseSize([{L:32,value:2},{L:48,value:2},{L:64,value:2}]).notEvidenceOfLimit;
 checks.sampleBasedThreshold=d.rows.every(r=>r.boundaryQualified===r.samples.every(s=>s.trajectory[2].edge<=d.params.threshold));
 checks.noPhysicalAuthority=d.controllerPromoted===false&&d.physicalActions===0&&!d.quantumGravityEvidence;
 return {pass:Object.values(checks).every(Boolean),checks,
  example:d.rows.map(r=>({L:r.L,finalEdge:r.finalEdge.mean,fidelity:r.finalFidelity.mean,
   spreadRate:r.localSpreadRate.mean,qualified:r.boundaryQualified})),
  fit:d.extrapolation,params:d.params};
}

return {DEFAULT_SIZES,DT,one,moments,ensemble,test,diagnostic,diagnosticTest,fitInverseSize};
});
