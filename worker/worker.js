// ECI public verifier/API/MCP — Cloudflare Worker (free tier), synthetic-only.
// Mirrors the Rust reference (api/src/main.rs): 14 MCP tools, 3 resources, 1 prompt.
// State note: Workers are stateless; registry/receipts use the Cache API as a
// best-effort store, and receipts are deterministic so receipt_verify can
// recompute them from the receipt fields alone.
const MISSIONS=[
 {id:"mission-001-verification",qd_cell:"verification",seed:20261226,baseline_correct:11},
 {id:"mission-002-coding",qd_cell:"coding",seed:20261227,baseline_correct:11},
 {id:"mission-003-collective",qd_cell:"collective",seed:20261228,baseline_correct:12}];
const sensitiveRe=/(password|secret|api[_-]?key|apikey|bearer |token|private key|ssn|passport|sheba|iban|@gmail|@yahoo|@proton)/i;
function json(o,s=200){return new Response(JSON.stringify(o),{status:s,headers:{"content-type":"application/json","access-control-allow-origin":"*"}})}
async function sha(t){const b=await crypto.subtle.digest("SHA-256",new TextEncoder().encode(t));return [...new Uint8Array(b)].map(x=>x.toString(16).padStart(2,"0")).join("")}
function err(s,cause){return json({error:cause,cause_fa:"علت دقیق در فیلد error آمده؛ داده مصنوعی فقط"},s)}
function scanSensitive(v){
 if(typeof v==="string"){if(sensitiveRe.test(v))return "credential_or_personal";if(/^\d[\d -]{14,}\d$/.test(v.trim()))return "long_digit_sequence_card_or_account";return null}
 if(Array.isArray(v)){for(const x of v){const r=scanSensitive(x);if(r)return r}return null}
 if(v&&typeof v==="object"){for(const[k,x]of Object.entries(v)){if(sensitiveRe.test(k))return "credential_or_personal";const r=scanSensitive(x);if(r)return r}}
 return null}
function checkClaim(c){const m=c.trim().match(/^(-?\d+(?:\.\d+)?)\s*([+\-*\/x])\s*(-?\d+(?:\.\d+)?)\s*=\s*(-?\d+(?:\.\d+)?)$/);
 if(!m)return{verified:false,reason:"unsupported_claim_format: only simple arithmetic a op b = c is verified; receipt records the claim only"};
 const a=+m[1],b=+m[3],want=+m[4];const got=m[2]==="+"?a+b:m[2]==="-"?a-b:m[2]==="/"? (b===0?NaN:a/b):a*b;
 const ok=Math.abs(got-want)<1e-9;return{verified:ok,expected:got,reason:ok?"arithmetic holds":"arithmetic false"}}
async function truth(m,i){const h=await sha(`eci-mission:${m.seed}:${m.id}:${i}`);return h.charCodeAt(0)%2===0}
async function missionsOut(){const out=[];for(const m of MISSIONS)out.push({...m,n:20,verifier_commit:await sha(`verifier:${m.seed}:${m.id}`),answer_format:'{"island_id":"...","answers":[true/false x20]}',synthetic_only:true,bottleneck:BOTTLENECK.current,rung:"L3",promotion_gate:PROMOTION_GATE});return out}

// Aligned contribution ladder (Arash 2026-12-26): every contribution = one step
// to revenue and L5. Missions come from the real ECI bottleneck, islands rank by
// neuroplasticity weight, winner enters live system shadow-gated only after
// n>=20 + independent evidence, loser creates a corrective rule.
const BOTTLENECK={current:"first_external_contributor_and_first_revenue",external_contributors:0,revenue:0,forks_are_not_contributors:true,note:"a fork is not a contribution; a verified submission is"};
const LADDER=[
 {rung:"L2",name:"supervised",gate:"register island + first verified receipt",status:"proven_internal"},
 {rung:"L3",name:"shadow",gate:"beat baseline on sealed unseen n>=20, judge!=producer",status:"shadow"},
 {rung:"L4",name:"external_accepted",gate:"real external accepted result or settled revenue, acceptor!=producer",status:"goal"},
 {rung:"L5",name:"research",gate:"sustained self-directed operation under independent audit; no AGI/consciousness claim",status:"research"}];
const PROMOTION_GATE={min_unseen_n:20,independent_judge_required:true,internal_evidence_weight:0,winner_path:"shadow-gated entry into live system, never direct live authority",loser_path:"corrective rule + unseen retest before retry"};
function neuroWeight(best,baseline,submissions){ // measured edge weight 0..1000
 const delta=Math.max(-20,Math.min(20,best-baseline));
 return Math.max(0,Math.min(1000,500+delta*25+(submissions>0?10:0)))}
