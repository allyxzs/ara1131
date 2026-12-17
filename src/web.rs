//! Trilingual page for ARA 1131 (EN default, PT, ES).
//! Hero: a lime spirit level (bubble) + plumb line over a desk/chair diagram.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1131 — Posture Guide</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#365314,transparent),radial-gradient(820px 520px at 112% 112%,#1a2e05,transparent),#070d04;color:#f7fee7}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(190,242,100,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ecfccb;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#a3e635,#65a30d);color:#1a2e05}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#d9f99d;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(190,242,100,.22);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.hero{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:18px;align-items:stretch}
.big{font-size:clamp(64px,10vw,104px);font-weight:900;line-height:1;color:#bef264;text-shadow:0 0 34px rgba(163,230,53,.45)}
.level{display:inline-block;border-radius:999px;padding:7px 16px;font-weight:800;background:linear-gradient(90deg,#a3e635,#65a30d);color:#1a2e05;margin-top:10px}
.tube{position:relative;height:64px;border-radius:999px;margin:26px 0 8px;background:linear-gradient(180deg,rgba(190,242,100,.30),rgba(101,163,13,.18));border:2px solid rgba(190,242,100,.55);overflow:hidden}
.tube:before,.tube:after{content:"";position:absolute;top:6px;bottom:6px;width:3px;background:rgba(247,254,231,.75);border-radius:3px}
.tube:before{left:calc(50% - 46px)}.tube:after{left:calc(50% + 43px)}
.bubble{position:absolute;top:9px;width:76px;height:42px;border-radius:999px;background:radial-gradient(circle at 35% 30%,#ffffff,#d9f99d 55%,#a3e635);box-shadow:0 0 26px rgba(163,230,53,.8);transform:translateX(-50%);transition:left .6s ease}
.caption{color:#bef264;font-size:14px}
.diagram{width:100%;height:auto;display:block}
#plumb{transform-origin:330px 18px;transition:transform .6s ease}
.items{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:14px}
.item{border-radius:22px;padding:18px;background:rgba(255,255,255,.05);border:2px solid #4d7c0f}
.item.good{border-color:#a3e635}.item.minor{border-color:#facc15}.item.moderate{border-color:#fb923c}.item.high{border-color:#f87171}
.item b{font-size:42px;display:block;margin-top:6px}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.14);margin-top:10px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#65a30d,#bef264)}
.sev{font-size:13px;font-weight:800;text-transform:uppercase;letter-spacing:.06em;color:#d9f99d}
ol.adj{margin:0;padding-left:22px;line-height:1.5}ol.adj li{margin:12px 0}
ol.adj .why{color:#d9f99d;display:block}
.sliders{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px}
.sliders label{display:block;font-weight:700}.sliders output{color:#bef264;font-weight:800}
input[type=range]{width:100%;accent-color:#a3e635}
input[type=text]{width:100%;max-width:340px;border-radius:14px;border:1px solid rgba(190,242,100,.4);background:#0c1605;color:#f7fee7;padding:11px 14px}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#bef264,#65a30d);color:#1a2e05;cursor:pointer;margin-top:16px}
.note{color:#d9f99d;font-size:14px;line-height:1.6;margin-top:16px}
.warn{border:1px solid rgba(250,204,21,.55);background:rgba(250,204,21,.08);border-radius:20px;padding:16px 18px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1131 · 127.0.0.1:11310</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>

<section class="card hero">
<div>
<h2 data-i18n="level_title"></h2>
<div class="big"><span id="overall">–</span><small style="font-size:26px"> /100</small></div>
<span class="level" id="levelpill">–</span>
<div class="tube"><div class="bubble" id="bubble" style="left:50%"></div></div>
<p class="caption" data-i18n="bubble_caption"></p>
</div>
<div>
<h2 data-i18n="diagram"></h2>
<svg class="diagram" viewBox="0 0 420 300" role="img" aria-label="desk and chair side diagram">
<line x1="20" y1="272" x2="400" y2="272" stroke="#65a30d" stroke-width="4" stroke-linecap="round"/>
<g id="plumb"><line x1="330" y1="18" x2="330" y2="150" stroke="#bef264" stroke-width="2" stroke-dasharray="5 5"/><path d="M330 150 l14 26 a16 16 0 1 1 -28 0 Z" fill="#a3e635"/></g>
<rect x="238" y="52" width="14" height="92" rx="6" fill="#bef264"/><rect x="218" y="140" width="54" height="10" rx="5" fill="#65a30d"/>
<rect x="150" y="158" width="180" height="12" rx="6" fill="#d9f99d"/><rect x="312" y="170" width="12" height="102" fill="#65a30d"/>
<circle cx="112" cy="78" r="24" fill="none" stroke="#f7fee7" stroke-width="7"/>
<path d="M112 102 L104 168 L168 168" fill="none" stroke="#f7fee7" stroke-width="9" stroke-linecap="round"/>
<path d="M108 122 L150 152 L205 150" fill="none" stroke="#bef264" stroke-width="8" stroke-linecap="round"/>
<path d="M168 168 L172 226 L214 226" fill="none" stroke="#f7fee7" stroke-width="9" stroke-linecap="round"/>
<path d="M84 104 L78 196 L150 196" fill="none" stroke="#65a30d" stroke-width="10" stroke-linecap="round"/>
<line x1="78" y1="196" x2="78" y2="262" stroke="#65a30d" stroke-width="9" stroke-linecap="round"/>
<line x1="136" y1="54" x2="232" y2="54" stroke="#a3e635" stroke-width="2" stroke-dasharray="4 5"/>
</svg>
<p class="caption" data-i18n="plumb_caption"></p>
</div>
</section>

<section class="card"><h2 data-i18n="stations"></h2><div class="pill" id="stations"></div></section>
<section class="card"><h2 data-i18n="items"></h2><div class="items" id="items"></div></section>
<section class="card"><h2 data-i18n="adjustments"></h2><ol class="adj" id="adj"></ol></section>

<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<p><label><span data-i18n="station_name"></span><br><input type="text" id="sname" value="My desk"></label></p>
<div class="sliders" id="sliders"></div>
<button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>

<p class="note warn" data-i18n="limits"></p>
</div>
<script>
const FIELDS=[["screen_top_below_eye_cm","screen_height",-30,45,32,"cm"],["screen_distance_cm","screen_distance",20,130,42,"cm"],["elbow_angle_deg","elbows",50,150,78,"°"],["feet_gap_cm","feet",0,15,4,"cm"],["lumbar_gap_cm","lumbar",0,18,11,"cm"],["wrist_angle_deg","wrists",0,45,24,"°"],["knee_angle_deg","chair",55,150,84,"°"],["desk_above_elbow_cm","desk",-18,18,7,"cm"]];
const I18N={
en:{title:"Posture Guide",subtitle:"A plumb line and spirit level for your desk: plain-language guidance on screen, elbows, feet, back, wrists, chair and desk — scored 0–100, private and offline.",level_title:"Your level",diagram:"Desk & chair, side view",bubble_caption:"Bubble centred = comfortable setup. The further it drifts, the more adjustments are waiting below.",plumb_caption:"The plumb line leans when the setup drifts from comfortable — straighten the items below to bring it back.",stations:"Example workstations",items:"Score by item",adjustments:"Adjustments, most important first",try:"Check your own desk",tryhint:"Move the sliders to match your setup, then check. Everything is calculated on this machine only.",station_name:"Workstation name",analyze:"Check my posture setup",overall:"overall",score:"score",good:"good",minor:"minor",moderate:"moderate",high:"high priority",great:"great",fair:"fair",poor:"needs work",keep_all:"Nothing urgent: every item is in the comfortable zone. Keep it up — and still get up and move regularly.",ok:"Result updated above.",err:"Could not check those values.",limits:"Honest limits: this is general guidance in simple language, not medical advice and not a professional ergonomic assessment. If pain persists, see a health professional.",screen_height:"Screen height",screen_distance:"Screen distance",elbows:"Elbows",feet:"Feet supported",lumbar:"Lower-back support",wrists:"Wrists",chair:"Chair height (knees)",desk:"Desk height",lower_screen:"Lower the screen — its top is above your eyes, so your neck tilts back. Aim for the top at or just below eye level.",raise_screen:"Raise the screen — it sits too low, so your head bends down. Books or a stand under it help; aim for the top near eye level.",keep_screen_height:"Screen height is fine: the top is at or just below eye level.",move_screen_away:"Move the screen further away — very close screens tire the eyes. About an arm's length (50–80 cm) is comfortable.",bring_screen_closer:"Bring the screen closer — leaning forward to read strains the neck. About an arm's length (50–80 cm) is comfortable.",keep_screen_distance:"Screen distance is fine: about an arm's length away.",open_elbows:"Open the elbows — they are squeezed shut. Raise the chair or lower the desk so elbows rest near a right angle (90–110°).",close_elbows:"Bring the elbows in — arms reaching far forward tire the shoulders. Move closer or raise the desk so elbows are near 90–110°.",keep_elbows:"Elbows are fine: resting near a right angle.",add_footrest:"Support your feet — dangling feet pull on the lower back. A footrest, box or stack of books so feet rest flat helps.",keep_feet:"Feet are fine: resting flat and supported.",add_lumbar_support:"Support your lower back — there is a gap behind it. A small cushion or rolled towel in the curve of the back helps.",keep_lumbar:"Lower back is fine: supported by the chair.",straighten_wrists:"Straighten the wrists — bent wrists tire quickly. Keep hands in line with forearms; lower keyboard feet or raise the chair a little.",keep_wrists:"Wrists are fine: nearly straight while typing.",raise_chair:"Raise the chair — knees bent too sharply means the seat is low. Aim for knees near a right angle (90–110°).",lower_chair:"Lower the chair — legs stretched out means the seat is high. Aim for knees near a right angle, feet flat.",keep_chair:"Chair height is fine: knees near a right angle.",lower_desk:"Lower the desk or raise the chair — the surface pushes your shoulders up. It should sit near elbow height.",raise_desk:"Raise the desk or lower the chair — hunching down to the surface strains the back. It should sit near elbow height.",keep_desk:"Desk height is fine: near elbow height."},
pt:{title:"Guia de Postura",subtitle:"Um prumo e um nível de bolha para a sua mesa: orientação em linguagem simples sobre tela, cotovelos, pés, costas, punhos, cadeira e mesa — nota de 0 a 100, privado e offline.",level_title:"Seu nível",diagram:"Mesa e cadeira, de lado",bubble_caption:"Bolha no centro = estação confortável. Quanto mais ela foge, mais ajustes esperam abaixo.",plumb_caption:"O prumo inclina quando a estação foge do confortável — ajuste os itens abaixo para trazê-lo de volta.",stations:"Estações de exemplo",items:"Nota por item",adjustments:"Ajustes, do mais importante ao menor",try:"Confira a sua mesa",tryhint:"Mova os controles até combinarem com a sua estação e confira. Tudo é calculado só nesta máquina.",station_name:"Nome da estação",analyze:"Conferir minha postura",overall:"geral",score:"nota",good:"bom",minor:"leve",moderate:"moderado",high:"prioridade alta",great:"ótimo",fair:"razoável",poor:"precisa de ajuste",keep_all:"Nada urgente: todos os itens estão na zona confortável. Continue assim — e mesmo assim levante e se mova com frequência.",ok:"Resultado atualizado acima.",err:"Não foi possível conferir esses valores.",limits:"Limites honestos: isto é orientação geral em linguagem simples, não é aconselhamento médico nem avaliação ergonômica profissional. Se a dor persistir, procure um profissional de saúde.",screen_height:"Altura da tela",screen_distance:"Distância da tela",elbows:"Cotovelos",feet:"Pés apoiados",lumbar:"Apoio lombar",wrists:"Punhos",chair:"Altura da cadeira (joelhos)",desk:"Altura da mesa",lower_screen:"Abaixe a tela — o topo está acima dos olhos e o pescoço inclina para trás. Busque o topo na altura dos olhos ou logo abaixo.",raise_screen:"Levante a tela — ela está baixa demais e a cabeça dobra para baixo. Livros ou um suporte ajudam; busque o topo perto da altura dos olhos.",keep_screen_height:"Altura da tela ok: topo na altura dos olhos ou logo abaixo.",move_screen_away:"Afaste a tela — tela muito perto cansa os olhos. Cerca de um braço de distância (50–80 cm) é confortável.",bring_screen_closer:"Aproxime a tela — inclinar-se para ler força o pescoço. Cerca de um braço de distância (50–80 cm) é confortável.",keep_screen_distance:"Distância da tela ok: cerca de um braço.",open_elbows:"Abra os cotovelos — estão fechados demais. Levante a cadeira ou abaixe a mesa para ficarem perto do ângulo reto (90–110°).",close_elbows:"Traga os cotovelos para perto — braços esticados cansam os ombros. Chegue mais perto ou levante a mesa para 90–110°.",keep_elbows:"Cotovelos ok: perto do ângulo reto.",add_footrest:"Apoie os pés — pés pendurados puxam a lombar. Um apoio, caixa ou pilha de livros para os pés ficarem planos ajuda.",keep_feet:"Pés ok: planos e apoiados.",add_lumbar_support:"Apoie a lombar — há um vão atrás das costas. Uma almofadinha ou toalha enrolada na curva das costas ajuda.",keep_lumbar:"Lombar ok: apoiada na cadeira.",straighten_wrists:"Endireite os punhos — punhos dobrados cansam rápido. Mãos alinhadas aos antebraços; abaixe os pezinhos do teclado ou levante um pouco a cadeira.",keep_wrists:"Punhos ok: quase retos ao digitar.",raise_chair:"Levante a cadeira — joelhos dobrados demais indicam assento baixo. Busque joelhos perto do ângulo reto (90–110°).",lower_chair:"Abaixe a cadeira — pernas esticadas indicam assento alto. Busque joelhos perto do ângulo reto, pés planos.",keep_chair:"Altura da cadeira ok: joelhos perto do ângulo reto.",lower_desk:"Abaixe a mesa ou levante a cadeira — a superfície empurra os ombros para cima. Ela deve ficar perto da altura dos cotovelos.",raise_desk:"Levante a mesa ou abaixe a cadeira — curvar-se até a superfície força as costas. Ela deve ficar perto da altura dos cotovelos.",keep_desk:"Altura da mesa ok: perto da altura dos cotovelos."},
es:{title:"Guía de Postura",subtitle:"Una plomada y un nivel de burbuja para tu escritorio: orientación en lenguaje simple sobre pantalla, codos, pies, espalda, muñecas, silla y mesa — nota de 0 a 100, privado y sin conexión.",level_title:"Tu nivel",diagram:"Mesa y silla, de lado",bubble_caption:"Burbuja en el centro = estación cómoda. Cuanto más se aleja, más ajustes esperan abajo.",plumb_caption:"La plomada se inclina cuando la estación se aleja de lo cómodo — ajusta los puntos de abajo para traerla de vuelta.",stations:"Estaciones de ejemplo",items:"Nota por punto",adjustments:"Ajustes, del más importante al menor",try:"Revisa tu escritorio",tryhint:"Mueve los controles hasta que coincidan con tu estación y revisa. Todo se calcula solo en esta máquina.",station_name:"Nombre de la estación",analyze:"Revisar mi postura",overall:"general",score:"nota",good:"bien",minor:"leve",moderate:"moderado",high:"prioridad alta",great:"excelente",fair:"regular",poor:"necesita ajuste",keep_all:"Nada urgente: todos los puntos están en la zona cómoda. Sigue así — y aun así levántate y muévete con frecuencia.",ok:"Resultado actualizado arriba.",err:"No se pudieron revisar esos valores.",limits:"Límites honestos: esto es orientación general en lenguaje simple, no es consejo médico ni una evaluación ergonómica profesional. Si el dolor persiste, consulta a un profesional de salud.",screen_height:"Altura de la pantalla",screen_distance:"Distancia de la pantalla",elbows:"Codos",feet:"Pies apoyados",lumbar:"Apoyo lumbar",wrists:"Muñecas",chair:"Altura de la silla (rodillas)",desk:"Altura de la mesa",lower_screen:"Baja la pantalla — su borde superior está sobre tus ojos y el cuello se inclina hacia atrás. Busca el borde a la altura de los ojos o justo debajo.",raise_screen:"Sube la pantalla — está demasiado baja y la cabeza se dobla hacia abajo. Libros o un soporte ayudan; busca el borde cerca de la altura de los ojos.",keep_screen_height:"Altura de la pantalla bien: borde a la altura de los ojos o justo debajo.",move_screen_away:"Aleja la pantalla — muy cerca cansa la vista. Cerca de un brazo de distancia (50–80 cm) es cómodo.",bring_screen_closer:"Acerca la pantalla — inclinarse para leer fuerza el cuello. Cerca de un brazo de distancia (50–80 cm) es cómodo.",keep_screen_distance:"Distancia de la pantalla bien: cerca de un brazo.",open_elbows:"Abre los codos — están demasiado cerrados. Sube la silla o baja la mesa para que queden cerca del ángulo recto (90–110°).",close_elbows:"Acerca los codos — brazos muy estirados cansan los hombros. Acércate o sube la mesa para 90–110°.",keep_elbows:"Codos bien: cerca del ángulo recto.",add_footrest:"Apoya los pies — pies colgando tiran de la zona lumbar. Un reposapiés, caja o pila de libros para que queden planos ayuda.",keep_feet:"Pies bien: planos y apoyados.",add_lumbar_support:"Apoya la zona lumbar — hay un hueco detrás de la espalda. Un cojín pequeño o toalla enrollada en la curva de la espalda ayuda.",keep_lumbar:"Zona lumbar bien: apoyada en la silla.",straighten_wrists:"Endereza las muñecas — muñecas dobladas se cansan rápido. Manos alineadas con los antebrazos; baja las patitas del teclado o sube un poco la silla.",keep_wrists:"Muñecas bien: casi rectas al escribir.",raise_chair:"Sube la silla — rodillas demasiado dobladas indican asiento bajo. Busca rodillas cerca del ángulo recto (90–110°).",lower_chair:"Baja la silla — piernas estiradas indican asiento alto. Busca rodillas cerca del ángulo recto, pies planos.",keep_chair:"Altura de la silla bien: rodillas cerca del ángulo recto.",lower_desk:"Baja la mesa o sube la silla — la superficie empuja los hombros hacia arriba. Debe quedar cerca de la altura de los codos.",raise_desk:"Sube la mesa o baja la silla — encorvarse hasta la superficie fuerza la espalda. Debe quedar cerca de la altura de los codos.",keep_desk:"Altura de la mesa bien: cerca de la altura de los codos."}};
let lang=localStorage.getItem("ara1131-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const sliders=document.getElementById("sliders");
sliders.innerHTML=FIELDS.map(f=>'<label><span data-i18n="'+f[1]+'"></span> <output id="o-'+f[0]+'">'+f[4]+f[5]+'</output><input type="range" id="s-'+f[0]+'" min="'+f[2]+'" max="'+f[3]+'" value="'+f[4]+'"></label>').join("");
FIELDS.forEach(f=>{document.getElementById("s-"+f[0]).oninput=e=>{document.getElementById("o-"+f[0]).textContent=e.target.value+f[5];};});
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],a=data.ranking[sel];
 document.getElementById("overall").textContent=a.overall.toFixed(1);
 document.getElementById("levelpill").textContent=t[a.level]+" · "+a.station;
 const left=Math.max(9,Math.min(91,50+(78-a.overall)*0.55));
 document.getElementById("bubble").style.left=left+"%";
 document.getElementById("plumb").style.transform="rotate("+((78-a.overall)*0.22)+"deg)";
 document.getElementById("stations").innerHTML=data.ranking.map((r,i)=>'<button data-i="'+i+'" class="'+(i===sel?"on":"")+'">'+r.station+" · "+r.overall.toFixed(1)+"</button>").join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 document.getElementById("items").innerHTML=a.items.map(it=>'<div class="item '+it.severity+'"><span class="sev">'+t[it.severity]+'</span><strong style="display:block;margin-top:4px">'+t[it.key]+'</strong><b>'+it.score.toFixed(1)+'</b><div class="bar"><i style="width:'+it.score+'%"></i></div></div>').join("");
 document.getElementById("adj").innerHTML=a.adjustments.length?a.adjustments.map(it=>'<li><strong>'+t[it.key]+" — "+it.score.toFixed(1)+" ("+t[it.severity]+')</strong><span class="why">'+t[it.advice]+"</span></li>").join(""):'<li>'+t.keep_all+"</li>";}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1131-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{const st={station:document.getElementById("sname").value||"My desk"};
 FIELDS.forEach(f=>st[f[0]]=+document.getElementById("s-"+f[0]).value);
 try{const r=await fetch("/api/assess",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({stations:[st]})});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"##;
