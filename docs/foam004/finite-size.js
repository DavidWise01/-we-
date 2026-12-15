/* FOAM-004 · finite-size scaling of a 2D unitary quantum walk · .dlw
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
return {DEFAULT_SIZES,DT,one,moments,ensemble,test};
});
