# ARA 907 — Visão Computacional

![Demonstração do Visão Computacional](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 907">

**Máquinas que enxergam e entendem cenas — pela câmera de fole.**

O ARA 907 é um agente local e privado de **processamento clássico de
imagens**: lê PGM/PPM, calcula histograma e estatísticas, detecta bordas
com o operador de **Sobel**, limiariza e encontra **componentes conexos**
com área, caixa envolvente e centroide. Só a biblioteca padrão do Rust,
nenhuma crate externa.

> 📷 **Sem ML, sem fingimento.** Não há rede neural, reconhecimento de
> objetos nem “entendimento de cena” aqui — é a visão computacional
> clássica dos anos 1970–90, matemática de pixels honesta e verificável.

![Câmera de fole do ARA 907](assets/print.png)

## O que ele faz

- **Formatos**: PGM (P2/P5) e PPM (P3/P6), `maxval` até 255, comentários
  `#` no cabeçalho; cor vira luminância BT.601 `(299R+587G+114B)/1000`.
- **Histograma** em 16 faixas + mínimo, mediana, média e máximo.
- **Bordas de Sobel**: magnitude do gradiente (núcleos 3×3, ganho ÷4),
  contagem de bordas fortes (≥80) e exportação do mapa como PGM.
- **Limiarização + componentes conexos** (4-vizinhos): cada mancha clara
  vira área, caixa `(x,y)–(x,y)` e centroide.

## Exemplos reais (demo offline, valores conferidos)

A demo usa uma cena sintética determinística de 24×18 (fundo 30, retângulo
210, disco 160, quadrado 240) — a mesma de `exemplo/cena.pgm`:

| Medida | Valor |
|---|---|
| Mínimo / mediana / média / máximo | 30 / 30 / **63,1** / 240 |
| Histograma (16 faixas) | `0 346 0 0 0 0 0 0 0 0 29 0 0 48 0 9` |
| Limiar 100 | **86 px acesos**, **3 componentes** |
| Componentes | áreas **48** (retângulo), **29** (disco) e **9** (quadrado) |
| Sobel | máximo **222**, **104 px** de bordas fortes (≥80) |
| Limiar 200 | 57 px acesos, 2 componentes (o disco some) |

![Cena e histograma da demo](assets/grafico.svg)

## Como rodar

Só Rust (cargo) da biblioteca padrão — nenhuma dependência.

```bash
./bin/ara907 demo                              # demonstração offline
./bin/ara907 analisar exemplo/cena.pgm         # histograma, limiar, componentes
./bin/ara907 analisar foto.ppm --limiar 160    # sua imagem PGM/PPM
./bin/ara907 bordas exemplo/cena.pgm bordas.pgm # mapa de Sobel em PGM
./bin/ara907 cena minha-cena.pgm               # grava a cena da demo
./bin/ara907 grafico                           # regenera assets/grafico.svg
./bin/ara907 serve                             # http://127.0.0.1:9070
```

## Interface web

Em `http://127.0.0.1:9070` (só localhost) fica a **câmera de fole**:
sanfonas dos dois lados, visor com retícula de mira e círculo de foco
sobre a cena, modos de revelação (original / bordas de Sobel / limiar),
controle deslizante de limiar com a contagem de componentes ao vivo e o
histograma da chapa.

## API JSON

| Rota | O que faz |
|---|---|
| `GET /api/health` | saúde do agente |
| `GET /api/demo` | análise completa da cena da demo |
| `GET /api/analise?limiar=160` | mesma cena, outro limiar |

## Testes

```bash
make test    # cargo test: formatos, Sobel, componentes, gráfico, página
make check   # testes + grafico.svg byte a byte
```

## Privacidade

Local e privado: suas imagens nunca saem da máquina, sem nuvem, sem CDN,
sem telemetria. O servidor escuta só em `127.0.0.1:9070`.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
