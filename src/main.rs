//! CLI do ARA 815 · Apresentações: demo, gerar, analisar, notas, temas,
//! grafico, serve, help.

use std::process::ExitCode;

use ara815::exemplo::{analise_demo, apresentacao_demo, ROTEIRO_DEMO};
use ara815::grafico::grafico_svg;
use ara815::nucleo::{
    analisar, exportar_notas, gerar_html, parse_roteiro, relatorio_texto, tema_por_nome, TEMAS,
};
use ara815::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 815 · Apresentações — slides bonitos a partir de um roteiro cru
Roteiro Markdown simples vira apresentação HTML standalone, com detecção
de slides densos e tempo estimado de fala. 100% local, em português.

Uso:
  ara815 demo                          análise da apresentação de demonstração
  ara815 gerar roteiro.md saida.html   gera o HTML standalone (navegável por teclado)
  ara815 analisar [roteiro.md]         densidade e tempo por slide (padrão: demo)
  ara815 notas roteiro.md [saida.md]   exporta as notas do apresentador
  ara815 temas                         lista as paletas disponíveis
  ara815 grafico [caminho]             gera o SVG de tempo por slide (padrão: assets/grafico.svg)
  ara815 serve [porta]                 projetor carrossel em http://127.0.0.1:8150/
  ara815 --version                     versão
  ara815 help                          esta ajuda

Opções:
  --tema NOME    paleta do HTML gerado: cinema (padrão), papel, oceano, floresta

Formato do roteiro:
  # Título da apresentação
  Subtítulo opcional
  ## Título do slide
  - tópico (aceita **negrito**, *itálico* e `código`)
  > nota do apresentador

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "demo" => {
            println!("ARA 815 · Apresentações — demonstração");
            print!("{}", relatorio_texto(&analise_demo()));
            ExitCode::SUCCESS
        }
        "gerar" => gerar_cli(&args[1..]),
        "analisar" => analisar_cli(&args[1..]),
        "notas" => notas_cli(&args[1..]),
        "temas" => {
            for tema in TEMAS {
                println!("{:<10} fundo {} · tinta {} · destaque {} · suave {}",
                         tema.nome, tema.fundo, tema.tinta, tema.destaque, tema.suave);
            }
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {}", caminho);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui gravar {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "serve" => {
            let porta_arg = match args.get(1).map(|s| s.as_str()) {
                Some("--porta") => args.get(2).cloned(),
                outro => outro.map(|s| s.to_string()),
            };
            let porta = match porta_arg {
                None => PORTA_PADRAO,
                Some(p) => match p.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("porta inválida: {} (padrão {})", p, PORTA_PADRAO);
                        return ExitCode::from(2);
                    }
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui abrir o projetor em 127.0.0.1:{}: {}", porta, e);
                    ExitCode::from(2)
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara815 {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "help" | "--help" | "-h" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA);
            ExitCode::from(2)
        }
    }
}

fn ler_roteiro(caminho: &str) -> Result<String, ExitCode> {
    std::fs::read_to_string(caminho).map_err(|e| {
        eprintln!("não consegui ler {}: {}", caminho, e);
        ExitCode::from(2)
    })
}

fn gerar_cli(args: &[String]) -> ExitCode {
    let mut posicionais: Vec<&String> = Vec::new();
    let mut tema_nome = "cinema".to_string();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--tema" {
            match args.get(i + 1) {
                Some(v) => tema_nome = v.clone(),
                None => {
                    eprintln!("--tema pede um nome (veja: ara815 temas)");
                    return ExitCode::from(2);
                }
            }
            i += 2;
        } else {
            posicionais.push(&args[i]);
            i += 1;
        }
    }
    let (Some(roteiro), Some(saida)) = (posicionais.first(), posicionais.get(1)) else {
        eprintln!("uso: ara815 gerar roteiro.md saida.html [--tema NOME]");
        return ExitCode::from(2);
    };
    let texto = match ler_roteiro(roteiro) { Ok(t) => t, Err(c) => return c };
    let apres = match parse_roteiro(&texto) {
        Ok(a) => a,
        Err(e) => { eprintln!("roteiro recusado: {}", e); return ExitCode::from(2); }
    };
    let tema = match tema_por_nome(&tema_nome) {
        Ok(t) => t,
        Err(e) => { eprintln!("{}", e); return ExitCode::from(2); }
    };
    let html = gerar_html(&apres, tema);
    match std::fs::write(saida, &html) {
        Ok(()) => {
            let a = analisar(&apres);
            println!("apresentação gravada em {} ({} slides + capa, {} bytes, tema {})",
                     saida, apres.slides.len(), html.len(), tema.nome);
            print!("{}", relatorio_texto(&a));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("não consegui gravar {}: {}", saida, e);
            ExitCode::from(2)
        }
    }
}

fn analisar_cli(args: &[String]) -> ExitCode {
    let apres = match args.first() {
        None => apresentacao_demo(),
        Some(caminho) => {
            let texto = match ler_roteiro(caminho) { Ok(t) => t, Err(c) => return c };
            match parse_roteiro(&texto) {
                Ok(a) => a,
                Err(e) => { eprintln!("roteiro recusado: {}", e); return ExitCode::from(2); }
            }
        }
    };
    print!("{}", relatorio_texto(&analisar(&apres)));
    ExitCode::SUCCESS
}

fn notas_cli(args: &[String]) -> ExitCode {
    let Some(roteiro) = args.first() else {
        eprintln!("uso: ara815 notas roteiro.md [saida.md]");
        return ExitCode::from(2);
    };
    let texto = match ler_roteiro(roteiro) { Ok(t) => t, Err(c) => return c };
    let apres = match parse_roteiro(&texto) {
        Ok(a) => a,
        Err(e) => { eprintln!("roteiro recusado: {}", e); return ExitCode::from(2); }
    };
    let notas = exportar_notas(&apres);
    match args.get(1) {
        None => {
            print!("{}", notas);
            ExitCode::SUCCESS
        }
        Some(saida) => match std::fs::write(saida, &notas) {
            Ok(()) => {
                println!("notas gravadas em {} ({} bytes)", saida, notas.len());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("não consegui gravar {}: {}", saida, e);
                ExitCode::from(2)
            }
        },
    }
}

// Referência para deixar claro no binário de onde vêm os valores da demo.
#[allow(dead_code)]
fn _demo_constante() -> &'static str {
    ROTEIRO_DEMO
}
