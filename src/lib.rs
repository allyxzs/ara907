//! ARA 907 — Visão Computacional (processamento clássico, sem ML).
//!
//! Imagens PGM/PPM, histograma, bordas de Sobel, limiarização e
//! componentes conexos. Tudo local, só com a biblioteca padrão do Rust.
//! Honestidade: é processamento clássico de pixels — nada de rede neural,
//! reconhecimento de objetos ou "entendimento de cena".

pub mod grafico;
pub mod nucleo;
pub mod web;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 9070;