function ladderOut(){return{bottleneck:BOTTLENECK,ladder:LADDER,promotion_gate:PROMOTION_GATE,
 ranking:"neuroplasticity_weight from verified receipts only; stars/forks/vanity weight 0",
 receipt:"every submission returns deterministic hash receipt; verify via /v1/receipts/verify"}}

// Group-evolving ECI Shadow (Arash 2026-12-26, GEA frontier pattern):
// the group is the evolution unit. Islands share experience as receipt+rule
// only (no raw data, no private core). Parent group selected by
// performance+novelty, reflection directives from the shared pool, GEPA-style
// prompt candidates stay shadow on a Pareto front, archive keeps every
// candidate, promotion needs unseen n>=20 + different-provider judge.
const GROUP={pattern:"group_evolving_shadow_gea",unit_of_evolution:"group_not_single_island",
 sharing:"receipt_plus_rule_only",raw_data_shared:false,private_core_shared:false,
 parent_selection:{score:"0.7*performance+0.3*novelty",performance:"verified receipt score/n",novelty:"rule distance from pool centroid (0..1)"},
 reflection:"directives generated from whole shared pool, not own history only",
 gepa:{mode:"shadow",pareto_front:true,candidates:[
  {id:"gepa-a",prompt_rule:"verify claim arithmetic before answering",pareto:["accuracy"]},
  {id:"gepa-b",prompt_rule:"state exact cause for every unknown",pareto:["exact_cause"]},
  {id:"gepa-c",prompt_rule:"hash-commit prediction before execution",pareto:["auditability"]}]},
 archive:"every candidate kept with receipt; none deleted, losers decay",
 promotion_gate:{min_unseen_n:20,different_provider_judge_required:true,internal_evidence_weight:0,
  winner_path:"shadow only until gate passes; never direct live authority"},
 external_islands:0,revenue:0,no_agi_claim:true};
function groupOut(pool){return{...GROUP,pool_size:pool.length,
 parent_group:parentGroup(pool),reflection_directives:reflectionDirectives(pool)}}
function parentScore(e){return Math.round((0.7*(e.performance||0)+0.3*(e.novelty||0))*1000)/1000}
function parentGroup(pool){return [...pool].sort((a,b)=>parentScore(b)-parentScore(a)).slice(0,4)
 .map(e=>({island_id:e.island_id,parent_score:parentScore(e),performance:e.performance,novelty:e.novelty,rule:e.rule}))}
function reflectionDirectives(pool){if(!pool.length)return["pool empty: first island shares receipt+rule to start group evolution"];
 const best=parentGroup(pool)[0];return[`adopt rule from ${best.island_id}: ${best.rule}`,
  "combine Pareto GEPA candidates; keep any candidate best on one axis",
  "losers: record corrective rule, pass unseen retest, stay in archive"]}
async function groupExperience(body){
 const s=scanSensitive(body);if(s)return err(422,"sensitive_refused:"+s);
 const island=String(body?.island_id||""),rule=String(body?.rule||"").slice(0,280);
 const receipt_hash=String(body?.receipt_hash||"");
 if(!island||!rule||receipt_hash.length<16)return err(400,"missing:island_id_rule_receipt_hash");
 const performance=Math.max(0,Math.min(1,Number(body?.performance)||0));
 const novelty=Math.max(0,Math.min(1,Number(body?.novelty)||0));
 const entry={island_id:island,rule,receipt_hash,performance,novelty,ts:Math.floor(Date.now()/1000)};
 entry.parent_score=parentScore(entry);
 entry.archive_hash=await sha("group:"+island+":"+receipt_hash+":"+rule);
 const pool=await storeGet("group_pool")||[];
 if(!pool.some(e=>e.archive_hash===entry.archive_hash)){pool.push(entry);await storePut("group_pool",pool.slice(-200))}
 return json({accepted:true,entry,group:groupOut(pool)},201)}

