//! Trilingual page for ARA 2051 (EN default / PT / ES).
pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2051 — Digital Twin Builder</title>
<style>
:root{--accent:#fb923c;--bg:#070b14;--panel:rgba(255,255,255,.055);--line:rgba(255,255,255,.13);--text:#f1f5f9;--muted:#94a3b8}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:var(--text);
background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--accent) 26%,transparent),transparent 60%),radial-gradient(700px 420px at -10% 110%,color-mix(in srgb,var(--accent) 15%,transparent),transparent 60%),var(--bg);min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
.pill{display:inline-block;padding:5px 12px;border:1px solid var(--line);border-radius:999px;color:var(--accent);font-weight:700;letter-spacing:.06em;font-size:.8rem;background:var(--panel)}
h1{margin:10px 0 6px;font-size:clamp(1.7rem,4.4vw,2.9rem);line-height:1.05}
.sub{color:var(--muted);max-width:640px;margin:0;font-size:1.02rem}
.langs{display:flex;gap:6px;flex-wrap:wrap}.langs button{background:var(--panel);color:var(--text);border:1px solid var(--line);border-radius:999px;padding:8px 15px;cursor:pointer;font-weight:700}
.langs button.on{background:var(--accent);color:#06121a;border-color:var(--accent)}
.stage{display:grid;gap:18px;margin-top:22px}
.hero,.panel,.card{background:var(--panel);border:1px solid var(--line);border-radius:22px;backdrop-filter:blur(14px);padding:20px;box-shadow:0 18px 44px rgba(0,0,0,.35)}
.hero{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:8px;text-align:center}
.heroSvg{width:min(300px,86%);height:auto}
.big{font-size:clamp(2.6rem,6vw,4.2rem);font-weight:850;color:var(--accent);line-height:1}
.stats{display:flex;flex-wrap:wrap;gap:22px}.stat b{display:block;font-size:1.9rem}.stat span{color:var(--muted);font-size:.85rem}
.cards{display:grid;gap:14px;margin-top:18px}
.card h3{margin:0 0 4px;font-size:1.05rem}.score{font-size:2.1rem;font-weight:850;color:var(--accent)}
.bar{height:9px;border-radius:99px;background:rgba(255,255,255,.1);overflow:hidden;margin:10px 0}
.bar i{display:block;height:100%;background:linear-gradient(90deg,var(--accent),#fff3);border-radius:99px}
.meta{color:var(--muted);font-size:.86rem;line-height:1.55;overflow-wrap:anywhere}
.band{float:right;padding:3px 10px;border-radius:999px;border:1px solid var(--accent);color:var(--accent);font-size:.78rem;font-weight:750}
.panel{margin-top:18px}textarea{width:100%;min-height:150px;background:#0b1220;color:var(--text);border:1px solid var(--line);border-radius:14px;padding:12px;font-family:ui-monospace,monospace;font-size:.85rem}
.cta{margin-top:12px;background:var(--accent);color:#06121a;border:0;border-radius:999px;padding:12px 24px;font-weight:850;cursor:pointer;font-size:1rem}
.note{color:var(--muted);font-size:.9rem;line-height:1.6}.err{color:#fda4af;min-height:1.2em}
.stage{grid-template-columns:1fr 380px}.hero{order:2}.cards{grid-template-columns:repeat(2,1fr)}
@media(max-width:760px){.stage{grid-template-columns:1fr!important}.hero{order:0!important}.cards{grid-template-columns:1fr!important}.card:first-child{grid-column:auto}}
</style></head><body><div class="wrap">
<header><div><span class="pill">ARA 2051 · 127.0.0.1:20510</span><h1 id="hTitle"></h1><p class="sub" id="hSub"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="stage"><div class="hero"><svg viewBox="0 0 260 220" class="heroSvg" aria-hidden="true"><rect x="18" y="30" width="96" height="160" rx="16" fill="#0b1220" stroke="#fb923c" stroke-width="3"/><rect x="146" y="30" width="96" height="160" rx="16" fill="#0b1220" stroke="#fb923c" stroke-width="3" opacity=".65"/><path d="M130 18v184" stroke="#fb923c" stroke-width="3" stroke-dasharray="7 7"/><circle cx="66" cy="80" r="17" fill="#fb923c"/><circle cx="194" cy="80" r="17" fill="none" stroke="#fb923c" stroke-width="4"/><path d="M36 140h60M164 140h60M36 162h42M182 162h42" stroke="#fb923c" stroke-width="6" stroke-linecap="round" opacity=".8"/></svg><div class="big" id="bigAvg">–</div><div class="note" id="heroNote"></div></div>
<div class="panel" style="margin-top:0"><h2 id="hResults" style="margin-top:0"></h2><div class="stats">
<div class="stat"><b id="stAvg">–</b><span id="lbAvg"></span></div>
<div class="stat"><b id="stTop">–</b><span id="lbTop"></span></div>
<div class="stat"><b id="stCount">–</b><span id="lbCount"></span></div></div>
<p class="note" id="demoNote"></p><p class="note" id="privacy"></p></div></section>
<section class="cards" id="cards"></section>
<section class="panel"><label for="inp" id="lbInput" style="font-weight:750"></label>
<textarea id="inp" spellcheck="false">{
 "items": [
  {
   "name": "Water pump",
   "drift_pct": 4,
   "sensor_coverage_pct": 92,
   "latency_ms": 120
  },
  {
   "name": "Greenhouse bay",
   "drift_pct": 7,
   "sensor_coverage_pct": 85,
   "latency_ms": 200
  },
  {
   "name": "Server rack",
   "drift_pct": 2,
   "sensor_coverage_pct": 98,
   "latency_ms": 40
  },
  {
   "name": "Elevator car",
   "drift_pct": 9,
   "sensor_coverage_pct": 78,
   "latency_ms": 260
  },
  {
   "name": "Cold room",
   "drift_pct": 5,
   "sensor_coverage_pct": 88,
   "latency_ms": 150
  },
  {
   "name": "Hydraulic press",
   "drift_pct": 13,
   "sensor_coverage_pct": 64,
   "latency_ms": 340
  }
 ]
}</textarea>
<button class="cta" id="btnAnalyze"></button><p class="err" id="err"></p>
<p class="note" id="limits"></p></section>
</div>
<script>
const NAMES={"en": "Digital Twin Builder", "pt": "Construtor de Gêmeo Digital", "es": "Constructor de Gemelo Digital"};
const I18N={
 "en": {
  "subtitle": "A mirror panel for a room, a machine or a process — drift included.",
  "scoreLabel": "Twin health",
  "average": "Average",
  "topItem": "Top item",
  "itemsLabel": "items",
  "analyze": "Analyze my JSON",
  "inputLabel": "Your items as JSON (name + the three fields)",
  "results": "Ranked results",
  "bandHigh": "high",
  "bandModerate": "moderate",
  "bandWatch": "watch",
  "bandLow": "low",
  "privacy": "Local only: 127.0.0.1, no cloud, no telemetry, no CDN.",
  "limits": "A score over numbers you type is not a calibrated twin. Real twins need validated models, time sync and sensor calibration; treat this as a planning sketch.",
  "demoNote": "Deterministic offline demo · fictional data · 2026-12-18",
  "fieldA": "Drift from baseline %",
  "fieldB": "Sensor coverage %",
  "fieldC": "Update latency ms",
  "errorMsg": "Could not analyze: check the JSON fields.",
  "localOnly": "on your machine only"
 },
 "pt": {
  "subtitle": "Um painel-espelho para um cômodo, uma máquina ou um processo — com o desvio incluído.",
  "scoreLabel": "Saúde do gêmeo",
  "average": "Média",
  "topItem": "Item no topo",
  "itemsLabel": "itens",
  "analyze": "Analisar meu JSON",
  "inputLabel": "Seus itens em JSON (nome + os três campos)",
  "results": "Resultados classificados",
  "bandHigh": "alto",
  "bandModerate": "moderado",
  "bandWatch": "atenção",
  "bandLow": "baixo",
  "privacy": "Só local: 127.0.0.1, sem nuvem, sem telemetria, sem CDN.",
  "limits": "Uma nota sobre números digitados não é um gêmeo calibrado. Gêmeos reais exigem modelos validados, sincronia de tempo e calibração; trate isto como esboço de planejamento.",
  "demoNote": "Demo offline determinística · dados fictícios · 2026-12-18",
  "fieldA": "Desvio da linha de base %",
  "fieldB": "Cobertura de sensores %",
  "fieldC": "Latência de atualização ms",
  "errorMsg": "Não foi possível analisar: confira os campos do JSON.",
  "localOnly": "só na sua máquina"
 },
 "es": {
  "subtitle": "Un panel espejo para una habitación, una máquina o un proceso, con la desviación incluida.",
  "scoreLabel": "Salud del gemelo",
  "average": "Promedio",
  "topItem": "Elemento superior",
  "itemsLabel": "elementos",
  "analyze": "Analizar mi JSON",
  "inputLabel": "Tus elementos en JSON (nombre + los tres campos)",
  "results": "Resultados clasificados",
  "bandHigh": "alto",
  "bandModerate": "moderado",
  "bandWatch": "atención",
  "bandLow": "bajo",
  "privacy": "Solo local: 127.0.0.1, sin nube, sin telemetría, sin CDN.",
  "limits": "Una nota sobre números escritos no es un gemelo calibrado. Los gemelos reales exigen modelos validados, sincronía y calibración; trátalo como boceto de planificación.",
  "demoNote": "Demo determinística sin conexión · datos ficticios · 2026-12-18",
  "fieldA": "Desviación de la base %",
  "fieldB": "Cobertura de sensores %",
  "fieldC": "Latencia de actualización ms",
  "errorMsg": "No se pudo analizar: revisa los campos del JSON.",
  "localOnly": "solo en tu máquina"
 }
};
const FA="drift_pct",FB="sensor_coverage_pct",FC="latency_ms";
let lang=localStorage.getItem("ara2051-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function bandText(b){const t=I18N[lang];return b==="high"?t.bandHigh:b==="moderate"?t.bandModerate:b==="watch"?t.bandWatch:t.bandLow;}
function render(){
 const t=I18N[lang];
 document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.title="ARA 2051 — "+NAMES[lang];
 document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.getElementById("hTitle").textContent=NAMES[lang];
 document.getElementById("hSub").textContent=t.subtitle;
 document.getElementById("hResults").textContent=t.results;
 document.getElementById("lbAvg").textContent=t.average+" · "+t.scoreLabel;
 document.getElementById("lbTop").textContent=t.topItem;
 document.getElementById("lbCount").textContent=t.itemsLabel;
 document.getElementById("demoNote").textContent=t.demoNote;
 document.getElementById("privacy").textContent=t.privacy+" ("+t.localOnly+")";
 document.getElementById("lbInput").textContent=t.inputLabel;
 document.getElementById("btnAnalyze").textContent=t.analyze;
 document.getElementById("limits").textContent=t.limits;
 document.getElementById("heroNote").textContent=t.scoreLabel;
 if(!data)return;
 document.getElementById("bigAvg").textContent=data.average.toFixed(1);
 document.getElementById("stAvg").textContent=data.average.toFixed(1);
 document.getElementById("stTop").textContent=data.top;
 document.getElementById("stCount").textContent=data.count;
 document.getElementById("cards").innerHTML=data.items.map(it=>
  '<article class="card"><span class="band">'+bandText(it.band)+'</span><h3>'+it.name+'</h3>'+
  '<div class="score">'+it.score.toFixed(1)+'</div><div class="meta">'+t.scoreLabel+'</div>'+
  '<div class="bar"><i style="width:'+it.score+'%"></i></div>'+
  '<div class="meta">'+t.fieldA+': <b>'+it[FA]+'</b><br>'+t.fieldB+': <b>'+it[FB]+'</b><br>'+t.fieldC+': <b>'+it[FC]+'</b></div></article>').join("");
}
document.querySelectorAll(".langs button").forEach(b=>b.addEventListener("click",()=>{
 lang=b.dataset.lang;localStorage.setItem("ara2051-lang",lang);render();}));
document.getElementById("btnAnalyze").addEventListener("click",async()=>{
 const err=document.getElementById("err");err.textContent="";
 try{
  const body=document.getElementById("inp").value;JSON.parse(body);
  const r=await fetch("/api/build",{method:"POST",headers:{"Content-Type":"application/json"},body});
  if(!r.ok)throw new Error("bad");
  data=await r.json();render();
 }catch(e){err.textContent=I18N[lang].errorMsg;}
});
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;render();}).catch(()=>render());
render();
</script></body></html>
"##;
