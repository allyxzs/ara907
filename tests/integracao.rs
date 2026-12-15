use ara907::grafico::grafico_svg;
use ara907::nucleo::{
    analisar, cena_demo, componentes, demo, estatisticas, histograma, ler_pnm, limiarizar,
    luminancia, sobel, Imagem, LIMIAR_DEMO,
};
use ara907::web::pagina;

#[test]
fn pgm_ascii_com_comentario() {
    let img = ler_pnm(b"P2\n# comentario\n3 2\n255\n0 10 20\n30 40 250\n").unwrap();
    assert_eq!((img.largura, img.altura), (3, 2));
    assert_eq!(img.em(2, 1), 250);
}

#[test]
fn pgm_binario_e_escala_maxval() {
    let mut dados = b"P5\n2 1\n100\n".to_vec();
    dados.extend_from_slice(&[0, 100]);
    let img = ler_pnm(&dados).unwrap();
    assert_eq!(img.pixels, vec![0, 255]);
}

#[test]
fn ppm_vira_luminancia() {
    let img = ler_pnm(b"P3\n2 1\n255\n255 0 0  0 0 255\n").unwrap();
    assert_eq!(img.pixels[0], luminancia(255, 0, 0));
    assert_eq!(img.pixels[0], 76);
    assert_eq!(img.pixels[1], 29);
}

#[test]
fn formatos_invalidos() {
    assert!(ler_pnm(b"P9\n1 1\n255\n0\n").is_err());
    assert!(ler_pnm(b"P5\n4 4\n255\n\x01\x02").is_err());
    assert!(ler_pnm(b"").is_err());
}

#[test]
fn histograma_soma_todos_os_pixels() {
    let cena = cena_demo();
    let h = histograma(&cena, 16);
    assert_eq!(h.iter().sum::<usize>(), cena.pixels.len());
    assert_eq!(h[1], 432 - 48 - 29 - 9); // fundo 30 cai na faixa 1
}

#[test]
fn estatisticas_da_cena() {
    let s = estatisticas(&cena_demo());
    assert_eq!(s.minimo, 30);
    assert_eq!(s.maximo, 240);
    assert_eq!(s.mediana, 30);
}

#[test]
fn sobel_imagem_constante_e_zero() {
    let img = Imagem::nova(5, 5, vec![128; 25]).unwrap();
    assert!(sobel(&img).pixels.iter().all(|&p| p == 0));
}

#[test]
fn sobel_acha_a_fronteira() {
    // metade esquerda 0, metade direita 255: borda vertical no meio
    let mut px = vec![0u8; 36];
    for y in 0..6 {
        for x in 3..6 {
            px[y * 6 + x] = 255;
        }
    }
    let bordas = sobel(&Imagem::nova(6, 6, px).unwrap());
    assert!(bordas.em(2, 3) > 200);
    assert!(bordas.em(3, 3) > 200);
    assert_eq!(bordas.em(0, 3), 0);
}

#[test]
fn limiar_e_componentes_da_cena() {
    let cena = cena_demo();
    let binaria = limiarizar(&cena, LIMIAR_DEMO);
    assert_eq!(binaria.pixels.iter().filter(|&&p| p == 255).count(), 86);
    let comps = componentes(&cena, LIMIAR_DEMO);
    assert_eq!(comps.len(), 3);
    assert_eq!(comps[0].area, 48); // retângulo 8x6
    assert_eq!(comps[0].caixa, (2, 3, 9, 8));
    assert_eq!(comps[2].area, 9); // quadrado 3x3
    assert!((comps[2].centroide.0 - 19.0).abs() < 1e-9);
}

#[test]
fn componentes_separados_por_diagonal_nao_juntam() {
    // 4-vizinhos: diagonal não conecta
    let img = Imagem::nova(2, 2, vec![255, 0, 0, 255]).unwrap();
    assert_eq!(componentes(&img, 100).len(), 2);
}

#[test]
fn demo_deterministica() {
    let (a, b) = (demo(), demo());
    assert_eq!(a.acesos, b.acesos);
    assert_eq!(a.componentes.len(), 3);
    assert_eq!(a.acesos, 86);
    assert!(a.bordas_fortes > 0);
    let analise = analisar(&cena_demo(), 250);
    assert_eq!(analise.acesos, 0);
    assert!(analise.componentes.is_empty());
}

#[test]
fn pgm_ida_e_volta() {
    let cena = cena_demo();
    let lida = ler_pnm(cena.para_pgm().as_bytes()).unwrap();
    assert_eq!(lida, cena);
}

#[test]
fn grafico_e_pagina() {
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("ARA 907"));
    assert!(svg.contains("sem ML"));
    let html = pagina();
    assert!(html.contains("fole"));
    assert!(html.contains("sem ML"));
    assert!(html.contains("127.0.0.1:9070"));
}