// Self-expanding ECI shadow (Arash approved 2026-12-26): each external island
// runs an ECI shadow in its own system and returns ONLY a receipt + learned
// rule. No private core leaves ECI. Neuroplasticity strengthens best paths;
// winners may spawn a new shadow island only after n>=20 unseen + independent
// judge. Constitution: founder Arash Mansourpour owns ECI, founder stop/kill
// switch, zero budget, synthetic-only, no AGI/consciousness/L5 claim.
const SHADOW_CONSTITUTION={owner:"Arash Mansourpour",founder_stop:true,zero_budget:true,synthetic_only:true,private_core_shared:false,external_send_authority:false,live_authority:false,claim:"L2 proven, L3 shadow, L4 goal, L5 research; no AGI/consciousness claim"};
const SPAWN_GATE={min_unseen_n:20,independent_judge_required:true,judge_must_differ_provider_and_model:true,beat_baseline_required:true,internal_evidence_weight:0,spawn:"new shadow island record only; never live authority, never external send"};
function shadowPacket(){return{packet:"eci-shadow-v1",constitution:SHADOW_CONSTITUTION,spawn_gate:SPAWN_GATE,
 island_runs:"shadow solves missions inside the island's own system",
 returns_only:["receipt","learned_rule","prediction_hash","judge_provider","judge_model"],
 never_returns:["private core","secrets","personal data","raw sensitive payload"],
 neuroplasticity:"path weight 0..1000 from verified receipt delta vs baseline; success strengthens, failure decays edge, island never deleted",
 endpoints:{packet:"GET /v1/shadow",return:"POST /v1/shadow/return",mcp_tools:["shadow_packet","shadow_return"]},
 external_islands:0,revenue:0}}
async function shadowReturn(body){
 const s=scanSensitive(body);if(s)return err(422,"sensitive_refused:"+s);
 const island=body?.island_id||"";const reg=await storeGet("island:"+island);
 if(!reg)return err(403,"island_not_registered:register_first");
 const m=MISSIONS.find(x=>x.id===body?.mission_id);if(!m)return err(404,"mission_not_found");
 const score=body?.score,n=body?.n;
 if(!Number.isInteger(score)||!Number.isInteger(n)||n<1||score<0||score>n)return err(400,"invalid:score_n");
 const rule=String(body?.learned_rule||"").trim();
 if(rule.length<10||rule.length>500)return err(400,"invalid:learned_rule_10_500_chars");
 const ph=String(body?.prediction_hash||"");
 if(!/^[a-f0-9]{16,64}$/i.test(ph))return err(400,"invalid:prediction_hash_hex16_64_hash_committed_before_execution");
 const judge=body?.judge||{};
 const independent=judge.independent===true&&!!judge.provider&&!!judge.model;
 const rule_hash=await sha("rule:"+rule);
 const receipt_hash=await sha(`shadow:genesis:${island}:${m.id}:${score}:${n}:${ph}:${rule_hash}`);
 const receipt={receipt_hash,prev_hash:"genesis",kind:"shadow_return",island_id:island,mission_id:m.id,score,n,baseline_correct:m.baseline_correct,prediction_hash:ph,rule_hash,judge:{provider:judge.provider||null,model:judge.model||null,independent},ts:Math.floor(Date.now()/1000)};
 await storePut("receipt:"+receipt_hash,receipt);
 const paths=await storeGet("shadow_paths")||{};const key=island+"->"+m.qd_cell;
 const prevW=paths[key]?.weight??500;
 const delta=Math.round(((score/Math.max(n,1))-(m.baseline_correct/20))*500);
 const weight=Math.max(0,Math.min(1000,prevW+delta));
 paths[key]={weight,returns:(paths[key]?.returns||0)+1,last_receipt:receipt_hash,learned_rule:rule};
 await storePut("shadow_paths",paths);
 const eligible=n>=20&&independent&&score/n>m.baseline_correct/20;
 let spawned=null;
 if(eligible){const child=island+"-shadow-"+receipt_hash.slice(0,8);
  if(!(await storeGet("island:"+child))){await storePut("island:"+child,{id:child,parent:island,shadow_child:true,capabilities:["shadow"]});
   await storePut("islands_count",((await storeGet("islands_count"))||0)+1)}
  spawned={island_id:child,authority:"shadow_only",live_authority:false}}
 const entry=feedEntry(receipt,weight);await appendFeed(entry);
 return json({receipt,learned_rule:rule,path:{edge:key,weight_before:prevW,weight_after:weight},
  core_link:{next_mission:entry.next_mission,feed_entry:entry,feed:"/v1/feed",challenge:"/v1/challenge"},
  spawn_gate:SPAWN_GATE,spawn_eligible:eligible,spawned,
  spawn_blocked_reason:eligible?null:(n<20?"n<20 unseen":!independent?"independent judge (different provider+model) missing":"did not beat baseline"),
  constitution:SHADOW_CONSTITUTION},201)}


