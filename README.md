# ARA 815 · Apresentações

![Demonstração do ARA 815](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 815 — bandeja circular do projetor">

**Slides bonitos a partir de um roteiro cru — sem sair da sua máquina.**

O ARA 815 é um agente local e privado da família ARA (8xx Criação & Mídia).
Você escreve o roteiro em Markdown simples e ele devolve uma apresentação
HTML standalone (um arquivo só, navegável por teclado), aponta os slides
densos demais, estima o tempo de fala de cada slide e exporta as notas do
apresentador. Só stdlib do Rust, sem crates: sem rede, sem CDN, sem nuvem.

![Projetor carrossel do ARA 815](assets/print.png)

## O formato do roteiro

```markdown
# Slides que respiram
Um roteiro cru vira apresentação bonita, sem sair da sua máquina.

## O problema
- Roteiro bom, slide lotado
- Texto demais, ideia de menos
> Abrir contando a história do slide com catorze tópicos que ninguém leu.
```

- `#` título da apresentação; a linha solta seguinte vira o subtítulo.
- `##` abre um slide; `-` ou `*` são tópicos (aceitam **negrito**,
  *itálico* e `código`); `>` é a nota do apresentador; `---` separa slides.

## O que ele faz

- **HTML standalone**: capa + slides num arquivo único, sem CDN nem fonte
  externa. Navegação por ←/→/espaço, clique, Home/End; tecla **N** mostra as
  notas, **F** tela cheia; contador, barra de progresso e CSS de impressão
  (todos os slides). 4 temas por paleta: cinema, papel, oceano e floresta.
- **Detecção de slide denso**: alerta quando um slide passa de **6 tópicos**
  ou **60 palavras na tela** (e marca “atenção” acima de 5 tópicos ou
  40 palavras), além de avisar slide sem nota do apresentador.
- **Tempo estimado de fala**: 130 palavras por minuto sobre a nota do
  apresentador (sem nota, estima pela leitura dos tópicos), por slide e total.
- **Notas do apresentador** exportadas em Markdown, com o tempo de cada slide.

## Demo (valores conferidos)

`./bin/ara815 demo` analisa o roteiro embutido **“Slides que respiram”**
(o mesmo de [`exemplo/roteiro.md`](exemplo/roteiro.md); o slide 3 é denso
de propósito, para mostrar o alerta):

| Medida | Valor |
|---|---|
| Slides | 5 (+ capa no HTML) |
| Tópicos | 16 |
| Palavras na tela | 157 |
| Palavras de fala (notas) | 151 |
| Tempo estimado total | **1:10** a 130 ppm |
| Slides densos | 1 — o slide 3, com 7 tópicos e 109 palavras |
| HTML gerado (tema cinema) | 5.346 bytes |

Tempos por slide: 0:14 · 0:15 · 0:13 (denso) · 0:15 · 0:12.

![Tempo de fala por slide, gerado pelo próprio código](assets/grafico.svg)

## Como rodar

Requer Rust (cargo) — nenhuma crate externa é baixada.

```sh
./bin/ara815 demo
./bin/ara815 gerar exemplo/roteiro.md apresentacao.html --tema cinema
./bin/ara815 analisar exemplo/roteiro.md
./bin/ara815 notas exemplo/roteiro.md notas.md
./bin/ara815 temas
./bin/ara815 grafico            # regenera assets/grafico.svg
./bin/ara815 serve              # projetor carrossel em http://127.0.0.1:8150
```

Ou pelos atalhos do `Makefile`: `make test`, `make demo`, `make gerar`,
`make analisar`, `make grafico`, `make serve`, `make assets`, `make check`.

## Interface web — o projetor carrossel

`./bin/ara815 serve` abre em **127.0.0.1:8150** (só localhost) um projetor de
slides carrossel: a bandeja circular gira a cada slide, o feixe de luz projeta
na tela ao lado, as molduras da bandeja são clicáveis (a do slide denso vem
marcada) e as setas do teclado avançam. Cole seu roteiro cru, carregue na
bandeja, veja a ficha de densidade/tempo e baixe o HTML standalone no tema
escolhido. HTML/CSS/JS inline, sem CDN.

## API JSON (local)

| Rota | O que devolve |
|---|---|
| `GET /` | o projetor carrossel (HTML) |
| `GET /api/health` | `{"ok":true,"agente":"ARA 815 Apresentações"}` |
| `GET /api/demo` | análise completa da demonstração |
| `POST /api/analisar` | `{roteiro}` → slides, densidade, tempos e alertas |
| `POST /api/gerar` | `{roteiro, tema}` → `{html, bytes}` do standalone |

## Testes

```sh
cargo test
```

13 testes de integração cobrindo as âncoras da demo, o parser (e suas
recusas), densidade, tempo de fala, HTML standalone (navegação, escape,
tamanho exato), notas, gráfico determinístico, rotas da API e a página
offline do projetor.

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em 127.0.0.1, nenhum roteiro é
enviado para fora e não há dependências externas — apenas a stdlib do Rust.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
