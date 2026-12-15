//! CLI e servidor local do ARA 907 — Visão Computacional clássica.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::ExitCode;

use ara907::grafico::grafico_svg;
use ara907::nucleo::{analisar, cena_demo, demo, ler_pnm, sobel, Analise, LIMIAR_DEMO};
use ara907::web::pagina;
use ara907::{PORTA, VERSAO};

fn imprimir_analise(d: &Analise) {
    println!(
        "imagem {}x{} · mín {} · mediana {} · média {:.1} · máx {}",
        d.largura, d.altura, d.stats.minimo, d.stats.mediana, d.stats.media, d.stats.maximo
    );
    println!(
        "histograma(16): {}",
        d.histograma16
            .iter()
            .map(|h| h.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    println!(
        "limiar {}: {} px acesos · {} componentes",
        d.limiar,
        d.acesos,
        d.componentes.len()
    );
    for (i, c) in d.componentes.iter().enumerate() {
        println!(
            "  #{} área {} · caixa ({},{})-({},{}) · centroide ({:.1}, {:.1})",
            i + 1,
            c.area,
            c.caixa.0,
            c.caixa.1,
            c.caixa.2,
            c.caixa.3,
            c.centroide.0,
            c.centroide.1
        );
    }
    println!(
        "Sobel: máximo {} · bordas fortes (>=80): {} px",
        d.sobel_maximo, d.bordas_fortes
    );
}

fn analise_json(d: &Analise) -> String {
    let componentes: Vec<String> = d
        .componentes
        .iter()
        .map(|c| {
            format!(
                "{{\"area\":{},\"caixa\":[{},{},{},{}],\"centroide\":[{:.2},{:.2}]}}",
                c.area, c.caixa.0, c.caixa.1, c.caixa.2, c.caixa.3, c.centroide.0, c.centroide.1
            )
        })
        .collect();
    format!(
        "{{\"largura\":{},\"altura\":{},\"minimo\":{},\"maximo\":{},\"media\":{:.3},\"mediana\":{},\"histograma16\":[{}],\"limiar\":{},\"acesos\":{},\"componentes\":[{}],\"bordas_fortes\":{},\"sobel_maximo\":{}}}",
        d.largura,
        d.altura,
        d.stats.minimo,
        d.stats.maximo,
        d.stats.media,
        d.stats.mediana,
        d.histograma16
            .iter()
            .map(|h| h.to_string())
            .collect::<Vec<_>>()
            .join(","),
        d.limiar,
        d.acesos,
        componentes.join(","),
        d.bordas_fortes,
        d.sobel_maximo
    )
}

fn ajuda() {
    println!(
        "ara907 {VERSAO} — Visão Computacional clássica (PGM/PPM, sem ML, 100% local)\n\n\
         USO:\n  ara907 demo                     demonstração determinística offline\n  \
         ara907 analisar <img.pgm> [--limiar N]\n  \
         ara907 bordas <img.pgm> <saida.pgm>   grava o mapa de bordas de Sobel\n  \
         ara907 cena [arquivo.pgm]       grava a cena sintética da demo\n  \
         ara907 grafico [arquivo]        gera o grafico.svg\n  \
         ara907 serve [--porta N]        câmera de fole em http://127.0.0.1:{PORTA}\n  \
         ara907 --version | --help"
    );
}

fn arg_valor(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 907 — Visão Computacional em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(mut fluxo) = fluxo {
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let n = fluxo.read(&mut buf).unwrap_or(0);
                let pedido = String::from_utf8_lossy(&buf[..n]).into_owned();
                let caminho = pedido
                    .lines()
                    .next()
                    .and_then(|l| l.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_string();
                let (rota, consulta) = match caminho.split_once('?') {
                    Some((r, q)) => (r.to_string(), q.to_string()),
                    None => (caminho.clone(), String::new()),
                };
                let param = |nome: &str| -> Option<String> {
                    consulta.split('&').find_map(|par| {
                        par.split_once('=')
                            .filter(|(k, _)| *k == nome)
                            .map(|(_, v)| v.to_string())
                    })
                };
                let (status, tipo, corpo) = match rota.as_str() {
                    "/" => ("200 OK", "text/html; charset=utf-8", pagina()),
                    "/api/health" => (
                        "200 OK",
                        "application/json; charset=utf-8",
                        format!(
                            "{{\"ok\":true,\"agente\":\"ara907\",\"versao\":\"{VERSAO}\",\"porta\":{porta},\"rotulo\":\"processamento classico, sem ML\"}}"
                        ),
                    ),
                    "/api/demo" => (
                        "200 OK",
                        "application/json; charset=utf-8",
                        analise_json(&demo()),
                    ),
                    "/api/analise" => {
                        let limiar: u8 = param("limiar")
                            .and_then(|v| v.parse().ok())
                            .unwrap_or(LIMIAR_DEMO);
                        (
                            "200 OK",
                            "application/json; charset=utf-8",
                            analise_json(&analisar(&cena_demo(), limiar)),
                        )
                    }
                    _ => (
                        "404 Not Found",
                        "application/json; charset=utf-8",
                        "{\"erro\":\"rota não encontrada\"}".to_string(),
                    ),
                };
                let resposta = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                    corpo.len()
                );
                let _ = fluxo.write_all(resposta.as_bytes());
            });
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    match args.first().map(|s| s.as_str()) {
        None | Some("--help") | Some("-h") | Some("ajuda") => {
            ajuda();
            Ok(())
        }
        Some("--version") | Some("-V") => {
            println!("ara907 {VERSAO}");
            Ok(())
        }
        Some("demo") => {
            println!("ARA 907 — Visão Computacional (máquinas que enxergam e entendem cenas)");
            println!("[processamento clássico de pixels — sem ML, sem reconhecimento]");
            println!("cena sintética determinística (fundo 30, retângulo 210, disco 160, quadrado 240):");
            imprimir_analise(&demo());
            Ok(())
        }
        Some("analisar") => {
            let arquivo = args.get(1).ok_or("uso: ara907 analisar <img.pgm|ppm>")?;
            let dados = std::fs::read(arquivo)
                .map_err(|e| format!("não li {arquivo}: {e}"))?;
            let img = ler_pnm(&dados)?;
            let limiar: u8 = arg_valor(args, "--limiar")
                .map(|v| v.parse().map_err(|_| "limiar deve ser 0..=255".to_string()))
                .transpose()?
                .unwrap_or(LIMIAR_DEMO);
            imprimir_analise(&analisar(&img, limiar));
            Ok(())
        }
        Some("bordas") => {
            let entrada = args.get(1).ok_or("uso: ara907 bordas <img> <saida.pgm>")?;
            let saida = args.get(2).ok_or("uso: ara907 bordas <img> <saida.pgm>")?;
            let dados = std::fs::read(entrada)
                .map_err(|e| format!("não li {entrada}: {e}"))?;
            let img = ler_pnm(&dados)?;
            std::fs::write(saida, sobel(&img).para_pgm())
                .map_err(|e| format!("não escrevi {saida}: {e}"))?;
            println!("mapa de bordas de Sobel gravado em {saida}");
            Ok(())
        }
        Some("cena") => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("cena.pgm");
            std::fs::write(destino, cena_demo().para_pgm())
                .map_err(|e| format!("não escrevi {destino}: {e}"))?;
            println!("cena sintética da demo gravada em {destino}");
            Ok(())
        }
        Some("grafico") => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(destino, grafico_svg())
                .map_err(|e| format!("não escrevi {destino}: {e}"))?;
            println!("gráfico escrito em {destino}");
            Ok(())
        }
        Some("serve") => {
            let porta: u16 = arg_valor(args, "--porta")
                .map(|v| v.parse().map_err(|_| "porta inválida".to_string()))
                .transpose()?
                .unwrap_or(PORTA);
            servir(porta)
        }
        Some(outro) => Err(format!("comando desconhecido: {outro} (tente --help)")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(2)
        }
    }
}
