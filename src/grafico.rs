//! grafico.svg do ARA 907, gerado pelo próprio código (determinístico).

use crate::nucleo::{cena_demo, demo};

pub fn grafico_svg() -> String {
    let d = demo();
    let cena = cena_demo();
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#17130f\"/>\n");
    s.push_str("<text x=\"40\" y=\"42\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#e8d9b0\">ARA 907 · Visão Computacional clássica</text>\n");
    // cena da demo como mosaico de pixels
    let (cel, gx, gy) = (15usize, 40usize, 70usize);
    s.push_str(&format!(
        "<text x=\"{gx}\" y=\"62\" font-family=\"monospace\" font-size=\"13\" fill=\"#c9b078\">cena sintética {}x{} (limiar {})</text>\n",
        cena.largura, cena.altura, d.limiar
    ));
    for y in 0..cena.altura {
        for x in 0..cena.largura {
            let v = cena.em(x, y);
            s.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"rgb({v},{v},{v})\"/>\n",
                gx + x * cel,
                gy + y * cel,
                cel - 1,
                cel - 1
            ));
        }
    }
    // histograma de 16 faixas
    let (hx, hy, hw, hh) = (470usize, 70usize, 320usize, 270usize);
    let maximo = *d.histograma16.iter().max().unwrap_or(&1) as f64;
    s.push_str(&format!(
        "<text x=\"{hx}\" y=\"62\" font-family=\"monospace\" font-size=\"13\" fill=\"#c9b078\">histograma (16 faixas)</text>\n"
    ));
    for (i, &contagem) in d.histograma16.iter().enumerate() {
        let bw = hw / 16;
        let bh = (contagem as f64 / maximo * hh as f64) as usize;
        let cor = if i * 16 >= d.limiar as usize { "#d9a441" } else { "#6b5a3e" };
        s.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{bh}\" fill=\"{cor}\"/>\n",
            hx + i * bw,
            hy + hh - bh,
            bw - 2
        ));
    }
    s.push_str(&format!(
        "<text x=\"40\" y=\"392\" font-family=\"monospace\" font-size=\"14\" fill=\"#e8d9b0\">média {:.1} · mediana {} · acesos {} · componentes {} · bordas fortes {}</text>\n",
        d.stats.media, d.stats.mediana, d.acesos, d.componentes.len(), d.bordas_fortes
    ));
    s.push_str("<text x=\"40\" y=\"438\" font-family=\"monospace\" font-size=\"12\" fill=\"#8a7a55\">processamento clássico de pixels, sem ML · gerado por ./bin/ara907 grafico</text>\n");
    s.push_str("</svg>\n");
    s
}