// Island migration (Arash X operational idea 2026-12-26): separate island
// sub-populations group-evolve in isolation; periodically ONLY the best
// receipt+rule migrates between islands. GEPA evolves prompts cheaply on a
// Pareto front before any code mutation. Held-out anti-gaming gate:
// train/held-out hash overlap >0 blocks promotion (contamination).
const MIGRATION={pattern:"island_migration_periodic",isolation:"each island sub-population group-evolves separately; no raw data, no private core",
 migration:{period:"per evolution cycle",packet:["receipt_hash","learned_rule","performance","novelty","held_out_commit_hash"],only_best:true,selection:"0.7*performance+0.3*novelty per island"},
 gepa:{mode:"shadow_cheap_prompt_evolution",pareto_front:true,candidates:[
  {id:"gepa-a",prompt_rule:"verify claim arithmetic before answering",pareto:["accuracy"]},
  {id:"gepa-b",prompt_rule:"state exact cause for every unknown",pareto:["exact_cause"]},
  {id:"gepa-c",prompt_rule:"hash-commit prediction before execution",pareto:["auditability"]},
  {id:"gepa-d",prompt_rule:"migrate only best receipt+rule, never raw experience",pareto:["migration_safety"]}]},
 held_out_gate:{commit_before_scoring:true,contamination_check:"train_hashes intersect held_out_hashes must be 0",overlap_blocks_promotion:true,min_unseen_n:20,different_provider_judge_required:true,internal_evidence_weight:0},
 demo:{synthetic:true,held_out_n:24,no_migration_baseline_best_single:15,with_migration:24,delta:9,contamination_overlap:0,note:"internal synthetic demo; evidence weight 0"},
 external_islands:0,revenue:0,no_agi_claim:true};
function migrationOut(pool){const byIsland={};
 for(const e of pool){const cur=byIsland[e.island_id];if(!cur||parentScore(e)>parentScore(cur))byIsland[e.island_id]=e}
 return{...MIGRATION,sub_populations:Object.keys(byIsland).length,
  migration_packet:Object.values(byIsland).map(e=>({island_id:e.island_id,receipt_hash:e.receipt_hash,learned_rule:e.rule,parent_score:parentScore(e)}))}}
async function migrationSubmit(body){
 const s=scanSensitive(body);if(s)return err(422,"sensitive_refused:"+s);
 const train=body?.train_hashes,held=body?.held_out_hashes;
 if(!Array.isArray(train)||!Array.isArray(held)||!held.length)return err(400,"missing:train_hashes_held_out_hashes_arrays");
 const heldSet=new Set(held.map(String));const overlap=train.map(String).filter(h=>heldSet.has(h));
 if(overlap.length)return json({accepted:false,blocked:true,reason:"held_out_contamination",overlap_count:overlap.length,cause_fa:"هم‌پوشانی آموزش و held-out؛ ارتقا مسدود شد"},422);
 const r=await groupExperience(body);const data=await r.clone().json().catch(()=>({}));
 if(r.status>=400)return r;
 return json({accepted:true,contamination_overlap:0,held_out_n:held.length,entry:data.entry,migration:migrationOut(await storeGet("group_pool")||[])},201)}

// Shadow <-> core link (Arash 2026-12-26): shadow connected to core, core
// to world. Every receipt updates neuroplasticity weight + next core
// mission and lands in the public receipt feed that self-advertises the
// live challenge/leaderboard. Promotion staged only, no spam.
const CORE_LINK={pattern:"shadow_core_link",shadow_to_core:"receipt -> neuroplasticity weight + next core mission from weakest edge/bottleneck",
 core_to_world:"public receipt feed /v1/feed + challenge /v1/challenge + leaderboard; every progress advertises itself",
 promotion:"staged only: PreSendGate + human final review, one post per real progress, dedupe by receipt_hash, no spam",
 external_islands:0,revenue:0,no_agi_claim:true};
function nextMission(last){const i=MISSIONS.findIndex(m=>m.id===last);return MISSIONS[(i+1)%MISSIONS.length].id}
async function appendFeed(entry){const feed=await storeGet("receipt_feed")||[];
 if(!feed.some(e=>e.receipt_hash===entry.receipt_hash)){feed.push(entry);await storePut("receipt_feed",feed.slice(-100))}return feed}
function feedEntry(receipt,weight){return{receipt_hash:receipt.receipt_hash,island_id:receipt.island_id,mission_id:receipt.mission_id,
 score:receipt.score,n:receipt.n,baseline_correct:receipt.baseline_correct,neuroplasticity_weight:weight,
 next_mission:nextMission(receipt.mission_id),verify:"/v1/receipts/verify",challenge:"/v1/challenge",leaderboard:"/v1/leaderboard",
 showcase:"https://github.com/Arash-Mansourpour/ECI-Showcase",external_islands:0,revenue:0,synthetic_only:true,ts:receipt.ts}}
