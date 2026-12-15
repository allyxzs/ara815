//! JSON mínimo (só stdlib): escapar strings, montar a análise e ler um
//! campo string do corpo de um POST.

use crate::nucleo::{fmt_tempo, Analise, Apresentacao};

pub fn escapar(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len() + 2);
    for c in texto.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s
}

fn lista_strings(itens: &[String]) -> String {
    let partes: Vec<String> = itens.iter().map(|i| format!("\"{}\"", escapar(i))).collect();
    format!("[{}]", partes.join(","))
}

pub fn analise_json(apres: &Apresentacao, a: &Analise) -> String {
    let slides: Vec<String> = apres.slides.iter().zip(a.slides.iter()).map(|(s, an)| {
        format!(
            "{{\"numero\":{},\"titulo\":\"{}\",\"topicos\":{},\"lista_topicos\":{},\
             \"notas\":{},\"palavras_tela\":{},\"palavras_nota\":{},\"palavras_fala\":{},\
             \"tempo_segundos\":{:.1},\"tempo\":\"{}\",\"densidade\":\"{}\",\"alertas\":{}}}",
            an.numero, escapar(&s.titulo), an.topicos, lista_strings(&s.topicos),
            lista_strings(&s.notas), an.palavras_tela, an.palavras_nota,
            an.palavras_fala, an.tempo_segundos, fmt_tempo(an.tempo_segundos),
            an.densidade, lista_strings(&an.alertas))
    }).collect();
    format!(
        "{{\"titulo\":\"{}\",\"subtitulo\":\"{}\",\"slides\":[{}],\"total_slides\":{},\
         \"total_topicos\":{},\"total_palavras_tela\":{},\"total_palavras_fala\":{},\
         \"tempo_total_segundos\":{:.1},\"tempo_total\":\"{}\",\"slides_densos\":{},\
         \"slide_mais_denso\":{}}}",
        escapar(&apres.titulo), escapar(&apres.subtitulo), slides.join(","),
        a.slides.len(), a.total_topicos, a.total_palavras_tela, a.total_palavras_fala,
        a.tempo_total_segundos, fmt_tempo(a.tempo_total_segundos),
        a.slides_densos, a.slide_mais_denso)
}

/// Lê um campo string de um objeto JSON simples, com escapes \" \\ \n \uXXXX.
pub fn campo_string(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let mut chars = resto.strip_prefix('"')?.chars();
    let mut saida = String::new();
    loop {
        match chars.next()? {
            '"' => return Some(saida),
            '\\' => match chars.next()? {
                'n' => saida.push('\n'),
                'r' => saida.push('\r'),
                't' => saida.push('\t'),
                '"' => saida.push('"'),
                '\\' => saida.push('\\'),
                '/' => saida.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let codigo = u32::from_str_radix(&hex, 16).ok()?;
                    saida.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                }
                outro => saida.push(outro),
            },
            c => saida.push(c),
        }
    }
}
