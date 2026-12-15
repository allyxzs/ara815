//! grafico.svg gerado pelo próprio código: tempo de fala e palavras por
//! slide da demonstração, determinístico byte a byte.

use crate::exemplo::analise_demo;
use crate::nucleo::{escapar_html, fmt_tempo};

pub fn grafico_svg() -> String {
    let a = analise_demo();
    let maior_tempo = a.slides.iter().map(|s| s.tempo_segundos).fold(1.0f64, f64::max);
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\" role=\"img\">\n");
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#191612\"/>\n");
    s.push_str("<text x=\"48\" y=\"52\" font-family=\"Georgia, serif\" font-size=\"26\" fill=\"#f4ecd9\">Tempo de fala por slide · demo</text>\n");
    s.push_str(&format!(
        "<text x=\"48\" y=\"80\" font-family=\"monospace\" font-size=\"13\" fill=\"#b9ab8f\">ARA 815 Apresentações — {} slides · total {} · {} slide denso</text>\n",
        a.slides.len(), fmt_tempo(a.tempo_total_segundos), a.slides_densos));
    let mut y = 118.0;
    for slide in &a.slides {
        let largura = (slide.tempo_segundos / maior_tempo * 430.0).round();
        let cor = if slide.densidade == "denso" { "#c8432b" } else { "#e0a458" };
        s.push_str(&format!(
            "<text x=\"48\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"13\" fill=\"#f4ecd9\">{}. {}</text>\n",
            y + 15.0, slide.numero, escapar_html(&slide.titulo)));
        s.push_str(&format!(
            "<rect x=\"48\" y=\"{:.0}\" width=\"{:.0}\" height=\"18\" fill=\"{}\"/>\n",
            y + 24.0, largura, cor));
        s.push_str(&format!(
            "<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"13\" fill=\"#b9ab8f\">{} · {} palavras na tela · {}</text>\n",
            58.0 + largura, y + 38.0, fmt_tempo(slide.tempo_segundos),
            slide.palavras_tela, slide.densidade));
        y += 64.0;
    }
    s.push_str("</svg>\n");
    s
}
