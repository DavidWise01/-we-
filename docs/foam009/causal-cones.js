/* FOAM-009 · Exact circuit causal cones versus coordinate distance · .dlw
 * Fixed 48x48 node positions; single-site quantum initial state.
 * At every time step: four disjoint matching layers. A node can enter
 * the exact circuit influence cone only through an active two-site gate.
 * This computes a FINITE CIRCUIT CAUSAL CONE, not a relativistic light cone.
 * Long links are prescribed nonlocal gates; no superluminal-physics claim.
 */
(function(root,factory){const api=factory();
 if(typeof module==='object'&&module.exports)module.exports=api;
 root.FoamCausality=api;
})(typeof globalThis!=='undefined'?globalThis:this,function(){
'use strict';
const L=48,N=L*L,DT=.18,ORIGIN=24*L+11,MODES=Object.freeze(['fixed','local','shortcut']);
function hash(a,b,c,seed){
 let v=(Math.imul(a+1,0x9e3779b1)^Math.imul(b+1,0x85ebca6b)^Math.imul(c+1,0xc2b2ae35)^seed)>>>0;
 v=Math.imul(v^(v>>>16),0x7feb352d);v=Math.imul(v^(v>>>15),0x846ca68b);
 return ((v^(v>>>16))>>>0)/4294967296;
}
function distance(a,b){return Math.hypot(a%L-b%L,Math.floor(a/L)-Math.floor(b/L))}
function pairs(axis,parity){
 const out=[];
 if(axis===0)for(let y=0;y<L;y++)for(let x=parity;x<L-1;x+=2)out.push([y*L+x,y*L+x+1]);
 else for(let y=parity;y<L-1;y+=2)for(let x=0;x<L;x++)out.push([y*L+x,(y+1)*L+x]);
 return out;
}
const BASE=Object.freeze([pairs(0,0),pairs(0,1),pairs(1,0),pairs(1,1)]);
function matching(mode,idx,step,rate,seed,interval){
 if(!MODES.includes(mode))throw Error('invalid mode');
 const m=BASE[idx].map(p=>[...p]);let swaps=0;
 if(mode!=='fixed'&&rate>0){
  const epoch=Math.floor(step/interval),salt=(seed^Math.imul(epoch+1,0x9e3779b9)^Math.imul(idx+1,0x85ebca6b))>>>0;
  const half=Math.floor(m.length/2);
  for(let j=0;j<half;j++){
   const i=mode==='local'?2*j:j,k=mode==='local'?2*j+1:j+half;
   if(k>=m.length||hash(j,epoch,idx,salt)>=rate)continue;
   const a=m[i],b=m[k];
   if(mode==='local'&&(distance(a[0],b[1])>3.001||distance(b[0],a[1])>3.001))continue;
   [a[1],b[1]]=[b[1],a[1]];swaps+=2;
  }
 }
 let maxLink=0,longLinks=0;
 for(const [a,b] of m){const length=distance(a,b);maxLink=Math.max(maxLink,length);if(length>3.001)longLinks++}
 return {pairs:m,swaps,maxLink,longLinks};
}
function initial(){const re=new Float64Array(N),im=new Float64Array(N);re[ORIGIN]=1;return {re,im}}
function gate(s,a,b){
 const c=Math.cos(DT),t=Math.sin(DT),ar=s.re[a],ai=s.im[a],br=s.re[b],bi=s.im[b];
 s.re[a]=c*ar+t*bi;s.im[a]=c*ai-t*br;s.re[b]=c*br+t*ai;s.im[b]=c*bi-t*ar;
}
function norm(s){let sum=0;for(let i=0;i<N;i++)sum+=s.re[i]*s.re[i]+s.im[i]*s.im[i];return sum}
function metrics(s,reach,cutoff){
 let massOutsideCone=0,massFar=0,massNear=0,meanRadius=0,maxOccupied=0,reachable=0,maxReachRadius=0;
 for(let i=0;i<N;i++){
  const p=s.re[i]*s.re[i]+s.im[i]*s.im[i],r=distance(i,ORIGIN);
  if(!reach[i])massOutsideCone+=p;else{reachable++;maxReachRadius=Math.max(maxReachRadius,r)}
  if(r>cutoff)massFar+=p;else massNear+=p;
  meanRadius+=p*r;if(p>1e-18)maxOccupied=Math.max(maxOccupied,r);
 }
 return {norm:norm(s),massOutsideCone,massFar,massNear,meanRadius,maxOccupied,reachable,maxReachRadius};
}
class Experiment{
 constructor({rate=.55,seed=731,interval=8,cutoff=8}={}){
  if(!Number.isFinite(rate)||rate<0||rate>1||!Number.isInteger(seed)||
   !Number.isInteger(interval)||interval<1||interval>100||!Number.isFinite(cutoff)||cutoff<0||cutoff>60)
   throw Error('invalid controls');
  this.rate=rate;this.seed=seed>>>0;this.interval=interval;this.cutoff=cutoff;this.steps=0;
  this.states={};this.cones={};this.last={};
  for(const mode of MODES){this.states[mode]=initial();this.cones[mode]=new Uint8Array(N);this.cones[mode][ORIGIN]=1;
   this.last[mode]={swaps:0,longLinks:0,maxLink:1}}
 }
 step(count=1){
  if(!Number.isInteger(count)||count<0||count>100)throw Error('invalid step count');
  for(let t=0;t<count;t++){
   for(const mode of MODES){
    let swaps=0,longLinks=0,maxLink=0;
    const state=this.states[mode],cone=this.cones[mode];
    for(let idx=0;idx<4;idx++){
     const layer=matching(mode,idx,this.steps,this.rate,this.seed,this.interval);
     swaps+=layer.swaps;longLinks+=layer.longLinks;maxLink=Math.max(maxLink,layer.maxLink);
     for(const [a,b] of layer.pairs){
      gate(state,a,b);
      if(cone[a]||cone[b]){cone[a]=1;cone[b]=1}
     }
    }
    this.last[mode]={swaps,longLinks,maxLink};
   }
   this.steps++;
  }
  return this.stats();
 }
 stats(){const states={};for(const mode of MODES){
  states[mode]={...metrics(this.states[mode],this.cones[mode],this.cutoff),...this.last[mode]};
 }
 return {steps:this.steps,rate:this.rate,seed:this.seed,interval:this.interval,cutoff:this.cutoff,
  states,unitaryGatesPerStep:BASE.reduce((a,x)=>a+x.length,0),
  interpretation:'Exact circuit influence cones, NOT relativistic light cones',
  physicalActions:0,quantumGravityEvidence:false};
 }
 density(mode){if(!MODES.includes(mode))throw Error('invalid mode');const state=this.states[mode],d=new Float64Array(N);
  for(let i=0;i<N;i++)d[i]=state.re[i]*state.re[i]+state.im[i]*state.im[i];return d}
 cone(mode){if(!MODES.includes(mode))throw Error('invalid mode');return new Uint8Array(this.cones[mode])}
}
function test(){
 const checks={};
 const a=new Experiment({rate:.55,seed:731,interval:8,cutoff:8});
 const b=new Experiment({rate:.55,seed:731,interval:8,cutoff:8});
 const zero=new Experiment({rate:0,seed:731,interval:8,cutoff:8});
 checks.initialNorm=MODES.every(m=>Math.abs(a.stats().states[m].norm-1)<1e-12);
 checks.singleSiteInitial=MODES.every(m=>a.stats().states[m].reachable===1);
 checks.validMatching=MODES.every(mode=>[0,1,2,3].every(idx=>{
  const pairs=matching(mode,idx,2,.65,731,8).pairs,visited=new Set();
  for(const [x,y] of pairs){if(x===y||visited.has(x)||visited.has(y))return false;visited.add(x);visited.add(y)}
  return visited.size===pairs.length*2;
 }));
 checks.localMaxLink=[0,1,2,3].every(idx=>matching('local',idx,2,.9,731,8).maxLink<=3.001);
 checks.shortcutHasLongLinks=[0,1,2,3].some(idx=>matching('shortcut',idx,2,.6,731,8).longLinks>0);
 a.step(8);b.step(3);b.step(5);zero.step(8);
 const s=a.stats();
 checks.normPreserved=MODES.every(mode=>Math.abs(s.states[mode].norm-1)<1e-10);
 checks.outsideConeExactlyZero=MODES.every(mode=>s.states[mode].massOutsideCone===0);
 checks.coneNonempty=MODES.every(mode=>s.states[mode].reachable>=1);
 checks.stepPartitionDeterminism=JSON.stringify(s)===JSON.stringify(b.stats());
 checks.zeroRewiringSameState=(()=>{
  const z=zero.stats();return Math.abs(z.states.fixed.meanRadius-z.states.local.meanRadius)<1e-13&&
   Math.abs(z.states.fixed.meanRadius-z.states.shortcut.meanRadius)<1e-13;
 })();
 checks.fixedConeRadiusBound=s.states.fixed.maxReachRadius<=4*s.steps+1e-10;
 checks.localConeRadiusBound=s.states.local.maxReachRadius<=12*s.steps+1e-10;
 checks.shortcutExceedsFixedBound=s.states.shortcut.maxReachRadius>4*s.steps;
 checks.nonlocalTailEnhancement=s.states.shortcut.massFar>s.states.fixed.massFar;
 checks.farMassBound=MODES.every(mode=>s.states[mode].massFar>=0&&s.states[mode].massFar<=1+1e-10);
 checks.coneMonotone=(()=>{
  const c=new Experiment();c.step(4);const prior=Object.fromEntries(MODES.map(m=>[m,c.cone(m)]));
  c.step(4);return MODES.every(m=>prior[m].every((v,i)=>!v||c.cone(m)[i]===1));
 })();
 checks.noActuation=s.physicalActions===0&&!s.quantumGravityEvidence;
 return {pass:Object.values(checks).every(Boolean),checks,example:s};
}
return {L,N,DT,ORIGIN,MODES,matching,Experiment,test};
});