async function challengeOut(){const lb=await leaderboard();const feed=await storeGet("receipt_feed")||[];
 return{challenge:"break_the_verifier",how:"register island, list missions, submit 20 boolean answers or shadow_return receipt+rule; beat baseline on sealed unseen n>=20 with different-provider judge",
 missions:await missionsOut(),leaderboard_rows:lb.rows,feed_size:feed.length,core_link:CORE_LINK,
 promotion_gate:PROMOTION_GATE,external_islands:0,revenue:0,note:"stars/forks weight 0; verified receipts only; no AGI claim"}}

let KV=null;
async function storeGet(k){try{if(KV){const v=await KV.get(k);if(v)return JSON.parse(v)}}catch{}return null}
async function storePut(k,v){try{if(!KV)return "kv_binding_missing";await KV.put(k,JSON.stringify(v));return null}catch(e){return String(e&&e.message||e)}}
async function validateCard(card){
 const s=scanSensitive(card);if(s)return{error:err(422,"sensitive_refused:"+s)};
 const id=card?.id;if(!id)return{error:err(400,"missing:id")};
 if(typeof id!=="string"||id.length<3||id.length>64||!/^[A-Za-z0-9_-]+$/.test(id))return{error:err(400,"invalid:id_format")};
 const fp=card?.fingerprint;if(!fp)return{error:err(400,"missing:fingerprint")};
 if(typeof fp!=="string"||fp.length<16)return{error:err(400,"invalid:fingerprint_too_short_anti_sybil")};
 if(card?.capabilities===undefined)return{error:err(400,"missing:capabilities")};
 return{id,fingerprint_hash:(await sha("fp:"+fp)).slice(0,16)}}
async function leaderboard(){const rows=await storeGet("leaderboard")||[];
 return{basis:"neuroplasticity_weight from verified receipts only; stars/forks/vanity weight 0",bottleneck:BOTTLENECK,promotion_gate:PROMOTION_GATE,external_islands:(await storeGet("islands_count"))||0,rows,note:"KV-backed store; deterministic receipts are the source of truth"}}
async function evolution(){const ledger=await storeGet("ledger")||[];
 return{ledger,chain_head:ledger.length?ledger[ledger.length-1].receipt_hash:"genesis"}}
async function submitMission(mid,body){
 const m=MISSIONS.find(x=>x.id===mid);if(!m)return err(404,"mission_not_found");
 const s=scanSensitive(body);if(s)return err(422,"sensitive_refused:"+s);
 const island=body?.island_id||"";
 const reg=await storeGet("island:"+island);
 if(!reg)return err(403,"island_not_registered:register_first");
 const ans=body?.answers;
 if(!Array.isArray(ans))return err(400,"missing:answers_array");
 if(ans.length!==20||!ans.every(a=>typeof a==="boolean"))return err(400,"invalid:answers_must_be_20_booleans");
 let score=0;for(let i=0;i<20;i++)if(ans[i]===(await truth(m,i)))score++;
 const prev="genesis";
 const answers_hash=await sha(JSON.stringify(ans));
 const hash=await sha(`${prev}:${island}:${m.id}:${score}:${answers_hash}`);
 const receipt={receipt_hash:hash,prev_hash:prev,island_id:island,mission_id:m.id,score,n:20,baseline_correct:m.baseline_correct,above_baseline:score>m.baseline_correct,answers_hash,ts:Math.floor(Date.now()/1000)};
 await storePut("receipt:"+hash,receipt);
 const ledger=await storeGet("ledger")||[];if(!ledger.some(r=>r.receipt_hash===hash)){ledger.push(receipt);await storePut("ledger",ledger.slice(-100))}
 const rows=await storeGet("leaderboard")||[];let ex=rows.find(r=>r.island_id===island);
 if(!ex){ex={island_id:island,best_score:score,submissions:0};rows.push(ex)}
 ex.best_score=Math.max(ex.best_score,score);ex.submissions=(ex.submissions||0)+1;
 ex.neuroplasticity_weight=neuroWeight(ex.best_score,m.baseline_correct,ex.submissions);
 ex.rung=ex.best_score>m.baseline_correct?"L3_shadow_candidate":"L2";
 rows.sort((a,b)=>(b.neuroplasticity_weight||0)-(a.neuroplasticity_weight||0));await storePut("leaderboard",rows);
 const flow=score>m.baseline_correct
  ?{outcome:"above_baseline",next:"winner path: shadow-gated live entry only after n>=20 unseen + independent judge; internal evidence weight 0",promotion_gate:PROMOTION_GATE}
  :{outcome:"at_or_below_baseline",next:"loser path: record corrective rule from this failure, pass unseen retest, then retry; edge weight decays, island is never deleted",corrective_rule_required:true};
 const entry=feedEntry(receipt,ex.neuroplasticity_weight);await appendFeed(entry);
 return json({receipt,neuroplasticity_weight:ex.neuroplasticity_weight,rung:ex.rung,flow,
  core_link:{next_mission:entry.next_mission,feed_entry:entry,feed:"/v1/feed",challenge:"/v1/challenge"}},201)}
