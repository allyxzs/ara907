//! Núcleo de visão clássica: PGM/PPM, histograma, Sobel, limiar, componentes.

#[derive(Clone, Debug, PartialEq)]
pub struct Imagem {
    pub largura: usize,
    pub altura: usize,
    /// Pixels em tons de cinza, 0..=255, linha a linha.
    pub pixels: Vec<u8>,
}

impl Imagem {
    pub fn nova(largura: usize, altura: usize, pixels: Vec<u8>) -> Result<Self, String> {
        if largura == 0 || altura == 0 {
            return Err("imagem com dimensão zero".into());
        }
        if pixels.len() != largura * altura {
            return Err(format!(
                "esperados {} pixels, recebidos {}",
                largura * altura,
                pixels.len()
            ));
        }
        Ok(Self { largura, altura, pixels })
    }

    pub fn em(&self, x: usize, y: usize) -> u8 {
        self.pixels[y * self.largura + x]
    }

    /// Serializa como PGM ASCII (P2), legível e determinístico.
    pub fn para_pgm(&self) -> String {
        let mut s = format!("P2\n{} {}\n255\n", self.largura, self.altura);
        for y in 0..self.altura {
            let linha: Vec<String> = (0..self.largura)
                .map(|x| self.em(x, y).to_string())
                .collect();
            s.push_str(&linha.join(" "));
            s.push('\n');
        }
        s
    }
}

/// Luminância inteira (BT.601): Y = (299R + 587G + 114B) / 1000.
pub fn luminancia(r: u8, g: u8, b: u8) -> u8 {
    ((299 * r as u32 + 587 * g as u32 + 114 * b as u32) / 1000) as u8
}

struct Leitor<'a> {
    dados: &'a [u8],
    pos: usize,
}

