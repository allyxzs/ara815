//! Interface web do ARA 815: projetor de slides carrossel (bandeja
//! circular, feixe de luz e tela), servido só em 127.0.0.1.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{analise_demo, apresentacao_demo, ROTEIRO_DEMO};
use crate::json::{analise_json, campo_string, escapar};
use crate::nucleo::{analisar, gerar_html, parse_roteiro, tema_por_nome};

pub const PORTA_PADRAO: u16 = 8150;

pub fn pagina() -> String {
    PAGINA.replace("__ROTEIRO_DEMO__", &escapar_html_textarea(ROTEIRO_DEMO))
}

fn escapar_html_textarea(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Roteia uma requisição já lida. Devolve (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, rota) {
        ("GET", "/") => (200, "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (200, "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ARA 815 Apresentações\"}".to_string()),
        ("GET", "/api/demo") => (200, "application/json; charset=utf-8",
            analise_json(&apresentacao_demo(), &analise_demo())),
        ("POST", "/api/analisar") => {
            let roteiro = campo_string(corpo, "roteiro").unwrap_or_default();
            match parse_roteiro(&roteiro) {
                Ok(apres) => {
                    let analise = analisar(&apres);
                    (200, "application/json; charset=utf-8", analise_json(&apres, &analise))
                }
                Err(e) => erro(&e),
            }
        }
        ("POST", "/api/gerar") => {
            let roteiro = campo_string(corpo, "roteiro").unwrap_or_default();
            let tema_nome = campo_string(corpo, "tema").unwrap_or_else(|| "cinema".into());
            match (parse_roteiro(&roteiro), tema_por_nome(&tema_nome)) {
                (Ok(apres), Ok(tema)) => {
                    let html = gerar_html(&apres, tema);
                    (200, "application/json; charset=utf-8",
                     format!("{{\"html\":\"{}\",\"bytes\":{}}}", escapar(&html), html.len()))
                }
                (Err(e), _) => erro(&e),
                (_, Err(e)) => erro(&e),
            }
        }
        ("GET", _) | ("POST", _) => (404, "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}".to_string()),
        _ => (405, "application/json; charset=utf-8",
            "{\"erro\":\"método não permitido\"}".to_string()),
    }
}

fn erro(msg: &str) -> (u16, &'static str, String) {
    (400, "application/json; charset=utf-8",
     format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 815 Apresentações em http://127.0.0.1:{} (Ctrl+C para parar)", porta);
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut stream) => {
                std::thread::spawn(move || atender(&mut stream));
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(stream: &mut TcpStream) {
    // Lê cabeçalhos + corpo inteiro (Content-Length), com teto de 512 KiB.
    let mut dados = Vec::new();
    let mut buf = [0u8; 8192];
    let mut tamanho_corpo: Option<usize> = None;
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                dados.extend_from_slice(&buf[..n]);
                if dados.len() > 512 * 1024 {
                    break;
                }
                if tamanho_corpo.is_none() {
                    if let Some(pos) = encontrar(&dados, b"\r\n\r\n") {
                        let cabecalhos = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                        let mut esperado = 0usize;
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                esperado = v.trim().parse().unwrap_or(0);
                            }
                        }
                        tamanho_corpo = Some(pos + 4 + esperado);
                    }
                }
                if let Some(total) = tamanho_corpo {
                    if dados.len() >= total {
                        break;
                    }
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&dados).into_owned();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalhos = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalhos.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("GET");
    let caminho = linha.next().unwrap_or("/");
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let status_texto = match status {
        200 => "200 OK",
        400 => "400 Bad Request",
        404 => "404 Not Found",
        _ => "405 Method Not Allowed",
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status_texto, tipo, resposta.len(), resposta);
}

fn encontrar(dados: &[u8], agulha: &[u8]) -> Option<usize> {
    dados.windows(agulha.len()).position(|j| j == agulha)
}