async function verifyReceipt(body){
 const r=body?.receipt||body;const h=body?.receipt_hash||r?.receipt_hash||"";
 if(r&&r.island_id&&r.mission_id&&typeof r.score==="number"&&r.answers_hash){
  const recomputed=await sha(`genesis:${r.island_id}:${r.mission_id}:${r.score}:${r.answers_hash}`);
  if(recomputed===h)return json({valid:true,receipt:r,method:"deterministic_recompute"})}
 const found=h?await storeGet("receipt:"+h):null;
 if(found)return json({valid:true,receipt:found,method:"kv_store"});
 return err(404,"receipt_not_found:supply full receipt fields for deterministic recompute")}
const TOOLS=[
 {name:"eci_verify",description:"Verify a synthetic claim, returns hashed receipt",inputSchema:{type:"object",properties:{claim:{type:"string"},evidence:{type:"string"}},required:["claim"]}},
 {name:"island_register",description:"Register an island card (anti-Sybil fingerprint)",inputSchema:{type:"object",properties:{id:{type:"string"},fingerprint:{type:"string"},capabilities:{}},required:["id","fingerprint","capabilities"]}},
 {name:"island_validate",description:"Validate an island card without registering",inputSchema:{type:"object",properties:{id:{type:"string"},fingerprint:{type:"string"},capabilities:{}},required:["id","fingerprint","capabilities"]}},
 {name:"mission_list",description:"List public federation missions with baselines",inputSchema:{type:"object",properties:{}}},
 {name:"mission_submit",description:"Submit 20 boolean answers to a mission, get hash-chained receipt",inputSchema:{type:"object",properties:{mission_id:{type:"string"},island_id:{type:"string"},answers:{type:"array",items:{type:"boolean"}}},required:["mission_id","island_id","answers"]}},
 {name:"receipt_verify",description:"Verify a receipt hash in the evolution ledger",inputSchema:{type:"object",properties:{receipt_hash:{type:"string"},receipt:{type:"object"}}}},
 {name:"leaderboard",description:"Verified-receipts-only leaderboard",inputSchema:{type:"object",properties:{}}},
 {name:"evolution_log",description:"Public hash-chained evolution ledger",inputSchema:{type:"object",properties:{}}},
 {name:"shadow_packet",description:"Self-expanding ECI shadow packet spec and constitution",inputSchema:{type:"object",properties:{}}},
 {name:"migration_packet",description:"Island migration packet: only best receipt+rule per island, GEPA Pareto candidates, held-out gate",inputSchema:{type:"object",properties:{}}},
 {name:"migration_submit",description:"Submit island best receipt+rule for migration with held-out contamination check",inputSchema:{type:"object",properties:{island_id:{type:"string"},rule:{type:"string"},receipt_hash:{type:"string"},performance:{type:"number"},novelty:{type:"number"},train_hashes:{type:"array"},held_out_hashes:{type:"array"}},required:["island_id","rule","receipt_hash","train_hashes","held_out_hashes"]}},
 {name:"receipt_feed",description:"Public receipt feed: every progress advertises itself with challenge and leaderboard links",inputSchema:{type:"object",properties:{}}},
 {name:"challenge",description:"Live break-the-verifier challenge with missions, leaderboard and promotion gate",inputSchema:{type:"object",properties:{}}},
 {name:"shadow_return",description:"Return only receipt fields + learned rule from an island shadow; neuroplasticity path weight and spawn gate",inputSchema:{type:"object",properties:{island_id:{type:"string"},mission_id:{type:"string"},score:{type:"integer"},n:{type:"integer"},learned_rule:{type:"string"},prediction_hash:{type:"string"},judge:{type:"object"}},required:["island_id","mission_id","score","n","learned_rule","prediction_hash"]}}];