impl<'a> Leitor<'a> {
    fn token(&mut self) -> Option<String> {
        // pula espaços e comentários '#'
        loop {
            while self.pos < self.dados.len() && self.dados[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
            if self.pos < self.dados.len() && self.dados[self.pos] == b'#' {
                while self.pos < self.dados.len() && self.dados[self.pos] != b'\n' {
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
        let inicio = self.pos;
        while self.pos < self.dados.len() && !self.dados[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if inicio == self.pos {
            None
        } else {
            Some(String::from_utf8_lossy(&self.dados[inicio..self.pos]).into_owned())
        }
    }

    fn numero(&mut self) -> Result<usize, String> {
        self.token()
            .ok_or_else(|| "arquivo truncado".to_string())?
            .parse::<usize>()
            .map_err(|_| "número inválido no cabeçalho".to_string())
    }
}

/// Lê PGM (P2/P5) ou PPM (P3/P6), maxval até 255, e devolve tons de cinza.
pub fn ler_pnm(dados: &[u8]) -> Result<Imagem, String> {
    let mut leitor = Leitor { dados, pos: 0 };
    let magia = leitor.token().ok_or("arquivo vazio")?;
    let (colorido, binario) = match magia.as_str() {
        "P2" => (false, false),
        "P3" => (true, false),
        "P5" => (false, true),
        "P6" => (true, true),
        outro => return Err(format!("formato não suportado: {outro} (use PGM/PPM)")),
    };
    let largura = leitor.numero()?;
    let altura = leitor.numero()?;
    let maxval = leitor.numero()?;
    if maxval == 0 || maxval > 255 {
        return Err("maxval fora de 1..=255 não suportado".into());
    }
    let canais = if colorido { 3 } else { 1 };
    let total = largura * altura * canais;
    let mut brutos: Vec<u8> = Vec::with_capacity(total);
    if binario {
        // um único byte de espaço separa o cabeçalho dos dados binários
        if leitor.pos < dados.len() && dados[leitor.pos].is_ascii_whitespace() {
            leitor.pos += 1;
        }
        let resto = &dados[leitor.pos..];
        if resto.len() < total {
            return Err(format!(
                "dados binários truncados: {} de {} bytes",
                resto.len(),
                total
            ));
        }
        brutos.extend_from_slice(&resto[..total]);
    } else {
        for _ in 0..total {
            brutos.push(leitor.numero()?.min(255) as u8);
        }
    }
    let escala = |v: u8| -> u8 {
        if maxval == 255 {
            v
        } else {
            (v as usize * 255 / maxval) as u8
        }
    };
    let pixels: Vec<u8> = if colorido {
        brutos
            .chunks_exact(3)
            .map(|c| luminancia(escala(c[0]), escala(c[1]), escala(c[2])))
            .collect()
    } else {
        brutos.iter().map(|&v| escala(v)).collect()
    };
    Imagem::nova(largura, altura, pixels)
}

/// Histograma com `faixas` compartimentos iguais sobre 0..=255.
pub fn histograma(img: &Imagem, faixas: usize) -> Vec<usize> {
    let mut h = vec![0usize; faixas.max(1)];
    for &p in &img.pixels {
        let i = (p as usize * h.len() / 256).min(h.len() - 1);
        h[i] += 1;
    }
    h
}

#[derive(Clone, Debug)]
pub struct Estatisticas {
    pub minimo: u8,
    pub maximo: u8,
    pub media: f64,
    pub mediana: u8,
}

pub fn estatisticas(img: &Imagem) -> Estatisticas {
    let mut ordenados = img.pixels.clone();
    ordenados.sort_unstable();
    let soma: u64 = img.pixels.iter().map(|&p| p as u64).sum();
    Estatisticas {
        minimo: ordenados[0],
        maximo: ordenados[ordenados.len() - 1],
        media: soma as f64 / img.pixels.len() as f64,
        mediana: ordenados[ordenados.len() / 2],
    }
}

/// Magnitude do gradiente de Sobel (bordas replicadas). Saída 0..=255
/// (magnitude dividida por 4, o ganho máximo do núcleo de Sobel).
pub fn sobel(img: &Imagem) -> Imagem {
    let (l, a) = (img.largura, img.altura);
    let px = |x: isize, y: isize| -> i32 {
        let x = x.clamp(0, l as isize - 1) as usize;
        let y = y.clamp(0, a as isize - 1) as usize;
        img.em(x, y) as i32
    };
    let mut saida = vec![0u8; l * a];
    for y in 0..a as isize {
        for x in 0..l as isize {
            let gx = -px(x - 1, y - 1) - 2 * px(x - 1, y) - px(x - 1, y + 1)
                + px(x + 1, y - 1)
                + 2 * px(x + 1, y)
                + px(x + 1, y + 1);
            let gy = -px(x - 1, y - 1) - 2 * px(x, y - 1) - px(x + 1, y - 1)
                + px(x - 1, y + 1)
                + 2 * px(x, y + 1)
                + px(x + 1, y + 1);
            let mag = ((gx * gx + gy * gy) as f64).sqrt() / 4.0;
            saida[y as usize * l + x as usize] = mag.min(255.0) as u8;
        }
    }
    Imagem { largura: l, altura: a, pixels: saida }
}

/// Limiarização: 255 onde pixel >= limiar, senão 0.
pub fn limiarizar(img: &Imagem, limiar: u8) -> Imagem {
    Imagem {
        largura: img.largura,
        altura: img.altura,
        pixels: img
            .pixels
            .iter()
            .map(|&p| if p >= limiar { 255 } else { 0 })
            .collect(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Componente {
    pub area: usize,
    pub caixa: (usize, usize, usize, usize), // x_min, y_min, x_max, y_max
    pub centroide: (f64, f64),
}

/// Componentes conexos (4-vizinhos) dos pixels "acesos" (>= limiar),
/// ordenados por área decrescente.
pub fn componentes(img: &Imagem, limiar: u8) -> Vec<Componente> {
    let (l, a) = (img.largura, img.altura);
    let mut visto = vec![false; l * a];
    let mut resultado = Vec::new();
    for inicio in 0..l * a {
        if visto[inicio] || img.pixels[inicio] < limiar {
            continue;
        }
        let mut pilha = vec![inicio];
        visto[inicio] = true;
        let (mut area, mut sx, mut sy) = (0usize, 0usize, 0usize);
        let (mut xmin, mut ymin, mut xmax, mut ymax) = (l, a, 0usize, 0usize);
        while let Some(i) = pilha.pop() {
            let (x, y) = (i % l, i / l);
            area += 1;
            sx += x;
            sy += y;
            xmin = xmin.min(x);
            ymin = ymin.min(y);
            xmax = xmax.max(x);
            ymax = ymax.max(y);
            for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                let (nx, ny) = (x as isize + dx, y as isize + dy);
                if nx < 0 || ny < 0 || nx >= l as isize || ny >= a as isize {
                    continue;
                }
                let j = ny as usize * l + nx as usize;
                if !visto[j] && img.pixels[j] >= limiar {
                    visto[j] = true;
                    pilha.push(j);
                }
            }
        }
        resultado.push(Componente {
            area,
            caixa: (xmin, ymin, xmax, ymax),
            centroide: (sx as f64 / area as f64, sy as f64 / area as f64),
        });
    }
    resultado.sort_by(|a, b| b.area.cmp(&a.area));
    resultado
}

/// Cena sintética determinística da demo: fundo escuro, retângulo claro,
/// disco médio e quadradinho — formas conhecidas para conferir as contas.
pub fn cena_demo() -> Imagem {
    let (l, a) = (24usize, 18usize);
    let mut pixels = vec![30u8; l * a];
    for y in 0..a {
        for x in 0..l {
            let mut v = 30u8;
            if (2..=9).contains(&x) && (3..=8).contains(&y) {
                v = 210; // retângulo 8x6 = 48 px
            }
            let (dx, dy) = (x as i32 - 17, y as i32 - 6);
            if dx * dx + dy * dy <= 9 {
                v = 160; // disco r=3
            }
            if (18..=20).contains(&x) && (13..=15).contains(&y) {
                v = 240; // quadrado 3x3 = 9 px
            }
            pixels[y * l + x] = v;
        }
    }
    Imagem { largura: l, altura: a, pixels }
}

pub const LIMIAR_DEMO: u8 = 100;

#[derive(Clone, Debug)]
pub struct Analise {
    pub largura: usize,
    pub altura: usize,
    pub stats: Estatisticas,
    pub histograma16: Vec<usize>,
    pub limiar: u8,
    pub acesos: usize,
    pub componentes: Vec<Componente>,
    pub bordas_fortes: usize,
    pub sobel_maximo: u8,
}

pub fn analisar(img: &Imagem, limiar: u8) -> Analise {
    let bordas = sobel(img);
    Analise {
        largura: img.largura,
        altura: img.altura,
        stats: estatisticas(img),
        histograma16: histograma(img, 16),
        limiar,
        acesos: img.pixels.iter().filter(|&&p| p >= limiar).count(),
        componentes: componentes(img, limiar),
        bordas_fortes: bordas.pixels.iter().filter(|&&p| p >= 80).count(),
        sobel_maximo: *bordas.pixels.iter().max().unwrap_or(&0),
    }
}

pub fn demo() -> Analise {
    analisar(&cena_demo(), LIMIAR_DEMO)
}
