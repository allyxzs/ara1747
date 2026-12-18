pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1747 — Adventure Race Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 85% -10%,#f8717133,transparent),radial-gradient(700px 420px at 0% 110%,#f871711f,transparent),#160709;color:#fff1f2;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0}.sub{color:#e8a7ae;max-width:660px}
.badge{color:#f87171;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#fff1f2;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f87171;color:#450a0a}
.card{background:rgba(46,13,18,.72);border:1px solid #f8717155;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45)}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1.15fr 1fr}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px}
.metric b{font-size:clamp(24px,4vw,36px);display:block;color:#f87171}
.metric span,.fld span{color:#e8a7ae;font-size:13px}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 130px}
input,select{background:#160709;border:1px solid #6d1f28;color:#fff1f2;border-radius:12px;padding:12px;font-size:16px;width:100%}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#f87171;color:#450a0a;border:0;border-radius:999px;padding:13px 26px;font-weight:800;cursor:pointer}
table{width:100%;border-collapse:collapse}td{padding:9px 6px;border-bottom:1px solid rgba(255,255,255,.08);overflow-wrap:anywhere}
td:last-child{text-align:right;font-weight:700;color:#f87171}
.checks{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:10px}
.chk{display:flex;gap:10px;align-items:center;background:rgba(255,255,255,.05);border:1px solid #f8717144;border-radius:16px;padding:13px 15px;cursor:pointer}
.chk input{width:20px;height:20px;accent-color:#f87171;flex:none}
.chk.done span{text-decoration:line-through;color:#e8a7ae}
footer{color:#e8a7ae;margin-top:22px;font-size:13px}
svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1747</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid"><section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div>
<div class="metrics" id="metrics" style="margin-top:16px"></div></section><section class="card"><h2 data-i18n="calculate"></h2>
<form id="form"><label class="fld"><span data-i18n="in_trek_km"></span><input id="f_trek_km" type="number" step="any" value="24"></label>
<label class="fld"><span data-i18n="in_bike_km"></span><input id="f_bike_km" type="number" step="any" value="62"></label>
<label class="fld"><span data-i18n="in_paddle_km"></span><input id="f_paddle_km" type="number" step="any" value="18"></label>
<label class="fld"><span data-i18n="in_team_size"></span><input id="f_team_size" type="number" step="any" value="4"></label>
<label class="fld"><span data-i18n="in_transition_min"></span><input id="f_transition_min" type="number" step="any" value="12"></label>
<label class="fld"><span data-i18n="in_cutoff_h"></span><input id="f_cutoff_h" type="number" step="any" value="12"></label><button class="go" type="submit" data-i18n="calculate"></button></form>
<h3 data-i18n="result"></h3><div id="rows"></div>
<p class="sub" data-i18n="note"></p></section></div><section class="card" style="margin-top:18px"><h2 data-i18n="checklist"></h2>
<div class="checks" id="checks"></div><p class="sub" id="checkprog"></p></section>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"title": "Adventure Race Planner", "subtitle": "Trek, bike and paddle legs, transitions and cutoff buffer for your team — local and private.", "hero": "Multi-leg route map", "calculate": "Plan the race", "result": "Race summary", "checklist": "Team gear checklist", "check_done": "All packed — see you at the start line.", "check_left": "items still to pack before the start.", "note": "Speeds assume mixed terrain (trek 5.5, bike 18, paddle 7 km/h); bigger teams transition a little slower. Always confirm the official course, cutoffs and mandatory gear with the organiser.", "footer": "ARA 1747 · runs only on 127.0.0.1:17470 · no data leaves this machine", "in_trek_km": "Trek leg (km)", "in_bike_km": "Bike leg (km)", "in_paddle_km": "Paddle leg (km)", "in_team_size": "Team size", "in_transition_min": "Transition (min each)", "in_cutoff_h": "Cutoff (hours)", "m_total": "Total time", "m_distance": "Distance (km)", "m_buffer": "Buffer to cutoff", "m_avg": "Avg speed (km/h)", "r_leg_trek": "Trek leg", "r_leg_bike": "Bike leg", "r_leg_paddle": "Paddle leg", "r_transitions": "Transitions (2)", "r_checkpoints": "Checkpoints (~every 10 km)", "r_water": "Water per person", "r_kcal": "Est. kcal per person", "r_readiness": "Readiness score /100", "r_recommendation": "Recommendation", "rec_over_cutoff": "Over the cutoff — shorten legs or speed up transitions", "rec_tight": "Tight — protect every transition minute", "rec_steady": "Steady — a workable buffer if navigation stays clean", "rec_comfortable": "Comfortable buffer — race your own pace", "leg_trek": "Trek", "leg_bike": "Bike", "leg_paddle": "Paddle", "ta": "TA", "start": "Start", "finish": "Finish", "chk1": "Mandatory gear per person", "chk2": "Maps, compass and route notes", "chk3": "Bike repair kit and spare tube", "chk4": "PFDs and paddles checked", "chk5": "Food and electrolytes for all legs", "chk6": "Headlamps and spare batteries"}, "pt": {"title": "Planejador de Corrida de Aventura", "subtitle": "Trechos de trekking, bike e remo, transições e margem até o corte para sua equipe — local e privado.", "hero": "Mapa da rota em trechos", "calculate": "Planejar a corrida", "result": "Resumo da corrida", "checklist": "Checklist de equipamentos da equipe", "check_done": "Tudo pronto — até a largada.", "check_left": "itens ainda por arrumar antes da largada.", "note": "Velocidades assumem terreno misto (trekking 5,5, bike 18, remo 7 km/h); equipes maiores transicionam um pouco mais devagar. Confirme sempre percurso oficial, cortes e equipamentos obrigatórios com a organização.", "footer": "ARA 1747 · roda só em 127.0.0.1:17470 · nenhum dado sai desta máquina", "in_trek_km": "Trecho trekking (km)", "in_bike_km": "Trecho bike (km)", "in_paddle_km": "Trecho remo (km)", "in_team_size": "Tamanho da equipe", "in_transition_min": "Transição (min cada)", "in_cutoff_h": "Corte (horas)", "m_total": "Tempo total", "m_distance": "Distância (km)", "m_buffer": "Margem até o corte", "m_avg": "Velocidade média (km/h)", "r_leg_trek": "Trecho trekking", "r_leg_bike": "Trecho bike", "r_leg_paddle": "Trecho remo", "r_transitions": "Transições (2)", "r_checkpoints": "PCs (~a cada 10 km)", "r_water": "Água por pessoa", "r_kcal": "Kcal estimadas por pessoa", "r_readiness": "Índice de prontidão /100", "r_recommendation": "Recomendação", "rec_over_cutoff": "Acima do corte — encurte trechos ou acelere transições", "rec_tight": "Apertado — proteja cada minuto de transição", "rec_steady": "Estável — margem viável se a navegação fluir", "rec_comfortable": "Margem confortável — corra no seu ritmo", "leg_trek": "Trekking", "leg_bike": "Bike", "leg_paddle": "Remo", "ta": "AT", "start": "Largada", "finish": "Chegada", "chk1": "Equipamento obrigatório por pessoa", "chk2": "Mapas, bússola e anotações de rota", "chk3": "Kit de reparo da bike e câmara reserva", "chk4": "Coletes e remos conferidos", "chk5": "Comida e eletrólitos para todos os trechos", "chk6": "Lanternas de cabeça e pilhas reserva"}, "es": {"title": "Planificador de Carreras de Aventura", "subtitle": "Tramos de trekking, bici y remo, transiciones y margen hasta el corte para tu equipo — local y privado.", "hero": "Mapa de ruta por tramos", "calculate": "Planificar la carrera", "result": "Resumen de la carrera", "checklist": "Lista de equipo del equipo", "check_done": "Todo listo — nos vemos en la salida.", "check_left": "ítems por preparar antes de la salida.", "note": "Las velocidades suponen terreno mixto (trekking 5,5, bici 18, remo 7 km/h); los equipos grandes transicionan algo más lento. Confirma siempre recorrido oficial, cortes y equipo obligatorio con la organización.", "footer": "ARA 1747 · corre solo en 127.0.0.1:17470 · ningún dato sale de esta máquina", "in_trek_km": "Tramo trekking (km)", "in_bike_km": "Tramo bici (km)", "in_paddle_km": "Tramo remo (km)", "in_team_size": "Tamaño del equipo", "in_transition_min": "Transición (min cada una)", "in_cutoff_h": "Corte (horas)", "m_total": "Tiempo total", "m_distance": "Distancia (km)", "m_buffer": "Margen hasta el corte", "m_avg": "Velocidad media (km/h)", "r_leg_trek": "Tramo trekking", "r_leg_bike": "Tramo bici", "r_leg_paddle": "Tramo remo", "r_transitions": "Transiciones (2)", "r_checkpoints": "PCs (~cada 10 km)", "r_water": "Agua por persona", "r_kcal": "Kcal estimadas por persona", "r_readiness": "Índice de preparación /100", "r_recommendation": "Recomendación", "rec_over_cutoff": "Sobre el corte — acorta tramos o acelera transiciones", "rec_tight": "Ajustado — protege cada minuto de transición", "rec_steady": "Estable — margen viable si la navegación fluye", "rec_comfortable": "Margen cómodo — corre a tu ritmo", "leg_trek": "Trekking", "leg_bike": "Bici", "leg_paddle": "Remo", "ta": "AT", "start": "Salida", "finish": "Meta", "chk1": "Equipo obligatorio por persona", "chk2": "Mapas, brújula y notas de ruta", "chk3": "Kit de reparación de bici y cámara extra", "chk4": "Chalecos y remos revisados", "chk5": "Comida y electrolitos para todos los tramos", "chk6": "Frontales y baterías de repuesto"}};
const FIELDS = ["trek_km", "bike_km", "paddle_km", "team_size", "transition_min", "cutoff_h"];
const SELECTS = [];
let lang = localStorage.getItem("ara1747-lang") || "en";
let last = null;
const checked = new Set();
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  renderChecks();
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1747-lang", lang); applyLang();
});
function renderChecks(){
  const el = document.getElementById("checks");
  el.innerHTML = [1,2,3,4,5,6].map(i =>
    `<label class="chk${checked.has(i)?" done":""}"><input type="checkbox" data-chk="${i}" ${checked.has(i)?"checked":""}><span>${t("chk"+i)}</span></label>`).join("");
  el.querySelectorAll("input").forEach(c => c.onchange = () => {
    const i = parseInt(c.dataset.chk);
    if (c.checked) checked.add(i); else checked.delete(i);
    renderChecks();
  });
  document.getElementById("checkprog").textContent =
    checked.size + "/6 · " + (checked.size === 6 ? t("check_done") : t("check_left"));
}
function render(d){
  last = d;
  document.getElementById("metrics").innerHTML = d.metrics.map(m =>
    `<div class="metric"><b>${m.v}</b><span>${t("m_"+m.k)}</span></div>`).join("");
  document.getElementById("rows").innerHTML = "<table>" + d.rows.map(r =>
    `<tr><td>${t("r_"+r.k)}</td><td>${String(r.v).startsWith("@")?t(String(r.v).slice(1)):r.v}</td></tr>`).join("") + "</table>";
  renderHero(d);
}
function renderHero(d){
  const pts = [[40,300],[120,215],[205,255],[285,150],[370,190],[450,95],[535,140],[615,70],[665,105]];
  const colors = ["#f87171","#fbbf24","#38bdf8"];
  const totalKm = Math.max(d.legs.reduce((a,l)=>a+l.km,0), 1);
  let acc = 0; const joins = [];
  const segs = d.legs.map((l,i)=>{
    const a = acc/totalKm, b = (acc+l.km)/totalKm; acc += l.km;
    const i0 = Math.round(a*(pts.length-1)), i1 = Math.max(i0+1, Math.round(b*(pts.length-1)));
    joins.push(pts[Math.min(i1,pts.length-1)]);
    const sub = pts.slice(i0, Math.min(i1,pts.length-1)+1);
    const mid = sub[Math.floor(sub.length/2)];
    return `<polyline fill="none" stroke="${colors[i]}" stroke-width="9" stroke-linecap="round" stroke-linejoin="round" opacity=".9" points="${sub.map(p=>p.join(",")).join(" ")}"/>`+
      `<text x="${mid[0]}" y="${mid[1]-20}" fill="${colors[i]}" font-size="16" font-weight="800" text-anchor="middle">${t("leg_"+l.k)} ${l.km} km</text>`;
  }).join("");
  const cps = pts.map(p=>`<circle cx="${p[0]}" cy="${p[1]}" r="6" fill="#fff1f2" stroke="#f87171" stroke-width="2"/>`).join("");
  const tas = joins.slice(0,2).map(p=>`<g><rect x="${p[0]-3}" y="${p[1]-34}" width="30" height="19" rx="4" fill="#f87171"/><text x="${p[0]+12}" y="${p[1]-20}" fill="#450a0a" font-size="12" font-weight="800" text-anchor="middle">${t("ta")}</text></g>`).join("");
  document.getElementById("hero").innerHTML =
    `<svg viewBox="0 0 700 360"><path d="M0 330 Q 180 285 350 322 T 700 305 V360 H0 Z" fill="#2a0f14"/>` + segs + cps + tas +
    `<text x="40" y="338" fill="#fda4af" font-size="14" font-weight="700">${t("start")}</text>`+
    `<text x="665" y="80" fill="#fda4af" font-size="14" font-weight="700" text-anchor="middle">${t("finish")}</text></svg>`;
}
async function load(){ const r = await fetch("/api/demo"); render(await r.json()); }
document.getElementById("form").onsubmit = async e => {
  e.preventDefault();
  const body = {};
  FIELDS.forEach(f => body[f] = SELECTS.includes(f)
    ? document.getElementById("f_"+f).value
    : parseFloat(document.getElementById("f_"+f).value));
  const r = await fetch("/api/plan", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  render(await r.json());
};
applyLang(); load();
</script></body></html>
"####;

use crate::nucleo::{build, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub fn health_json() -> String { "{\"ok\":true,\"agente\":\"ara1747\",\"porta\":17470}".to_string() }

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/plan") => (200, "application/json", report_json(&build(parse_input(body)))),
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17470")?;
    println!("ARA 1747 Adventure Race Planner at http://127.0.0.1:17470");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}