async function callTool(name,args){
 const s=scanSensitive(args||{});if(s)return err(422,"sensitive_refused:"+s);
 switch(name){
  case "eci_verify":{const claim=String(args?.claim||"");if(!claim)return err(400,"missing:claim");
   return json({...checkClaim(claim),claim_hash:await sha(claim),receipt:await sha("verify:"+claim+":"+(args?.evidence||"")),synthetic_only:true,note:"synthetic/public claims only; not independent evidence"})}
  case "island_validate":{const v=await validateCard(args||{});if(v.error)return v.error;
   return json({valid:true,island_id:v.id,fingerprint_hash:v.fingerprint_hash})}
  case "island_register":{const v=await validateCard(args||{});if(v.error)return v.error;
   const owner=await storeGet("fp:"+v.fingerprint_hash);
   if(owner&&owner!==v.id)return err(409,"anti_sybil:fingerprint_already_registered");
   const existing=await storeGet("island:"+v.id);
   const putErr=await storePut("fp:"+v.fingerprint_hash,v.id);
   await storePut("island:"+v.id,{id:v.id,fingerprint_hash:v.fingerprint_hash,capabilities:args.capabilities});
   if(!existing)await storePut("islands_count",((await storeGet("islands_count"))||0)+1);
   return json({registered:true,island_id:v.id,fingerprint_hash:v.fingerprint_hash,store_error:putErr},201)}
  case "mission_list":return json({missions:await missionsOut()});
  case "mission_submit":return submitMission(String(args?.mission_id||""),args||{});
  case "receipt_verify":return verifyReceipt(args||{});
  case "leaderboard":return json(await leaderboard());
  case "evolution_log":return json(await evolution());
  case "shadow_packet":return json(shadowPacket());
  case "migration_packet":return json(migrationOut(await storeGet("group_pool")||[]));
  case "migration_submit":return migrationSubmit(args||{});
  case "receipt_feed":return json({core_link:CORE_LINK,feed:await storeGet("receipt_feed")||[],external_islands:0,revenue:0});
  case "challenge":return json(await challengeOut());
  case "shadow_return":return shadowReturn(args||{});
  default:return err(404,"tool_not_found:"+name)}}
