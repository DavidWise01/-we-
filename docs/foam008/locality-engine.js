/* FOAM-008 · local versus long-range graph rewiring · .dlw
 * Fixed 48×48 node positions; time-dependent disjoint matchings.
 * Local mode swaps adjacent pair endpoints only when both new link
 * lengths <= 3 sites. Shortcut mode swaps distant pair endpoints.
 * The exact two-site gates stay unitary for every new matching.
 * Graph shortest paths are snapshots of aggregated four-layer edges,
 * NOT causal propagation speeds or spacetime geodesics.
 * Synthetic dimensionless graph dynamics, not quantum gravity.
 */
(function(root,factory){
 const api=factory();
 if(typeof module==='object'&&module.exports)module.exports=api;
 root.FoamLocality=api;
})(typeof globalThis!=='undefined'?globalThis:this,function(){
 'use strict';
 const L=48,N=L*L,DT=.18,MODES=Object.freeze(['fixed','local','shortcut']);
 function hash(a,b,c,seed){
  let v=(Math.imul(a+1,0x9e3779b1)^Math.imul(b+1,0x85ebca6b)^Math.imul(c+1,0xc2b2ae35)^seed)>>>0;
  v=Math.imul(v^(v>>>16),0x7feb352d);v=Math.imul(v^(v>>>15),0x846ca68b);
  return ((v^(v>>>16))>>>0)/4294967296;
 }
 function packet(){
  const re=new Float64Array(N),im=new Float64Array(N);let total=0;
  for(let y=0;y<L;y++)for(let x=0;x<L;x++){
   const i=y*L+x,amp=Math.exp(-((x-11)**2+(y-24)**2)/100),p=.82*x+.08*y;
   re[i]=amp*Math.cos(p);im[i]=amp*Math.sin(p);total+=amp*amp;
  }
  const scale=1/Math.sqrt(total);
  for(let i=0;i<N;i++){re[i]*=scale;im[i]*=scale}
  return {re,im};
 }
 function base(axis,parity){
  const pairs=[];
  if(axis===0)for(let y=0;y<L;y++)for(let x=parity;x<L-1;x+=2)pairs.push([y*L+x,y*L+x+1]);
  else for(let y=parity;y<L-1;y+=2)for(let x=0;x<L;x++)pairs.push([y*L+x,(y+1)*L+x]);
  return pairs;
 }
 const BASE=[base(0,0),base(0,1),base(1,0),base(1,1)];
 function length(a,b){return Math.hypot(a%L-b%L,Math.floor(a/L)-Math.floor(b/L))}
 function layer(mode,idx,step,rate,seed,interval){
  const pairs=BASE[idx].map(p=>[...p]);
  if(mode==='fixed'||rate===0)return {pairs,swapped:0,long:0,meanLength:1};
  const epoch=Math.floor(step/interval);
  const salt=(seed^Math.imul(epoch+1,0x9e3779b9)^Math.imul(idx+1,0x85ebca6b))>>>0;
  let swapped=0;
  const half=Math.floor(pairs.length/2);
  for(let j=0;j<half;j++){
   const k=mode==='local'?2*j+1:j+half;
   const i=mode==='local'?2*j:j;
   if(k>=pairs.length||hash(j,epoch,idx,salt)>=rate)continue;
   const a=pairs[i],b=pairs[k],na=a[0],nb=b[0];
   if(mode==='local'&&(length(na,b[1])>3.001||length(nb,a[1])>3.001))continue;
   [a[1],b[1]]=[b[1],a[1]];swapped+=2;
  }
  let long=0,sum=0;
  for(const [a,b] of pairs){const d=length(a,b);sum+=d;if(d>3.001)long++}
  return {pairs,swapped,long,meanLength:sum/pairs.length};
 }
 function coupling(s,a,b){
  const c=Math.cos(DT),t=Math.sin(DT);
  const ar=s.re[a],ai=s.im[a],br=s.re[b],bi=s.im[b];
  s.re[a]=c*ar+t*bi;s.im[a]=c*ai-t*br;
  s.re[b]=c*br+t*ai;s.im[b]=c*bi-t*ar;
 }
 function advance(s,mode,time,rate,seed,interval){
  let swapped=0,long=0,lengthSum=0,links=0;
  for(let idx=0;idx<4;idx++){
   const e=layer(mode,idx,time,rate,seed,interval);
   for(const [a,b] of e.pairs)coupling(s,a,b);
   swapped+=e.swapped;long+=e.long;lengthSum+=e.meanLength*e.pairs.length;links+=e.pairs.length;
  }
  return {swapped,long,meanLength:lengthSum/links,links};
 }
 function norm(s){let n=0;for(let i=0;i<N;i++)n+=s.re[i]*s.re[i]+s.im[i]*s.im[i];return n}
 function probability(s,i){return s.re[i]*s.re[i]+s.im[i]*s.im[i]}
 function spread(s){
  let normSum=0,x=0,y=0,edge=0,tail=0,variance=0;
  const x0=11,y0=24;
  for(let j=0;j<L;j++)for(let i=0;i<L;i++){
   const p=probability(s,j*L+i);normSum+=p;x+=i*p;y+=j*p;
   if(i<3||j<3||i>=L-3||j>=L-3)edge+=p;
   if(Math.hypot(i-x0,j-y0)>16)tail+=p;
  }
  x/=normSum;y/=normSum;
  for(let j=0;j<L;j++)for(let i=0;i<L;i++)variance+=probability(s,j*L+i)*((i-x)**2+(j-y)**2);
  return {norm:normSum,spread:variance,x,y,edge,tail};
 }
 function overlap(a,b){
  let re=0,im=0;
  for(let i=0;i<N;i++){re+=a.re[i]*b.re[i]+a.im[i]*b.im[i];im+=a.re[i]*b.im[i]-a.im[i]*b.re[i]}
  return Math.min(1,re*re+im*im);
 }
 function pathStats(mode,step,rate,seed,interval){
  const adjacency=Array.from({length:N},()=>[]);
  let links=0,linkSum=0,long=0;
  for(let idx=0;idx<4;idx++){
   const e=layer(mode,idx,step,rate,seed,interval);
   for(const [a,b] of e.pairs){
    adjacency[a].push(b);adjacency[b].push(a);links++;
    const d=length(a,b);linkSum+=d;if(d>3.001)long++;
   }
  }
  const root=24*L+11,dist=new Int32Array(N).fill(-1),queue=new Int32Array(N);
  let head=0,tail=1;queue[0]=root;dist[root]=0;let sum=0,max=0;
  while(head<tail){
   const u=queue[head++],d=dist[u];sum+=d;max=Math.max(max,d);
   for(const v of adjacency[u])if(dist[v]<0){dist[v]=d+1;queue[tail++]=v}
  }
  return {reachable:tail,reachableFraction:tail/N,
   meanGraphDistance:sum/tail,maxGraphDistance:max,meanEuclideanLinkLength:linkSum/links,
   longLinks:long,linkCount:links};
 }
 class Experiment{
  constructor({rate=.55,seed=731,interval=8}={}){
   if(!Number.isFinite(rate)||rate<0||rate>1||!Number.isInteger(seed)||
      !Number.isInteger(interval)||interval<1||interval>100)throw Error('invalid experiment parameters');
   this.rate=rate;this.seed=seed>>>0;this.interval=interval;this.steps=0;
   this.states={fixed:packet(),local:packet(),shortcut:packet()};
   this.last={fixed:null,local:null,shortcut:null};
  }
  step(n=1){
   if(!Number.isInteger(n)||n<0||n>1000)throw Error('invalid step count');
   for(let j=0;j<n;j++){
    for(const mode of MODES)this.last[mode]=advance(this.states[mode],mode,this.steps,this.rate,this.seed,this.interval);
    this.steps++;
   }
   return this.stats();
  }
  stats(){
   return {steps:this.steps,rate:this.rate,seed:this.seed,interval:this.interval,
    fidelityFixedLocal:overlap(this.states.fixed,this.states.local),
    fidelityFixedShortcut:overlap(this.states.fixed,this.states.shortcut),
    fidelityLocalShortcut:overlap(this.states.local,this.states.shortcut),
    fixed:spread(this.states.fixed),local:spread(this.states.local),shortcut:spread(this.states.shortcut),
    localEdges:this.last.local,shortcutEdges:this.last.shortcut,physicalActions:0};
  }
  topology(mode){if(!MODES.includes(mode))throw Error('unknown mode');
   return pathStats(mode,Math.max(0,this.steps-1),this.rate,this.seed,this.interval)}
  density(mode){if(!MODES.includes(mode))throw Error('unknown mode');
   const d=new Float64Array(N);for(let i=0;i<N;i++)d[i]=probability(this.states[mode],i);return d}
 }
 function test(){
  const checks={};
  const a=new Experiment(),b=new Experiment(),zero=new Experiment({rate:0});
  checks.sameInitialStates=Math.abs(a.stats().fidelityFixedLocal-1)<1e-12&&Math.abs(a.stats().fidelityFixedShortcut-1)<1e-12;
  checks.initialNorm=Math.abs(a.stats().fixed.norm-1)<1e-12;
  checks.disjointMatching=MODES.every(mode=>[0,1,2,3].every(idx=>{
   const pairs=layer(mode,idx,3,.6,731,8).pairs,seen=new Set();
   for(const [u,v] of pairs){if(u===v||seen.has(u)||seen.has(v))return false;seen.add(u);seen.add(v)}
   return seen.size===pairs.length*2;
  }));
  checks.localLinkBound=[0,1,2,3].every(idx=>layer('local',idx,3,1,731,8).pairs.every(p=>length(...p)<=3.001));
  checks.shortcutsExist=[0,1,2,3].some(idx=>layer('shortcut',idx,3,.55,731,8).long>0);
  a.step(48);b.step(18);b.step(30);zero.step(48);
  const s=a.stats();
  checks.fixedNorm=Math.abs(s.fixed.norm-1)<1e-10;
  checks.localNorm=Math.abs(s.local.norm-1)<1e-10;
  checks.shortcutNorm=Math.abs(s.shortcut.norm-1)<1e-10;
  checks.zeroRewiringIdentity=Math.abs(zero.stats().fidelityFixedLocal-1)<1e-10&&Math.abs(zero.stats().fidelityFixedShortcut-1)<1e-10;
  checks.reproducible=JSON.stringify(a.stats())===JSON.stringify(b.stats());
  checks.distinctResponses=s.fidelityFixedShortcut<.999&&s.fidelityFixedLocal<.999;
  const top={fixed:a.topology('fixed'),local:a.topology('local'),shortcut:a.topology('shortcut')};
  checks.connected=Object.values(top).every(t=>t.reachableFraction===1);
  checks.shortcutPathCompression=top.shortcut.meanGraphDistance<top.fixed.meanGraphDistance;
  checks.localNoLongLinks=top.local.longLinks===0;
  checks.longLinksPresent=top.shortcut.longLinks>0;
  checks.probabilityTailBound=MODES.every(mode=>s[mode].tail>=0&&s[mode].tail<=1+1e-10);
  checks.finiteMeasures=Object.values(top).every(t=>Number.isFinite(t.meanGraphDistance)&&Number.isFinite(t.meanEuclideanLinkLength));
  checks.noActuation=s.physicalActions===0;
  return {pass:Object.values(checks).every(Boolean),checks,stats:s,topology:top};
 }
 return {L,N,DT,MODES,layer,pathStats,Experiment,test};
});