const PAGINA: &str = r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 815 · Apresentações — projetor carrossel</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#100e0b;color:#f4ecd9;
font-family:Georgia,'Times New Roman',serif;padding:24px}
.sala{max-width:1180px;margin:auto}
h1{margin:0;font-size:32px}h1 span{color:#e0a458}
.sub{font-family:ui-monospace,Menlo,monospace;font-size:13px;color:#b9ab8f;margin:6px 0 18px}
.palco{display:grid;grid-template-columns:.92fr 1.08fr;gap:26px;align-items:start}
@media(max-width:880px){.palco{grid-template-columns:1fr}}
/* tela de projeção */
.tela{background:linear-gradient(180deg,#f8f2e2,#e9dec6);color:#211d18;border-radius:6px;
border:10px solid #2b2620;box-shadow:0 0 70px #e0a45855,0 24px 50px #000a;
min-height:340px;padding:34px 40px;position:relative}
.tela .olho{font-family:ui-monospace,Menlo,monospace;letter-spacing:4px;font-size:12px;color:#b33a24}
.tela h2{font-size:38px;margin:.15em 0 .4em;line-height:1.1}
.tela ul{font-size:21px;line-height:1.6;padding-left:1.1em}
.tela li::marker{color:#b33a24}
.tela .nota{border-top:2px solid #b33a24;margin-top:18px;padding-top:10px;
font-style:italic;color:#6f6250;font-size:16px}
.feixe{height:54px;background:linear-gradient(180deg,#ffe9b866,#ffe9b800);
clip-path:polygon(42% 100%,58% 100%,96% 0,4% 0);margin:0 30px}
/* projetor carrossel */
.projetor{background:linear-gradient(160deg,#3a352d,#211d18);border:3px solid #0c0a08;
border-radius:14px;padding:18px;text-align:center;box-shadow:0 18px 40px #000a}
.bandeja{width:250px;height:250px;margin:6px auto;border-radius:50%;position:relative;
background:radial-gradient(circle,#4a443a 0 34%,#2e2a24 35% 70%,#1d1a16 71%);
border:4px solid #0c0a08;transition:transform .6s cubic-bezier(.3,1.4,.4,1)}
.bandeja::after{content:"";position:absolute;inset:41%;border-radius:50%;
background:radial-gradient(circle at 38% 35%,#fff3cf,#e0a458 55%,#8a5a1d);
box-shadow:0 0 34px #e0a458aa}
.moldura{position:absolute;width:52px;height:38px;margin:-19px 0 0 -26px;background:#f4ecd9;
border:3px solid #191612;border-radius:3px;color:#211d18;font-family:ui-monospace,Menlo,monospace;
font-size:13px;display:flex;align-items:center;justify-content:center;cursor:pointer}
.moldura.denso{background:#e8b4a4}.moldura.atual{outline:3px solid #e0a458}
.controles{display:flex;gap:10px;justify-content:center;align-items:center;margin-top:12px}
button{background:#c8432b;color:#fff;border:2px solid #7c2413;border-radius:4px;
padding:10px 18px;font:inherit;font-weight:bold;cursor:pointer;box-shadow:0 4px 0 #7c2413}
button:active{transform:translateY(3px);box-shadow:0 1px 0 #7c2413}
button.secundario{background:#2e2a24;border-color:#0c0a08;box-shadow:0 4px 0 #0c0a08;color:#f4ecd9}
#contador{font-family:ui-monospace,Menlo,monospace;color:#e0a458;min-width:74px}
.roteiro{margin-top:22px;background:#1d1a16;border:2px solid #0c0a08;border-radius:10px;padding:18px}
.roteiro h3{font-family:ui-monospace,Menlo,monospace;font-size:12px;letter-spacing:3px;
color:#e0a458;margin:0 0 10px;text-transform:uppercase}
textarea{width:100%;min-height:230px;background:#f4ecd9;color:#211d18;border-radius:6px;
border:2px solid #0c0a08;padding:14px;font-family:ui-monospace,Menlo,monospace;font-size:14px}
.linha{display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin-top:12px}
select{background:#f4ecd9;color:#211d18;border-radius:4px;padding:10px;font:inherit}
.ficha{font-family:ui-monospace,Menlo,monospace;font-size:13px;line-height:1.7;white-space:pre-wrap;
background:#100e0b;border-radius:6px;padding:12px 14px;margin-top:14px;color:#e8dcc0}
footer{font-family:ui-monospace,Menlo,monospace;font-size:12px;color:#8f8268;margin-top:16px}
</style></head><body>
<div class="sala">
<h1>ARA 815 · <span>Apresentações</span></h1>
<p class="sub">projetor carrossel — slides bonitos a partir de um roteiro cru · 127.0.0.1:8150 · local e privado</p>
<div class="palco">
<section>
<div class="tela" id="tela"></div>
<div class="feixe"></div>
<div class="projetor">
<div class="bandeja" id="bandeja"></div>
<div class="controles">
<button class="secundario" id="anterior">← anterior</button>
<span id="contador">– / –</span>
<button id="proximo">próximo →</button>
</div>
</div>
</section>
<section class="roteiro">
<h3>Roteiro cru (Markdown simples)</h3>
<textarea id="roteiro">__ROTEIRO_DEMO__</textarea>
<div class="linha">
<button id="analisar">Carregar na bandeja</button>
<label>tema <select id="tema">
<option value="cinema">cinema</option><option value="papel">papel</option>
<option value="oceano">oceano</option><option value="floresta">floresta</option>
</select></label>
<button class="secundario" id="baixar">Baixar HTML standalone</button>
</div>
<div class="ficha" id="ficha">carregando a bandeja…</div>
</section>
</div>
<footer># título · ## slide · - tópico · &gt; nota do apresentador · setas do teclado giram a bandeja — tudo nesta máquina, sem CDN e sem nuvem.</footer>
</div>
<script>
let dados=null,atual=0;
const esc=s=>s.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;')
 .replace(/\*\*([^*]+)\*\*/g,'<strong>$1</strong>').replace(/\*([^*]+)\*/g,'<em>$1</em>');
async function analisar(){
 const r=await fetch('/api/analisar',{method:'POST',headers:{'Content-Type':'application/json'},
  body:JSON.stringify({roteiro:document.getElementById('roteiro').value})});
 const d=await r.json();
 if(!r.ok){document.getElementById('ficha').textContent='Erro: '+d.erro;return;}
 dados=d;atual=0;desenhar();
 document.getElementById('ficha').textContent=
  d.titulo+'\n'+d.total_slides+' slides · '+d.total_topicos+' tópicos · '+
  d.total_palavras_tela+' palavras na tela\ntempo de fala '+d.tempo_total+
  ' ('+d.total_palavras_fala+' palavras a 130 ppm) · slides densos: '+d.slides_densos+
  ' · mais denso: '+d.slide_mais_denso;
}
function desenhar(){
 if(!dados)return;
 const s=dados.slides[atual];
 document.getElementById('tela').innerHTML=
  '<p class="olho">SLIDE '+s.numero+' / '+dados.total_slides+' · '+s.tempo+' · '+s.densidade.toUpperCase()+'</p>'+
  '<h2>'+esc(s.titulo)+'</h2><ul>'+s.lista_topicos.map(t=>'<li>'+esc(t)+'</li>').join('')+'</ul>'+
  (s.notas.length?'<p class="nota">'+s.notas.map(esc).join('<br>')+'</p>':'')+
  (s.alertas.length?'<p class="nota">⚠ '+s.alertas.map(esc).join(' · ')+'</p>':'');
 document.getElementById('contador').textContent=(atual+1)+' / '+dados.total_slides;
 const bandeja=document.getElementById('bandeja');bandeja.innerHTML='';
 const n=dados.total_slides;
 dados.slides.forEach((sl,i)=>{
  const ang=(i/n)*2*Math.PI-Math.PI/2;
  const m=document.createElement('div');
  m.className='moldura'+(sl.densidade==='denso'?' denso':'')+(i===atual?' atual':'');
  m.textContent=sl.numero;m.title=sl.titulo;
  m.style.left=(125+88*Math.cos(ang))+'px';m.style.top=(125+88*Math.sin(ang))+'px';
  m.style.transform='rotate('+(-atual*360/n)+'deg)';
  m.onclick=()=>{atual=i;desenhar();};
  bandeja.appendChild(m);});
 bandeja.style.transform='rotate('+(atual*360/n)+'deg)';
}
function mover(delta){if(!dados)return;
 atual=Math.max(0,Math.min(dados.total_slides-1,atual+delta));desenhar();}
document.getElementById('anterior').onclick=()=>mover(-1);
document.getElementById('proximo').onclick=()=>mover(1);
document.getElementById('analisar').onclick=analisar;
addEventListener('keydown',e=>{
 if(e.target.tagName==='TEXTAREA')return;
 if(e.key==='ArrowRight'||e.key===' ')mover(1);
 if(e.key==='ArrowLeft')mover(-1);});
document.getElementById('baixar').onclick=async()=>{
 const r=await fetch('/api/gerar',{method:'POST',headers:{'Content-Type':'application/json'},
  body:JSON.stringify({roteiro:document.getElementById('roteiro').value,
   tema:document.getElementById('tema').value})});
 const d=await r.json();if(!r.ok){alert(d.erro);return;}
 const a=document.createElement('a');
 a.href=URL.createObjectURL(new Blob([d.html],{type:'text/html'}));
 a.download='apresentacao-ara815.html';a.click();URL.revokeObjectURL(a.href);};
analisar();
</script></body></html>
"#;
