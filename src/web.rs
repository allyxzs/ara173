//! UI: dashboard escuro rosa/vinho, vidro, neon rosa. Herói = conversa
//! em balões; cenários de cliente difícil em pílulas e fila priorizada.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 173 — Atendimento Humanizado</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#fce7f3;
background:radial-gradient(900px 500px at 10% -10%,#831843 0,transparent 60%),
radial-gradient(720px 520px at 108% 112%,#4a044e 0,transparent 55%),#1c0714;min-height:100vh}
header{max-width:1180px;margin:0 auto;padding:28px 20px 8px;display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{margin:0;font-size:30px}h1 span{color:#f472b6}.sub{color:#f9a8d4;margin:4px 0 0}
nav{display:flex;gap:8px}nav a{color:#fbcfe8;text-decoration:none;border:1px solid #ec489955;
padding:8px 16px;border-radius:999px;background:#ffffff10;backdrop-filter:blur(8px)}
main{max-width:1180px;margin:0 auto;padding:16px 20px 44px;display:grid;grid-template-columns:1.15fr .85fr;gap:18px}
@media(max-width:880px){main{grid-template-columns:1fr}}
.vidro{background:linear-gradient(160deg,#ffffff14,#ffffff06);border:1px solid #ec489933;
border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 18px 40px #0008}
.pilulas{display:flex;flex-wrap:wrap;gap:8px;margin:12px 0}
.pilulas button{background:#ffffff10;color:#fbcfe8;border:1px solid #ec489955;border-radius:999px;
padding:8px 15px;cursor:pointer;font:inherit}
.pilulas button.ativo{background:#ec4899;color:#2a0a1c;font-weight:700}
.balao{max-width:82%;border-radius:20px;padding:14px 17px;margin:12px 0;line-height:1.5}
.cliente{background:#ffffff14;border:1px solid #f9a8d433;border-bottom-left-radius:6px}
.voce{background:linear-gradient(135deg,#ec489955,#a21caf44);border:1px solid #ec489966;
border-bottom-right-radius:6px;margin-left:auto}
.balao small{display:block;color:#f9a8d4;margin-bottom:4px}
textarea{width:100%;min-height:96px;background:#160510bb;color:#fdf2f8;border:1px solid #ec489944;
border-radius:14px;padding:12px;font:inherit}
label{font-size:12px;letter-spacing:.12em;text-transform:uppercase;color:#f472b6}
.grande{font-size:72px;font-weight:800;color:#f472b6;text-shadow:0 0 30px #ec489977;line-height:1}
.alerta{color:#fca5a5}.comp{display:grid;grid-template-columns:repeat(4,1fr);gap:10px;margin-top:14px}
.comp div{border:1px solid #ec48992a;border-radius:14px;padding:10px;text-align:center;background:#ffffff08}
.comp b{display:block;font-size:24px;color:#f9a8d4}
.fila-item{border:1px solid #ec48992a;border-radius:16px;padding:13px;margin-top:11px;background:#ffffff08}
.fila-item b{color:#f9a8d4}
.medidor{height:12px;border-radius:99px;background:#3b1027;overflow:hidden;margin-top:14px}
.medidor i{display:block;height:100%;background:linear-gradient(90deg,#be185d,#ec4899,#f9a8d4);width:0;transition:width .5s}
</style></head><body>
<header><div><h1>ARA 173 · <span>Atendimento Humanizado</span></h1>
<p class="sub">acolhimento, clareza e resolução de conflitos · 127.0.0.1:1730 · tudo local</p></div>
<nav><a href="#conversa">Conversa</a><a href="#fila">Fila</a></nav></header>
<main>
<section class="vidro" id="conversa"><h2>Treinar com cliente difícil</h2>
<div class="pilulas" id="cenarios"></div>
<div class="balao cliente"><small id="quemCliente">cliente</small><span id="msgCliente"></span></div>
<div class="balao voce"><small>você</small><span id="msgVoce"></span></div>
<label>Sua resposta</label>
<textarea id="resposta"></textarea>
<div class="medidor"><i id="medidor"></i></div>
<div style="display:flex;gap:20px;align-items:center;margin-top:16px">
<div class="grande" id="nota">–</div><div><b id="nivel"></b><div id="dicas"></div></div></div>
<div class="comp" id="componentes"></div><div id="alertas"></div></section>
<section class="vidro" id="fila"><h2>Fila por prioridade</h2>
<p style="color:#f9a8d4">Emoção + urgência decidem quem é atendido primeiro — não quem grita mais alto no sistema.</p>
<div id="listaFila"></div></section>
</main>
<script>
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
let dados=null,atual=0;
const respostasBoas=[
 'Sinto muito pelo atraso, entendo a sua frustração e você tem razão em cobrar. Já reenviar o pedido hoje com prioridade, protocolo 4821, e te aviso a cada passo até amanhã.',
 'Entendo a preocupação com a fatura, sinto muito pelo transtorno. Já solicitei o reembolso hoje, protocolo 9130, e ele cai em até 3 dias úteis; te aviso quando confirmar.',
 'Obrigado por perguntar! Primeiro você posta o item, em seguida a gente confirma o recebimento e libera a troca em até 3 dias úteis. Vou acompanhar e te aviso.',
 'Entendo a ansiedade. Ele sai hoje e chega em até 2 dias úteis; vou acompanhar e te aviso quando sair para entrega.'];
async function carregar(){
 dados=await (await fetch('/api/demo')).json();
 $('cenarios').innerHTML=dados.casos.map((c,i)=>
  '<button data-i="'+i+'">cliente '+esc(c.emocao)+'</button>').join('');
 document.querySelectorAll('#cenarios button').forEach(b=>b.onclick=()=>escolher(+b.dataset.i));
 $('listaFila').innerHTML=dados.casos.map((c,i)=>
  '<div class="fila-item"><b>'+(i+1)+'º · prioridade '+c.prioridade+'</b> · cliente '+esc(c.emocao)+
  ' · urgência '+c.urgencia+'<br>'+esc(c.cliente)+'<br>resposta atual: <b>'+c.nota+'/100</b> ('+esc(c.nivel)+')</div>').join('');
 escolher(0);
}
function escolher(i){
 atual=i;
 document.querySelectorAll('#cenarios button').forEach((b,j)=>b.classList.toggle('ativo',j===i));
 const c=dados.casos[i];
 $('quemCliente').textContent='cliente '+c.emocao+' · urgência '+c.urgencia;
 $('msgCliente').textContent=c.cliente;
 $('resposta').value=respostasBoas[i]||'';
 avaliar();
}
async function avaliar(){
 $('msgVoce').textContent=$('resposta').value;
 const c=dados.casos[atual];
 const corpo={casos:[{cliente:c.cliente,resposta:$('resposta').value,urgencia:c.urgencia}]};
 const r=await fetch('/api/avaliar',{method:'POST',headers:{'Content-Type':'application/json'},
  body:JSON.stringify(corpo)});
 const d=await r.json();
 if(d.erro){$('nivel').textContent='⚠ '+d.erro;return}
 const x=d.casos[0];
 $('nota').textContent=x.nota;$('nivel').textContent=x.nivel;
 $('medidor').style.width=x.nota+'%';
 $('dicas').innerHTML=x.dicas.map(t=>'<p>💡 '+esc(t)+'</p>').join('');
 $('alertas').innerHTML=x.alertas.map(t=>'<p class="alerta">⚠ '+esc(t)+'</p>').join('');
 $('componentes').innerHTML=Object.entries(x.componentes).map(([k,v])=>
  '<div><b>'+v+'</b>'+esc(k)+'</div>').join('');
}
$('resposta').addEventListener('input',avaliar);
carregar();
</script></body></html>
"##;
