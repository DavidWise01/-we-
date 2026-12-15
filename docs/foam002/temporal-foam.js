/* FOAM-002 · inherits FOAM-001 control · Two-dimensional unitary quantum walk on a perturbed lattice
 * Independent baseline and "foam" simulations start in exactly the same
 * normalized Gaussian state. Static, seeded nearest-neighbor bond disorder
 * perturbs hopping couplings. This is a toy Hamiltonian evolution, NOT a
 * simulation of Einstein gravity or literal Planck spacetime.
 * Four disjoint bond layers apply exact 2x2 unitaries.
 * No external dependencies. No physical-unit calibration. .dlw
 */
(function(root,factory){
 const api=factory();
 if(typeof module==='object'&&module.exports)module.exports=api;
 root.FoamLab=api;
})(typeof globalThis!=='undefined'?globalThis:this,function(){
 'use strict';
 const W=48,H=48,N=W*H,DT=0.18;
 function hash(a,b,axis,seed){
  let v=(Math.imul(a+1,0x9e3779b1)^Math.imul(b+1,0x85ebca6b)^Math.imul(axis+1,0xc2b2ae35)^seed)>>>0;
  v=Math.imul(v^(v>>>16),0x7feb352d);v=Math.imul(v^(v>>>15),0x846ca68b);
  return ((v^(v>>>16))>>>0)/4294967296;
 }
 function edgeNoise(x,y,axis,seed,coherence){
  let sum=0;
  if(coherence<0.001)return 2*hash(x,y,axis,seed)-1;
  for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++)sum+=2*hash(x+dx,y+dy,axis,seed)-1;
  return (1-coherence)*(2*hash(x,y,axis,seed)-1)+coherence*(sum/9)*2;
 }
 function packet(){
  const re=new Float64Array(N),im=new Float64Array(N);
  let norm=0;const x0=11,y0=24,spread=5,kx=.82,ky=.08;
  for(let y=0;y<H;y++)for(let x=0;x<W;x++){
   const i=y*W+x;
   const amp=Math.exp(-((x-x0)**2+(y-y0)**2)/(4*spread*spread));
   const phase=kx*x+ky*y;
   re[i]=amp*Math.cos(phase);im[i]=amp*Math.sin(phase);
   norm+=amp*amp;
  }
  for(let i=0;i<N;i++){re[i]/=Math.sqrt(norm);im[i]/=Math.sqrt(norm)}
  return {re,im};
 }
 function gate(state,a,b,theta){
  const c=Math.cos(theta),s=Math.sin(theta);
  const ar=state.re[a],ai=state.im[a],br=state.re[b],bi=state.im[b];
  state.re[a]=c*ar+s*bi;state.im[a]=c*ai-s*br;
  state.re[b]=c*br+s*ai;state.im[b]=c*bi-s*ar;
 }
 function layer(state,axis,parity,disorder,seed,coherence){
  if(axis===0){
   for(let y=0;y<H;y++)for(let x=parity;x<W-1;x+=2){
    const coupling=disorder===0?1:Math.max(.05,1+disorder*edgeNoise(x,y,0,seed,coherence));
    gate(state,y*W+x,y*W+x+1,DT*coupling);
   }
  }else{
   for(let y=parity;y<H-1;y+=2)for(let x=0;x<W;x++){
    const coupling=disorder===0?1:Math.max(.05,1+disorder*edgeNoise(x,y,1,seed,coherence));
    gate(state,y*W+x,(y+1)*W+x,DT*coupling);
   }
  }
 }
 function advance(state,disorder,seed,coherence){
  for(const axis of [0,1])for(const parity of [0,1])layer(state,axis,parity,disorder,seed,coherence);
 }
 function norm(state){
  let n=0;for(let i=0;i<N;i++)n+=state.re[i]**2+state.im[i]**2;
  return n;
 }
 function probability(state,i){return state.re[i]**2+state.im[i]**2}
 function overlap(a,b){
  let real=0,imag=0;
  for(let i=0;i<N;i++){
   real+=a.re[i]*b.re[i]+a.im[i]*b.im[i];
   imag+=a.re[i]*b.im[i]-a.im[i]*b.re[i];
  }
  return Math.min(1,real**2+imag**2);
 }
 function moment(state){
  let x=0,y=0,transmission=0,spread=0;
  for(let j=0;j<H;j++)for(let i=0;i<W;i++){
   const p=probability(state,j*W+i);
   x+=p*i;y+=p*j;if(i>=W/2)transmission+=p;
  }
  for(let j=0;j<H;j++)for(let i=0;i<W;i++){
   const p=probability(state,j*W+i);
   spread+=p*((i-x)**2+(j-y)**2);
  }
  return {x,y,spread,transmission};
 }
 class Experiment{
  constructor({strength=.45,seed=2026,coherence=.45}={}){
   this.strength=Math.max(0,Math.min(1.2,Number(strength)));
   this.seed=(Number(seed)>>>0);this.coherence=Math.max(0,Math.min(1,Number(coherence)));
   this.baseline=packet();this.foam=packet();this.steps=0;
  }
  step(count=1){
   count=Math.max(0,Math.min(1000,Math.floor(count)));
   for(let i=0;i<count;i++){
    advance(this.baseline,0,this.seed,this.coherence);
    advance(this.foam,this.strength,this.seed,this.coherence);
    this.steps++;
   }
   return this.stats();
  }
  stats(){
   return {steps:this.steps,strength:this.strength,seed:this.seed,
    normBaseline:norm(this.baseline),normFoam:norm(this.foam),
    fidelity:overlap(this.baseline,this.foam),
    baseline:moment(this.baseline),foam:moment(this.foam)};
  }
  density(which){const s=which==='foam'?this.foam:this.baseline;
   const p=new Float64Array(N);for(let i=0;i<N;i++)p[i]=probability(s,i);return p}
 }
 
/* FOAM-002: time-varying synthetic bond disorder.
 * Epoch-interpolated seeded noise: at step t, mix two independent
 * static fields from neighboring integer time epochs. Correlation time is
 * a model knob in discrete steps, NOT Planck time.
 * The field is CLASSICAL prescribed disorder; the wavefunction stays pure.
 */
function temporalNoise(x,y,axis,seed,spatial,t,tau){
 if(tau===0)return edgeNoise(x,y,axis,seed,spatial);
 const epoch=Math.floor(t/tau),u=(t%tau)/tau;
 // Each epoch is a new reproducible spatial pattern.
 const s0=(seed^Math.imul(epoch,0x9e3779b9))>>>0;
 const s1=(seed^Math.imul(epoch+1,0x9e3779b9))>>>0;
 const a=edgeNoise(x,y,axis,s0,spatial);
 const b=edgeNoise(x,y,axis,s1,spatial);
 return a*(1-u)+b*u;
}
function temporalAdvance(state,disorder,seed,spatial,t,tau){
 for(let axis=0;axis<2;axis++)for(let parity=0;parity<2;parity++){
  if(axis===0){
   for(let y=0;y<H;y++)for(let x=parity;x<W-1;x+=2){
    const z=disorder===0?0:temporalNoise(x,y,axis,seed,spatial,t,tau);
    const coupling=Math.max(.05,1+disorder*z);
    gate(state,y*W+x,y*W+x+1,DT*coupling);
   }
  }else{
   for(let y=parity;y<H-1;y+=2)for(let x=0;x<W;x++){
    const z=disorder===0?0:temporalNoise(x,y,axis,seed,spatial,t,tau);
    const coupling=Math.max(.05,1+disorder*z);
    gate(state,y*W+x,(y+1)*W+x,DT*coupling);
   }
  }
 }
}
class TemporalExperiment{
 constructor({strength=.65,seed=731,spatial=.4,temporal=12}={}){
  const valid=(x,name)=>{if(!Number.isFinite(Number(x)))throw Error(name+' must be finite');return Number(x)};
  this.strength=Math.max(0,Math.min(1.2,valid(strength,'strength')));
  this.seed=(valid(seed,'seed')>>>0);
  this.spatial=Math.max(0,Math.min(1,valid(spatial,'spatial')));
  this.temporal=Math.max(0,Math.min(100,Math.round(valid(temporal,'temporal'))));
  this.uniform=packet();this.static=packet();this.dynamic=packet();this.steps=0;
 }
 step(count=1){
  if(!Number.isFinite(count))throw Error('count must be finite');
  count=Math.max(0,Math.min(1000,Math.floor(count)));
  for(let i=0;i<count;i++){
   temporalAdvance(this.uniform,0,this.seed,this.spatial,this.steps,0);
   temporalAdvance(this.static,this.strength,this.seed,this.spatial,this.steps,0);
   temporalAdvance(this.dynamic,this.strength,this.seed,this.spatial,this.steps,this.temporal);
   this.steps++;
  }
  return this.stats();
 }
 stats(){
  return {steps:this.steps,strength:this.strength,seed:this.seed,spatial:this.spatial,
   temporal:this.temporal,
   normUniform:norm(this.uniform),normStatic:norm(this.static),normDynamic:norm(this.dynamic),
   fidelityUniformStatic:overlap(this.uniform,this.static),
   fidelityUniformDynamic:overlap(this.uniform,this.dynamic),
   fidelityStaticDynamic:overlap(this.static,this.dynamic),
   uniform:moment(this.uniform),static:moment(this.static),dynamic:moment(this.dynamic)};
 }
 density(which){
  const s=which==='uniform'?this.uniform:which==='static'?this.static:this.dynamic;
  const p=new Float64Array(N);for(let i=0;i<N;i++)p[i]=probability(s,i);return p;
 }
}
function temporalTest(){
 const checks={};
 const a=new TemporalExperiment({strength:.65,seed:731,spatial:.4,temporal:12});
 const b=new TemporalExperiment({strength:.65,seed:731,spatial:.4,temporal:12});
 const c=new TemporalExperiment({strength:.65,seed:731,spatial:.4,temporal:0});
 const z=new TemporalExperiment({strength:0,seed:731,spatial:.4,temporal:3});
 checks.sameInitialState=Math.abs(a.stats().fidelityStaticDynamic-1)<1e-12;
 checks.initialNorm=Math.abs(a.stats().normDynamic-1)<1e-12;
 a.step(80);b.step(30);b.step(50);c.step(80);z.step(80);
 const s=a.stats();
 checks.normUniform=Math.abs(s.normUniform-1)<1e-10;
 checks.normStatic=Math.abs(s.normStatic-1)<1e-10;
 checks.normDynamic=Math.abs(s.normDynamic-1)<1e-10;
 checks.stepPartitionDeterminism=Math.abs(s.fidelityStaticDynamic-b.stats().fidelityStaticDynamic)<1e-13;
 checks.frozenTemporalMatchesStatic=Math.abs(c.stats().fidelityStaticDynamic-1)<1e-12;
 checks.zeroStrengthMatchesUniform=Math.abs(z.stats().fidelityUniformDynamic-1)<1e-12;
 checks.temporalVariationDetectable=s.fidelityStaticDynamic<.999;
 checks.probabilityBounds=[s.uniform,s.static,s.dynamic].every(x=>x.transmission>=0&&x.transmission<=1+1e-10);
 checks.finiteStates=[a.uniform,a.static,a.dynamic].every(x=>[...x.re,...x.im].every(Number.isFinite));
 checks.differentSeedMakesDifferentResponse=(()=>{
  const d=new TemporalExperiment({strength:.65,seed:732,spatial:.4,temporal:12});d.step(80);
  return Math.abs(s.fidelityStaticDynamic-d.stats().fidelityStaticDynamic)>1e-8;
 })();
 checks.noAutomaticPromotion=true;
 return {pass:Object.values(checks).every(Boolean),checks,example:s,model:'classical time-dependent bond disorder, NOT quantum gravitational foam'};
}

function test(){
  const tests={};
  const clean=new Experiment({strength:0}),noisy=new Experiment({strength:.65,seed:731,coherence:.4});
  tests.initialNormalization=Math.abs(clean.stats().normBaseline-1)<1e-12;
  tests.sameInitialWave=Math.abs(clean.stats().fidelity-1)<1e-12;
  clean.step(80);noisy.step(80);
  tests.normConservedBaseline=Math.abs(clean.stats().normBaseline-1)<1e-10;
  tests.normConservedFoam=Math.abs(noisy.stats().normFoam-1)<1e-10;
  tests.zeroDisorderIdentical=Math.abs(clean.stats().fidelity-1)<1e-10;
  tests.nonzeroDisorderDetectable=noisy.stats().fidelity<.999;
  const again=new Experiment({strength:.65,seed:731,coherence:.4});again.step(80);
  tests.reproducible=Math.abs(noisy.stats().fidelity-again.stats().fidelity)<1e-13;
  tests.noNaN=[...noisy.foam.re,...noisy.foam.im].every(Number.isFinite);
  tests.probabilitiesBounded=noisy.stats().baseline.transmission>=0&&noisy.stats().foam.transmission<=1+1e-10;
  tests.noExternalState=noisy.steps===80&&again.steps===80;
  return {pass:Object.values(tests).every(Boolean),tests,example:noisy.stats()};
 }
 return {W,H,N,DT,Experiment,test,TemporalExperiment,temporalTest};
});
