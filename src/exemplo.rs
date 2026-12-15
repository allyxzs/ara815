//! Roteiro de demonstração fixo do ARA 815 (offline e determinístico).
//! O slide 3 é denso de propósito, para a análise mostrar o alerta.

use crate::nucleo::{analisar, parse_roteiro, Analise, Apresentacao};

pub const ROTEIRO_DEMO: &str = "\
# Slides que respiram
Um roteiro cru vira apresentação bonita, sem sair da sua máquina.

## O problema
- Roteiro bom, slide lotado
- Texto demais, ideia de menos
> Abrir contando a história do slide com catorze tópicos que ninguém leu: a plateia fotografou a tela, ninguém ouviu a explicação e a ideia principal se perdeu no meio do texto.

## A regra da bandeja
- Uma ideia por slide
- Até **seis tópicos**
- Nota do apresentador guarda o resto
> A bandeja do projetor tem poucos lugares e cada slide precisa merecer o seu. Se um tópico não ajuda a ideia central, ele desce para a nota do apresentador ou sai do roteiro.

## Tudo que já tentamos e não funcionou
- Copiar o documento inteiro para o slide e torcer para a plateia ler mais rápido do que a gente fala
- Diminuir a fonte até caber tudo, mesmo que ninguém da terceira fileira consiga enxergar
- Ler o slide em voz alta palavra por palavra enquanto todo mundo olha para o celular
- Colocar a nota do apresentador na tela e chamar aquilo de transparência radical
- Encher de animações para distrair do fato de que a ideia ainda não estava clara
- Terminar sem dizer o que a plateia deveria fazer depois da apresentação
- Repetir o título do slide como primeiro tópico, só para preencher espaço
> Este slide é o exemplo do que evitar: sete tópicos e palavras demais na tela. A análise marca o slide como denso e aponta exatamente qual limite foi estourado.

## Tempo de fala
- 130 palavras por minuto
- Nota vira relógio do slide
> Mostrar o tempo estimado de cada slide e o total da apresentação. A conta usa cento e trinta palavras por minuto sobre a nota do apresentador, que é o texto realmente falado.

## Fechamento
- Roteiro cru entra, slide bonito sai
- **Perguntas?**
> Fechar agradecendo, recapitulando a regra da bandeja em uma frase e deixando o arquivo HTML standalone com a plateia, que abre em qualquer navegador sem internet.
";

pub fn apresentacao_demo() -> Apresentacao {
    parse_roteiro(ROTEIRO_DEMO).expect("roteiro da demo é válido")
}

pub fn analise_demo() -> Analise {
    analisar(&apresentacao_demo())
}
