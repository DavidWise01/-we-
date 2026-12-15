/* FOAM-007 · rewired-connectivity quantum walk · .dlw
 * Fixed-size 48x48 graph. In each disjoint bond layer, seeded endpoint
 * swaps alter edges while preserving a perfect matching and exact 2x2
 * unitary gates. This is synthetic graph rewiring, not quantum gravity.
 * Underlying node positions are fixed. No actuator, no claim of spacetime.
 */
(function(root,factory){const api=factory();if(typeof module==='object'&&module.exports)module.exports=api;root.FoamConnectivity=api;})(typeof globalThis!=='undefined'?globalThis:this,function(){
'use strict';
const L=48,N=L*L,DT=.18;
function hash(a,b,c,seed){
 let z=(Math.imul(a+1,0x9e3779b1)^Math.imul(b+1,0x85ebca6b)^Math.imul(c+1,0xc2b2ae35)^seed)>>>0;
 z=Math.imul(z^(z>>>16),0x7feb352d);z=Math.imul(z^(z>>>15),0x846ca68b);return ((z^(z>>>16))>>>0)/4294967296;
}
function packet(){
 const re=new Float64Array(N),im=new Float64Array(N);let norm=0;
 for(let y=0;y<L;y++)for(let x=0;x<L;x++){
  const i=y*L+x,amp=Math.exp(-((x-11)**2+(y-24)**2)/100),phase=.82*x+.08*y;
  re[i]=amp*Math.cos(phase);im[i]=amp*Math.sin(phase);norm+=amp*amp;
 }const f=1/Math.sqrt(norm);for(let i=0;i<N;i++){re[i]*=f;im[i]*=f}
 return {re,im};
}
function gates(axis,parity){
 const pairs=[];
 if(axis===0)for(let y=0;y<L;y++)for(let x=parity;x<L-1;x+=2)pairs.push([y*L+x,y*L+x+1]);
 else for(let y=parity;y<L-1;y+=2)for(let x=0;x<L;x++)pairs.push([y*L+x,(y+1)*L+x]);
 return pairs;
}
const LAYERS=Object.freeze([gates(0,0),gates(0,1),gates(1,0),gates(1,1)]);
function distance(a,b){
 const dx=(a%L)-(b%L),dy=Math.floor(a/L)-Math.floor(b/L);
 return Math.hypot(dx,dy);
}
function matching(axis,parity,time,rate,seed,interval){
 const idx=axis*2+parity,base=LAYERS[idx],pairs=base.map(p=>[...p]);
 if(rate===0)return {pairs,rewired:0,longLinks:0};
 const epoch=Math.floor(time/interval),salt=(seed^Math.imul(epoch+1,0x9e3779b9)^Math.imul(idx+1,0x85ebca6b))>>>0;
 let rewired=0;
 // Deterministic disjoint 2-pair endpoint swaps.
 for(let j=0;j+1<pairs.length;j+=2){
  if(hash(j,epoch,idx,salt)>=rate)continue;
  const a=pairs[j][1],b=pairs[j+1][1];
  pairs[j][1]=b;pairs[j+1][1]=a;rewired+=2;
 }
 let longLinks=0;for(const [a,b] of pairs)if(distance(a,b)>1.01)longLinks++;
 return {pairs,rewired,longLinks};
}
function gate(s,a,b,theta){
 const c=Math.cos(theta),t=Math.sin(theta);
 const ar=s.re[a],ai=s.im[a],br=s.re[b],bi=s.im[b];
 s.re[a]=c*ar+t*bi;s.im[a]=c*ai-t*br;s.re[b]=c*br+t*ai;s.im[b]=c*bi-t*ar;
}
function update(s,time,rate,seed,interval){
 let rewired=0,longLinks=0;
 for(let axis=0;axis<2;axis++)for(let parity=0;parity<2;parity++){
  const m=matching(axis,parity,time,rate,seed,interval);rewired+=m.rewired;longLinks+=m.longLinks;
  for(const [a,b] of m.pairs)gate(s,a,b,DT);
 }
 return {rewired,longLinks};
}
function metric(s){
 let norm=0,edge=0,xMean=0,yMean=0,spread=0;
 for(let y=0;y<L;y++)for(let x=0;x<L;x++){
  const i=y*L+x,p=s.re[i]**2+s.im[i]**2;norm+=p;xMean+=x*p;yMean+=y*p;
  if(x<3||y<3||x>=L-3||y>=L-3)edge+=p;
 }
 xMean/=norm;yMean/=norm;
 for(let y=0;y<L;y++)for(let x=0;x<L;x++){
  const i=y*L+x,p=s.re[i]**2+s.im[i]**2;
  spread+=p*((x-xMean)**2+(y-yMean)**2);
 }
 return {norm,edge,spread,xMean,yMean};
}
function overlap(a,b){
 let r=0,q=0;for(let i=0;i<N;i++){
  r+=a.re[i]*b.re[i]+a.im[i]*b.im[i];
  q+=a.re[i]*b.im[i]-a.im[i]*b.re[i];
 }return Math.min(1,r*r+q*q);
}
function validate(config){
 const rate=Number(config.rate??.4),seed=Number(config.seed??731),interval=Number(config.interval??8);
 if(!Number.isFinite(rate)||rate<0||rate>1||!Number.isInteger(seed)||!Number.isInteger(interval)||interval<1||interval>100)
  throw Error('invalid rewiring controls');
 return {rate,seed:seed>>>0,interval};
}
class Experiment{
 constructor(config={}){const p=validate(config);
  Object.assign(this,p);this.fixed=packet();this.rewired=packet();this.steps=0;
  this.last={rewired:0,longLinks:0};this.cumulativeRewired=0;
 }
 step(n=1){
  if(!Number.isInteger(n)||n<0||n>1000)throw Error('invalid number of steps');
  for(let i=0;i<n;i++){
   update(this.fixed,this.steps,0,this.seed,this.interval);
   this.last=update(this.rewired,this.steps,this.rate,this.seed,this.interval);
   this.cumulativeRewired+=this.last.rewired;this.steps++;
  }
  return this.stats();
 }
 stats(){return {steps:this.steps,rate:this.rate,seed:this.seed,interval:this.interval,
  fidelity:overlap(this.fixed,this.rewired),fixed:metric(this.fixed),rewired:metric(this.rewired),
  rewiredBondsLast:this.last.rewired,longLinksLast:this.last.longLinks,
  cumulativeRewiredBonds:this.cumulativeRewired,physicalActions:0};}
 density(which){const s=which==='fixed'?this.fixed:this.rewired,d=new Float64Array(N);
  for(let i=0;i<N;i++)d[i]=s.re[i]**2+s.im[i]**2;return d;}
}
function test(){
 const checks={};const a=new Experiment({rate:.55,seed:731,interval:8}),b=new Experiment({rate:.55,seed:731,interval:8});
 const zero=new Experiment({rate:0,seed:731,interval:8});
 checks.normalizedInitial=Math.abs(a.stats().fixed.norm-1)<1e-12&&Math.abs(a.stats().rewired.norm-1)<1e-12;
 checks.initiallyIdentical=Math.abs(a.stats().fidelity-1)<1e-12;
 checks.validMatchings=(()=>{
  for(let k=0;k<4;k++){const m=matching(Math.floor(k/2),k%2,2,.75,731,8);
   const visited=new Set();for(const [x,y] of m.pairs){if(x===y||visited.has(x)||visited.has(y))return false;visited.add(x);visited.add(y)}
   if(visited.size!==LAYERS[k].length*2)return false;
  }return true;
 })();
 a.step(64);b.step(24);b.step(40);zero.step(64);
 const s=a.stats();
 checks.fixedNorm=Math.abs(s.fixed.norm-1)<1e-10;
 checks.rewiredNorm=Math.abs(s.rewired.norm-1)<1e-10;
 checks.zeroRateIdentity=Math.abs(zero.stats().fidelity-1)<1e-10;
 checks.rewiringOccurred=s.cumulativeRewiredBonds>0;
 checks.fidelityDifference=s.fidelity<.9999;
 checks.stepPartitionReproducible=JSON.stringify(s)===JSON.stringify(b.stats());
 checks.probabilityBounded=s.fixed.edge>=0&&s.fixed.edge<=1+1e-10&&s.rewired.edge>=0&&s.rewired.edge<=1+1e-10;
 checks.finiteNumbers=[...a.rewired.re,...a.rewired.im].every(Number.isFinite);
 checks.rewiringIntervalsMatter=(()=>{
  const c=new Experiment({rate:.55,seed:731,interval:1});c.step(64);
  return Math.abs(c.stats().fidelity-s.fidelity)>1e-8;
 })();
 checks.noActuation=s.physicalActions===0;
 return {pass:Object.values(checks).every(Boolean),checks,example:s};
}
return {L,N,DT,LAYERS,matching,Experiment,test};
});