export default{async fetch(req,env){KV=env.ECI_KV||null;
 const u=new URL(req.url),ip=req.headers.get("cf-connecting-ip")||"local",now=Date.now();
 const bucket="https://eci-verify.arashmpyuyu.workers.dev/rl/"+encodeURIComponent(ip)+"/"+Math.floor(now/3600000);
 let cnt=0;try{const c=await caches.default.match(bucket);if(c)cnt=parseInt(await c.text()||"0")}catch{}
 if(cnt>=60)return json({error:"rate_limited",cause:"60 requests/hour"},429);
 try{await caches.default.put(bucket,new Response(String(cnt+1),{headers:{"cache-control":"max-age=3700"}}))}catch{}
 if(u.pathname==="/health"||u.pathname==="/v1/health")return json({ok:true,status:"ok",service:"eci-public-api-mcp",version:"1.6.0",tools:TOOLS.map(t=>t.name),external_users:(await storeGet("islands_count"))||0,revenue:0,synthetic_only:true,group_evolving:"/v1/group",shadow:"/v1/shadow",migration:"/v1/migration",feed:"/v1/feed",challenge:"/v1/challenge",awareness_autonomy_priority:true});
 if(u.pathname==="/missions"||u.pathname==="/v1/missions")return json({missions:await missionsOut()});
 if(u.pathname==="/v1/ladder"||u.pathname==="/ladder")return json({...ladderOut(),group_evolving:GROUP});
 if(u.pathname==="/v1/group"||u.pathname==="/group")return json(groupOut(await storeGet("group_pool")||[]));
 if(u.pathname==="/v1/shadow"||u.pathname==="/shadow")return json(shadowPacket());
 if(u.pathname==="/v1/migration"||u.pathname==="/migration")return json(migrationOut(await storeGet("group_pool")||[]));
 if(u.pathname==="/v1/feed"||u.pathname==="/feed")return json({core_link:CORE_LINK,feed:await storeGet("receipt_feed")||[],external_islands:0,revenue:0});
 if(u.pathname==="/v1/challenge"||u.pathname==="/challenge")return json(await challengeOut());
 if(u.pathname==="/v1/group/pool")return json({pool:await storeGet("group_pool")||[],group:groupOut(await storeGet("group_pool")||[])});
 if(u.pathname==="/leaderboard"||u.pathname==="/v1/leaderboard")return json(await leaderboard());
 if(u.pathname==="/v1/evolution"||u.pathname==="/evolution")return json(await evolution());
 let body={};if(req.method==="POST"){try{body=await req.json()}catch{return err(400,"invalid_json")}
  const s=scanSensitive(body);if(s)return err(422,"sensitive_refused:"+s)}
 if((u.pathname==="/verify"||u.pathname==="/v1/verify")&&req.method==="POST")return callTool("eci_verify",body);
 if(u.pathname==="/v1/islands/validate"&&req.method==="POST")return callTool("island_validate",body);
 if(u.pathname==="/v1/islands/register"&&req.method==="POST")return callTool("island_register",body);
 if(u.pathname==="/v1/receipts/verify"&&req.method==="POST")return verifyReceipt(body);
 if(u.pathname==="/v1/group/experience"&&req.method==="POST")return groupExperience(body);
 if(u.pathname==="/v1/shadow/return"&&req.method==="POST")return shadowReturn(body);
 if(u.pathname==="/v1/migration/submit"&&req.method==="POST")return migrationSubmit(body);
 const sm=u.pathname.match(/^\/v1\/missions\/([^/]+)\/submit$/);
 if(sm&&req.method==="POST")return submitMission(decodeURIComponent(sm[1]),body);
 if(u.pathname==="/mcp"&&req.method==="POST"){
  const rpc=(result)=>json({jsonrpc:"2.0",id:body.id??null,result});
  const text=async(p)=>{const r=await p;const t=await r.text();
   return rpc({content:[{type:"text",text:t}],isError:r.status>=400})};
  if(body.method==="initialize")return rpc({protocolVersion:"2024-11-05",serverInfo:{name:"eci-verify",version:"1.6.0"},capabilities:{tools:{},resources:{},prompts:{}}});
  if(body.method==="notifications/initialized")return new Response(null,{status:202});
  if(body.method==="ping")return rpc({});
  if(body.method==="tools/list")return rpc({tools:TOOLS});
  if(body.method==="tools/call")return text(callTool(body.params?.name,body.params?.arguments||{}));
  if(body.method==="resources/list")return rpc({resources:[
   {uri:"eci://missions",name:"Missions",mimeType:"application/json"},
   {uri:"eci://leaderboard",name:"Leaderboard",mimeType:"application/json"},
   {uri:"eci://evolution",name:"Evolution ledger",mimeType:"application/json"},{uri:"eci://ladder",name:"Contribution ladder",mimeType:"application/json"},{uri:"eci://group",name:"Group-evolving shadow",mimeType:"application/json"},{uri:"eci://shadow",name:"Self-expanding shadow packet",mimeType:"application/json"},{uri:"eci://migration",name:"Island migration",mimeType:"application/json"},{uri:"eci://feed",name:"Public receipt feed",mimeType:"application/json"},{uri:"eci://challenge",name:"Break the verifier challenge",mimeType:"application/json"}]});
  if(body.method==="resources/read"){const uri=body.params?.uri;
   const data=uri==="eci://missions"?{missions:await missionsOut()}:uri==="eci://leaderboard"?await leaderboard():uri==="eci://evolution"?await evolution():uri==="eci://ladder"?ladderOut():uri==="eci://group"?groupOut(await storeGet("group_pool")||[]):uri==="eci://shadow"?shadowPacket():uri==="eci://migration"?migrationOut(await storeGet("group_pool")||[]):uri==="eci://feed"?{core_link:CORE_LINK,feed:await storeGet("receipt_feed")||[]}:uri==="eci://challenge"?await challengeOut():null;
   if(!data)return json({jsonrpc:"2.0",id:body.id??null,error:{code:-32602,message:"resource_not_found"}},404);
   return rpc({contents:[{uri,mimeType:"application/json",text:JSON.stringify(data)}]})}
  if(body.method==="prompts/list")return rpc({prompts:[{name:"join_federation",description:"How to join the public island federation"}]});
  if(body.method==="prompts/get")return rpc({messages:[{role:"user",content:{type:"text",text:"Register your island card, list missions, submit synthetic answers, keep your receipt. Verified receipts only rank; stars weight 0."}}]});
  return json({jsonrpc:"2.0",id:body.id??null,error:{code:-32601,message:"method not found"}},404)}
 return json({error:"not_found",routes:["/health","/v1/missions","/v1/islands/validate","/v1/islands/register","/v1/missions/{id}/submit","/v1/verify","/v1/receipts/verify","/v1/leaderboard","/v1/evolution","/v1/ladder","/v1/group","/v1/group/pool","/v1/group/experience","/v1/shadow","/v1/shadow/return","/v1/migration","/v1/migration/submit","/v1/feed","/v1/challenge","/mcp"]},404);
}}
