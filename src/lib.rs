//! ARA 815 · Apresentações — slides bonitos a partir de um roteiro cru.
//!
//! Parser de roteiro Markdown simples, detecção de slides densos, tempo
//! estimado de fala, HTML standalone navegável por teclado, temas por
//! paleta e notas do apresentador. Só stdlib: nenhuma crate externa,
//! nenhuma rede (o servidor escuta apenas em 127.0.0.1).

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
