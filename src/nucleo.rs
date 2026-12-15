//! Núcleo do ARA 815 · Apresentações.
//!
//! Parser de roteiro Markdown simples, detecção de slides densos, tempo
//! estimado de fala, exportação HTML standalone navegável por teclado,
//! temas por paleta e exportação de notas do apresentador. Só stdlib.

pub const PALAVRAS_POR_MINUTO: f64 = 130.0;
pub const LIMITE_TOPICOS: usize = 6;
pub const LIMITE_PALAVRAS_TELA: usize = 60;

#[derive(Debug, Clone, PartialEq)]
pub struct Slide {
    pub titulo: String,
    pub topicos: Vec<String>,
    pub notas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Apresentacao {
    pub titulo: String,
    pub subtitulo: String,
    pub slides: Vec<Slide>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnaliseSlide {
    pub numero: usize,
    pub titulo: String,
    pub topicos: usize,
    pub palavras_tela: usize,
    pub palavras_nota: usize,
    pub palavras_fala: usize,
    pub tempo_segundos: f64,
    pub densidade: &'static str, // "leve" | "atenção" | "denso"
    pub alertas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub titulo: String,
    pub slides: Vec<AnaliseSlide>,
    pub total_topicos: usize,
    pub total_palavras_tela: usize,
    pub total_palavras_fala: usize,
    pub tempo_total_segundos: f64,
    pub slides_densos: usize,
    pub slide_mais_denso: usize, // número (1-based) do slide com mais palavras na tela
}

pub struct Tema {
    pub nome: &'static str,
    pub fundo: &'static str,
    pub tinta: &'static str,
    pub destaque: &'static str,
    pub suave: &'static str,
}

pub const TEMAS: &[Tema] = &[
    Tema { nome: "cinema", fundo: "#191612", tinta: "#f4ecd9", destaque: "#e0a458", suave: "#b9ab8f" },
    Tema { nome: "papel", fundo: "#f6efe0", tinta: "#211d18", destaque: "#b33a24", suave: "#6f6250" },
    Tema { nome: "oceano", fundo: "#10283f", tinta: "#eef3f8", destaque: "#e8a33d", suave: "#9db6cc" },
    Tema { nome: "floresta", fundo: "#1d2b22", tinta: "#f0ecd9", destaque: "#d96f32", suave: "#a9bfa9" },
];

pub fn tema_por_nome(nome: &str) -> Result<&'static Tema, String> {
    TEMAS.iter().find(|t| t.nome == nome).ok_or_else(|| {
        format!("tema desconhecido: {} (use {})", nome,
                TEMAS.iter().map(|t| t.nome).collect::<Vec<_>>().join(", "))
    })
}

pub fn contar_palavras(texto: &str) -> usize {
    texto.split_whitespace().filter(|p| p.chars().any(|c| c.is_alphanumeric())).count()
}

/// Interpreta um roteiro Markdown simples:
/// `# Título`, linha solta antes dos slides = subtítulo, `## Slide`,
/// `- tópico` (ou `*`), `> nota do apresentador`, `---` separa slides.
pub fn parse_roteiro(roteiro: &str) -> Result<Apresentacao, String> {
    let mut titulo = String::new();
    let mut subtitulo = String::new();
    let mut slides: Vec<Slide> = Vec::new();
    for linha_bruta in roteiro.lines() {
        let linha = linha_bruta.trim_end();
        let limpa = linha.trim();
        if limpa.is_empty() {
            continue;
        }
        if let Some(t) = limpa.strip_prefix("## ") {
            slides.push(Slide { titulo: t.trim().to_string(), topicos: vec![], notas: vec![] });
        } else if let Some(t) = limpa.strip_prefix("# ") {
            if titulo.is_empty() {
                titulo = t.trim().to_string();
            } else {
                slides.push(Slide { titulo: t.trim().to_string(), topicos: vec![], notas: vec![] });
            }
        } else if limpa == "---" {
            slides.push(Slide { titulo: String::new(), topicos: vec![], notas: vec![] });
        } else if let Some(nota) = limpa.strip_prefix('>') {
            match slides.last_mut() {
                Some(s) => s.notas.push(nota.trim().to_string()),
                None => return Err("nota do apresentador antes do primeiro slide (## ...)".into()),
            }
        } else if let Some(topico) = limpa.strip_prefix("- ").or_else(|| limpa.strip_prefix("* ")) {
            match slides.last_mut() {
                Some(s) => s.topicos.push(topico.trim().to_string()),
                None => return Err("tópico antes do primeiro slide (## ...)".into()),
            }
        } else if slides.is_empty() {
            if subtitulo.is_empty() {
                subtitulo = limpa.to_string();
            } else {
                subtitulo.push(' ');
                subtitulo.push_str(limpa);
            }
        } else if let Some(s) = slides.last_mut() {
            s.topicos.push(limpa.to_string());
        }
    }
    if titulo.is_empty() {
        titulo = "Apresentação sem título".to_string();
    }
    // Remove slides vazios criados por separadores duplicados.
    slides.retain(|s| !s.titulo.is_empty() || !s.topicos.is_empty() || !s.notas.is_empty());
    for (i, s) in slides.iter_mut().enumerate() {
        if s.titulo.is_empty() {
            s.titulo = format!("Slide {}", i + 1);
        }
    }
    if slides.is_empty() {
        return Err("roteiro sem slides: use '## Título do slide' para criar slides".into());
    }
    Ok(Apresentacao { titulo, subtitulo, slides })
}

pub fn analisar(apres: &Apresentacao) -> Analise {
    let mut slides = Vec::new();
    for (i, s) in apres.slides.iter().enumerate() {
        let palavras_tela = contar_palavras(&s.titulo)
            + s.topicos.iter().map(|t| contar_palavras(t)).sum::<usize>();
        let palavras_nota: usize = s.notas.iter().map(|n| contar_palavras(n)).sum();
        // Quem fala é a nota; sem nota, estima-se pela leitura dos tópicos.
        let palavras_fala = if palavras_nota > 0 {
            palavras_nota
        } else {
            s.topicos.iter().map(|t| contar_palavras(t)).sum()
        };
        let mut alertas = Vec::new();
        if s.topicos.len() > LIMITE_TOPICOS {
            alertas.push(format!("{} tópicos (limite {})", s.topicos.len(), LIMITE_TOPICOS));
        }
        if palavras_tela > LIMITE_PALAVRAS_TELA {
            alertas.push(format!("{} palavras na tela (limite {})", palavras_tela, LIMITE_PALAVRAS_TELA));
        }
        if s.notas.is_empty() {
            alertas.push("sem nota do apresentador".to_string());
        }
        let densidade = if s.topicos.len() > LIMITE_TOPICOS || palavras_tela > LIMITE_PALAVRAS_TELA {
            "denso"
        } else if s.topicos.len() > 5 || palavras_tela > 40 {
            "atenção"
        } else {
            "leve"
        };
        slides.push(AnaliseSlide {
            numero: i + 1,
            titulo: s.titulo.clone(),
            topicos: s.topicos.len(),
            palavras_tela,
            palavras_nota,
            palavras_fala,
            tempo_segundos: palavras_fala as f64 / PALAVRAS_POR_MINUTO * 60.0,
            densidade,
            alertas,
        });
    }
    let slide_mais_denso = slides.iter()
        .max_by_key(|s| s.palavras_tela)
        .map(|s| s.numero)
        .unwrap_or(0);
    Analise {
        titulo: apres.titulo.clone(),
        total_topicos: slides.iter().map(|s| s.topicos).sum(),
        total_palavras_tela: slides.iter().map(|s| s.palavras_tela).sum(),
        total_palavras_fala: slides.iter().map(|s| s.palavras_fala).sum(),
        tempo_total_segundos: slides.iter().map(|s| s.tempo_segundos).sum(),
        slides_densos: slides.iter().filter(|s| s.densidade == "denso").count(),
        slide_mais_denso,
        slides,
    }
}

pub fn fmt_tempo(segundos: f64) -> String {
    let total = segundos.round() as i64;
    format!("{}:{:02}", total / 60, total % 60)
}

pub fn fmt1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

pub fn relatorio_texto(a: &Analise) -> String {
    let mut s = String::new();
    s.push_str(&format!("Apresentação: {}\n", a.titulo));
    s.push_str(&format!(
        "{} slides · {} tópicos · {} palavras na tela · tempo estimado de fala {} ({} palavras a {} ppm)\n",
        a.slides.len(), a.total_topicos, a.total_palavras_tela,
        fmt_tempo(a.tempo_total_segundos), a.total_palavras_fala,
        PALAVRAS_POR_MINUTO as i64));
    for slide in &a.slides {
        let titulo_curto: String = if slide.titulo.chars().count() > 28 {
            format!("{}…", slide.titulo.chars().take(27).collect::<String>())
        } else {
            slide.titulo.clone()
        };
        s.push_str(&format!(
            "  {:>2}. {:<28} {} tópicos · {} palavras · {} · {}\n",
            slide.numero, titulo_curto, slide.topicos, slide.palavras_tela,
            fmt_tempo(slide.tempo_segundos), slide.densidade));
        for alerta in &slide.alertas {
            s.push_str(&format!("      alerta: {}\n", alerta));
        }
    }
    s.push_str(&format!(
        "Slides densos: {} · slide mais denso: {}\n", a.slides_densos, a.slide_mais_denso));
    s
}

pub fn escapar_html(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Inline simples e seguro: **negrito**, *itálico*, `código`.
pub fn inline_html(texto: &str) -> String {
    let esc = escapar_html(texto);
    let mut saida = String::new();
    let mut resto = esc.as_str();
    loop {
        // procura o marcador mais cedo entre **, * e `
        let mut melhor: Option<(usize, &str, &str, &str)> = None;
        for (marca, abre, fecha) in [("**", "<strong>", "</strong>"),
                                     ("`", "<code>", "</code>"),
                                     ("*", "<em>", "</em>")] {
            if let Some(pos) = resto.find(marca) {
                if melhor.map(|(p, _, _, _)| pos < p).unwrap_or(true) {
                    melhor = Some((pos, marca, abre, fecha));
                }
            }
        }
        let Some((pos, marca, abre, fecha)) = melhor else {
            saida.push_str(resto);
            break;
        };
        let depois = &resto[pos + marca.len()..];
        match depois.find(marca) {
            Some(fim) if fim > 0 => {
                saida.push_str(&resto[..pos]);
                saida.push_str(abre);
                saida.push_str(&depois[..fim]);
                saida.push_str(fecha);
                resto = &depois[fim + marca.len()..];
            }
            _ => {
                saida.push_str(&resto[..pos + marca.len()]);
                resto = depois;
            }
        }
    }
    saida
}

/// HTML standalone da apresentação: um arquivo só, sem CDN, navegação por
/// teclado (←/→/espaço), clique, tecla N mostra as notas, contador e barra
/// de progresso. Imprimir mostra todos os slides.
pub fn gerar_html(apres: &Apresentacao, tema: &Tema) -> String {
    let analise = analisar(apres);
    let mut slides_html = String::new();
    // Slide de capa
    slides_html.push_str(&format!(
        "<section class=\"slide capa\"><p class=\"olho\">ARA 815 · APRESENTAÇÕES</p>\
         <h1>{}</h1>{}<p class=\"meta\">{} slides · tempo estimado {}</p></section>\n",
        inline_html(&apres.titulo),
        if apres.subtitulo.is_empty() { String::new() }
        else { format!("<p class=\"subtitulo\">{}</p>", inline_html(&apres.subtitulo)) },
        apres.slides.len(), fmt_tempo(analise.tempo_total_segundos)));
    for (s, a) in apres.slides.iter().zip(analise.slides.iter()) {
        let topicos: String = s.topicos.iter()
            .map(|t| format!("<li>{}</li>", inline_html(t))).collect();
        let notas: String = s.notas.iter()
            .map(|n| format!("<p>{}</p>", inline_html(n))).collect();
        slides_html.push_str(&format!(
            "<section class=\"slide\"><p class=\"olho\">{} / {} · {}</p><h2>{}</h2>\
             <ul>{}</ul><aside class=\"notas\">{}</aside></section>\n",
            a.numero, apres.slides.len(), fmt_tempo(a.tempo_segundos),
            inline_html(&s.titulo), topicos, notas));
    }
    format!(r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{titulo}</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;background:{fundo};color:{tinta};
font-family:Georgia,'Times New Roman',serif;overflow:hidden}}
.slide{{display:none;min-height:100vh;padding:9vh 11vw;flex-direction:column;justify-content:center}}
.slide.ativo{{display:flex}}
.olho{{font-family:ui-monospace,Menlo,monospace;letter-spacing:4px;font-size:13px;color:{destaque}}}
h1{{font-size:64px;line-height:1.05;margin:.2em 0}}h2{{font-size:46px;margin:.15em 0 .5em}}
.subtitulo{{font-size:26px;font-style:italic;color:{suave}}}
.meta{{font-family:ui-monospace,Menlo,monospace;color:{suave}}}
ul{{font-size:27px;line-height:1.65;padding-left:1.1em}}li::marker{{color:{destaque}}}
code{{font-family:ui-monospace,Menlo,monospace;background:{suave}33;padding:0 .3em;border-radius:4px}}
.notas{{display:none;margin-top:4vh;border-top:2px solid {destaque};padding-top:2vh;
font-size:19px;color:{suave}}}body.mostrar-notas .notas{{display:block}}
#barra{{position:fixed;left:0;bottom:0;height:6px;background:{destaque};transition:width .25s}}
#contador{{position:fixed;right:22px;bottom:16px;font-family:ui-monospace,Menlo,monospace;color:{suave}}}
#dica{{position:fixed;left:22px;bottom:16px;font-family:ui-monospace,Menlo,monospace;
font-size:12px;color:{suave}}}
@media print{{body{{overflow:visible}}.slide{{display:flex;min-height:auto;page-break-after:always}}
#barra,#contador,#dica{{display:none}}}}
</style></head><body>
{slides}<div id="barra"></div><div id="contador"></div>
<div id="dica">← → ou espaço navega · N notas · F tela cheia</div>
<script>
const slides=[...document.querySelectorAll('.slide')];let atual=0;
function mostrar(n){{atual=Math.max(0,Math.min(slides.length-1,n));
 slides.forEach((s,i)=>s.classList.toggle('ativo',i===atual));
 document.getElementById('contador').textContent=(atual+1)+' / '+slides.length;
 document.getElementById('barra').style.width=((atual+1)/slides.length*100)+'%';}}
addEventListener('keydown',e=>{{
 if(['ArrowRight',' ','PageDown'].includes(e.key))mostrar(atual+1);
 else if(['ArrowLeft','PageUp'].includes(e.key))mostrar(atual-1);
 else if(e.key==='Home')mostrar(0);else if(e.key==='End')mostrar(slides.length-1);
 else if(e.key.toLowerCase()==='n')document.body.classList.toggle('mostrar-notas');
 else if(e.key.toLowerCase()==='f')document.documentElement.requestFullscreen();}});
addEventListener('click',e=>mostrar(atual+(e.clientX<innerWidth/3?-1:1)));
mostrar(0);
</script></body></html>
"#,
        titulo = escapar_html(&apres.titulo), fundo = tema.fundo, tinta = tema.tinta,
        destaque = tema.destaque, suave = tema.suave, slides = slides_html)
}

/// Notas do apresentador em Markdown, com tempo estimado por slide.
pub fn exportar_notas(apres: &Apresentacao) -> String {
    let analise = analisar(apres);
    let mut s = format!("# Notas do apresentador — {}\n\nTempo total estimado: {} ({} palavras a {} ppm)\n",
                        apres.titulo, fmt_tempo(analise.tempo_total_segundos),
                        analise.total_palavras_fala, PALAVRAS_POR_MINUTO as i64);
    for (slide, a) in apres.slides.iter().zip(analise.slides.iter()) {
        s.push_str(&format!("\n## {}. {} ({})\n", a.numero, slide.titulo, fmt_tempo(a.tempo_segundos)));
        if slide.notas.is_empty() {
            s.push_str("\n_(sem nota — tempo estimado pela leitura dos tópicos)_\n");
        }
        for nota in &slide.notas {
            s.push_str(&format!("\n{}\n", nota));
        }
    }
    s
}
