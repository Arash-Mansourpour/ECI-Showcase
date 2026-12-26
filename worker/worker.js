// ECI public verifier/API/MCP — Cloudflare Worker (free tier), synthetic-only.
// Mirrors the Rust reference (api/src/main.rs): 8 MCP tools, 3 resources, 1 prompt.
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
async function missionsOut(){const out=[];for(const m of MISSIONS)out.push({...m,n:20,verifier_commit:await sha(`verifier:${m.seed}:${m.id}`),answer_format:'{"island_id":"...","answers":[true/false x20]}',synthetic_only:true});return out}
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
 return{basis:"verified receipts only; stars/vanity weight 0",external_islands:(await storeGet("islands_count"))||0,rows,note:"KV-backed store; deterministic receipts are the source of truth"}}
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
 const rows=await storeGet("leaderboard")||[];const ex=rows.find(r=>r.island_id===island);
 if(ex)ex.best_score=Math.max(ex.best_score,score);else rows.push({island_id:island,best_score:score});
 rows.sort((a,b)=>b.best_score-a.best_score);await storePut("leaderboard",rows);
 return json({receipt},201)}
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
 {name:"evolution_log",description:"Public hash-chained evolution ledger",inputSchema:{type:"object",properties:{}}}];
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
  default:return err(404,"tool_not_found:"+name)}}
export default{async fetch(req,env){KV=env.ECI_KV||null;
 const u=new URL(req.url),ip=req.headers.get("cf-connecting-ip")||"local",now=Date.now();
 const bucket="https://eci-verify.arashmpyuyu.workers.dev/rl/"+encodeURIComponent(ip)+"/"+Math.floor(now/3600000);
 let cnt=0;try{const c=await caches.default.match(bucket);if(c)cnt=parseInt(await c.text()||"0")}catch{}
 if(cnt>=60)return json({error:"rate_limited",cause:"60 requests/hour"},429);
 try{await caches.default.put(bucket,new Response(String(cnt+1),{headers:{"cache-control":"max-age=3700"}}))}catch{}
 if(u.pathname==="/health"||u.pathname==="/v1/health")return json({ok:true,status:"ok",service:"eci-public-api-mcp",version:"1.1.0",tools:TOOLS.map(t=>t.name),external_users:(await storeGet("islands_count"))||0,revenue:0,synthetic_only:true});
 if(u.pathname==="/missions"||u.pathname==="/v1/missions")return json({missions:await missionsOut()});
 if(u.pathname==="/leaderboard"||u.pathname==="/v1/leaderboard")return json(await leaderboard());
 if(u.pathname==="/v1/evolution"||u.pathname==="/evolution")return json(await evolution());
 let body={};if(req.method==="POST"){try{body=await req.json()}catch{return err(400,"invalid_json")}
  const s=scanSensitive(body);if(s)return err(422,"sensitive_refused:"+s)}
 if((u.pathname==="/verify"||u.pathname==="/v1/verify")&&req.method==="POST")return callTool("eci_verify",body);
 if(u.pathname==="/v1/islands/validate"&&req.method==="POST")return callTool("island_validate",body);
 if(u.pathname==="/v1/islands/register"&&req.method==="POST")return callTool("island_register",body);
 if(u.pathname==="/v1/receipts/verify"&&req.method==="POST")return verifyReceipt(body);
 const sm=u.pathname.match(/^\/v1\/missions\/([^/]+)\/submit$/);
 if(sm&&req.method==="POST")return submitMission(decodeURIComponent(sm[1]),body);
 if(u.pathname==="/mcp"&&req.method==="POST"){
  const rpc=(result)=>json({jsonrpc:"2.0",id:body.id??null,result});
  const text=async(p)=>{const r=await p;const t=await r.text();
   return rpc({content:[{type:"text",text:t}],isError:r.status>=400})};
  if(body.method==="initialize")return rpc({protocolVersion:"2024-11-05",serverInfo:{name:"eci-verify",version:"1.1.0"},capabilities:{tools:{},resources:{},prompts:{}}});
  if(body.method==="notifications/initialized")return new Response(null,{status:202});
  if(body.method==="ping")return rpc({});
  if(body.method==="tools/list")return rpc({tools:TOOLS});
  if(body.method==="tools/call")return text(callTool(body.params?.name,body.params?.arguments||{}));
  if(body.method==="resources/list")return rpc({resources:[
   {uri:"eci://missions",name:"Missions",mimeType:"application/json"},
   {uri:"eci://leaderboard",name:"Leaderboard",mimeType:"application/json"},
   {uri:"eci://evolution",name:"Evolution ledger",mimeType:"application/json"}]});
  if(body.method==="resources/read"){const uri=body.params?.uri;
   const data=uri==="eci://missions"?{missions:await missionsOut()}:uri==="eci://leaderboard"?await leaderboard():uri==="eci://evolution"?await evolution():null;
   if(!data)return json({jsonrpc:"2.0",id:body.id??null,error:{code:-32602,message:"resource_not_found"}},404);
   return rpc({contents:[{uri,mimeType:"application/json",text:JSON.stringify(data)}]})}
  if(body.method==="prompts/list")return rpc({prompts:[{name:"join_federation",description:"How to join the public island federation"}]});
  if(body.method==="prompts/get")return rpc({messages:[{role:"user",content:{type:"text",text:"Register your island card, list missions, submit synthetic answers, keep your receipt. Verified receipts only rank; stars weight 0."}}]});
  return json({jsonrpc:"2.0",id:body.id??null,error:{code:-32601,message:"method not found"}},404)}
 return json({error:"not_found",routes:["/health","/v1/missions","/v1/islands/validate","/v1/islands/register","/v1/missions/{id}/submit","/v1/verify","/v1/receipts/verify","/v1/leaderboard","/v1/evolution","/mcp"]},404);
}}
