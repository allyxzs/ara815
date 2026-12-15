//! Testes de integração do ARA 815 · Apresentações: âncoras da demo,
//! parser, densidade, tempo de fala, HTML standalone, notas, API e gráfico.

use ara815::exemplo::{analise_demo, apresentacao_demo, ROTEIRO_DEMO};
use ara815::grafico::grafico_svg;
use ara815::json::campo_string;
use ara815::nucleo::{
    analisar, exportar_notas, fmt_tempo, gerar_html, inline_html, parse_roteiro, relatorio_texto,
    tema_por_nome,
};
use ara815::web::{pagina, rotear};

#[test]
fn demo_ancoras() {
    let a = analise_demo();
    assert_eq!(a.titulo, "Slides que respiram");
    assert_eq!(a.slides.len(), 5);
    assert_eq!(a.total_topicos, 16);
    assert_eq!(a.total_palavras_tela, 157);
    assert_eq!(a.total_palavras_fala, 151);
    assert_eq!(fmt_tempo(a.tempo_total_segundos), "1:10");
    assert_eq!(a.slides_densos, 1);
    assert_eq!(a.slide_mais_denso, 3);
    let denso = &a.slides[2];
    assert_eq!(denso.topicos, 7);
    assert_eq!(denso.palavras_tela, 109);
    assert_eq!(denso.densidade, "denso");
    assert_eq!(denso.alertas.len(), 2);
    assert_eq!(fmt_tempo(a.slides[0].tempo_segundos), "0:14");
}

#[test]
fn demo_relatorio_contem_valores() {
    let r = relatorio_texto(&analise_demo());
    assert!(r.contains("5 slides · 16 tópicos · 157 palavras na tela"));
    assert!(r.contains("tempo estimado de fala 1:10 (151 palavras a 130 ppm)"));
    assert!(r.contains("alerta: 7 tópicos (limite 6)"));
    assert!(r.contains("Slides densos: 1 · slide mais denso: 3"));
}

#[test]
fn parser_roteiro_completo() {
    let apres = parse_roteiro("# Título\nSubtítulo aqui\n\n## Um\n- a\n* b\n> nota um\n\n---\n## Dois\n- c\n").unwrap();
    assert_eq!(apres.titulo, "Título");
    assert_eq!(apres.subtitulo, "Subtítulo aqui");
    assert_eq!(apres.slides.len(), 2);
    assert_eq!(apres.slides[0].topicos, vec!["a", "b"]);
    assert_eq!(apres.slides[0].notas, vec!["nota um"]);
    assert_eq!(apres.slides[1].titulo, "Dois");
}

#[test]
fn parser_recusa_roteiro_invalido() {
    assert!(parse_roteiro("# Só título\n").is_err());
    assert!(parse_roteiro("- tópico solto\n## Slide\n- ok\n").is_err());
    assert!(parse_roteiro("> nota solta\n## Slide\n- ok\n").is_err());
}

#[test]
fn tempo_sem_nota_usa_topicos_e_alerta() {
    let apres = parse_roteiro("# T\n## S\n- um dois três quatro cinco seis sete oito nove dez\n").unwrap();
    let a = analisar(&apres);
    assert_eq!(a.slides[0].palavras_fala, 10);
    assert!(a.slides[0].alertas.iter().any(|x| x.contains("sem nota")));
    // 130 palavras = 60 segundos exatos
    let longo = format!("# T\n## S\n- x\n> {}\n", "palavra ".repeat(130));
    let a = analisar(&parse_roteiro(&longo).unwrap());
    assert_eq!(fmt_tempo(a.tempo_total_segundos), "1:00");
}

#[test]
fn densidade_atencao() {
    let roteiro = format!("# T\n## S\n{}\n> nota\n", "- tópico curto\n".repeat(6));
    let a = analisar(&parse_roteiro(&roteiro).unwrap());
    assert_eq!(a.slides[0].densidade, "atenção");
}

#[test]
fn html_standalone_navegavel_e_seguro() {
    let apres = apresentacao_demo();
    let html = gerar_html(&apres, tema_por_nome("cinema").unwrap());
    assert!(html.contains("<title>Slides que respiram</title>"));
    assert_eq!(html.matches("<section class=\"slide").count(), 6); // capa + 5
    assert!(html.contains("ArrowRight"));
    assert!(html.contains("mostrar-notas"));
    assert!(!html.contains("http://") && !html.contains("https://"));
    assert!(html.contains("<strong>seis tópicos</strong>"));
    assert_eq!(html.len(), 5346);
    assert!(tema_por_nome("neon").is_err());
    let perigoso = parse_roteiro("# <script>\n## S\n- <b>x</b>\n").unwrap();
    let html = gerar_html(&perigoso, tema_por_nome("papel").unwrap());
    assert!(!html.contains("<title><script>"));
    assert!(html.contains("&lt;script&gt;"));
}

#[test]
fn inline_html_marcadores() {
    assert_eq!(inline_html("**a** e *b* e `c`"),
               "<strong>a</strong> e <em>b</em> e <code>c</code>");
    assert_eq!(inline_html("2 * 3"), "2 * 3");
    assert_eq!(inline_html("<b>"), "&lt;b&gt;");
}

#[test]
fn notas_exportadas() {
    let notas = exportar_notas(&apresentacao_demo());
    assert!(notas.contains("# Notas do apresentador — Slides que respiram"));
    assert!(notas.contains("Tempo total estimado: 1:10"));
    assert!(notas.contains("## 3. Tudo que já tentamos e não funcionou (0:13)"));
}

#[test]
fn grafico_deterministico() {
    let g = grafico_svg();
    assert_eq!(g, grafico_svg());
    assert!(g.contains("5 slides · total 1:10 · 1 slide denso"));
    assert!(g.contains("109 palavras na tela · denso"));
}

#[test]
fn api_rotas() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":true"));
    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"total_slides\":5"));
    assert!(corpo.contains("\"tempo_total\":\"1:10\""));
    assert_eq!(rotear("GET", "/nada", "").0, 404);
    assert_eq!(rotear("DELETE", "/api/demo", "").0, 405);
    let pedido = format!("{{\"roteiro\":\"{}\"}}",
                         ara815::json::escapar("# T\n## S\n- um\n> nota\n"));
    let (status, _, corpo) = rotear("POST", "/api/analisar", &pedido);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"total_slides\":1"));
    let (status, _, _) = rotear("POST", "/api/analisar", "{\"roteiro\":\"sem slides\"}");
    assert_eq!(status, 400);
    let pedido = format!("{{\"roteiro\":\"{}\",\"tema\":\"oceano\"}}",
                         ara815::json::escapar(ROTEIRO_DEMO));
    let (status, _, corpo) = rotear("POST", "/api/gerar", &pedido);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"bytes\":"));
}

#[test]
fn json_campo_string_escapes() {
    assert_eq!(campo_string("{\"a\":\"x\\ny\\u00e7\\\"z\"}", "a").unwrap(), "x\nyç\"z");
    assert!(campo_string("{}", "a").is_none());
}

#[test]
fn pagina_projetor_offline() {
    let p = pagina();
    assert!(p.contains("projetor carrossel"));
    assert!(p.contains("bandeja"));
    assert!(p.contains("Slides que respiram"));
    assert!(!p.contains("https://") && !p.contains("cdn"));
}
