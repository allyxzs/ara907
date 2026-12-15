//! Câmera de fole do ARA 907 — UI-objeto (HTML/CSS/JS inline, sem CDN).

use crate::nucleo::{cena_demo, demo};

pub fn pagina() -> String {
    let cena = cena_demo();
    let d = demo();
    let pixels: Vec<String> = cena.pixels.iter().map(|p| p.to_string()).collect();
    let hist: Vec<String> = d.histograma16.iter().map(|h| h.to_string()).collect();
    format!(
        r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 907 — Visão Computacional · câmera de fole</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;background:#0f0c09;color:#e8d9b0;
font-family:Georgia,'Times New Roman',serif}}
.camera{{max-width:900px;margin:24px auto;padding:0 14px}}
.corpo{{background:linear-gradient(180deg,#3a2a1a,#241a10);border:3px solid #120d08;
border-radius:14px;padding:22px;box-shadow:0 14px 34px rgba(0,0,0,.7)}}
.placa{{text-align:center;border:2px solid #c9973f;border-radius:8px;padding:10px;
background:#17130f}}
.placa h1{{margin:0;letter-spacing:3px;color:#f0c569;font-size:27px}}
.placa p{{margin:3px 0 0;font-style:italic;color:#c9b078}}
.aviso{{background:#f7e8b0;color:#5a4300;border:2px dashed #b8860b;border-radius:4px;
padding:7px 12px;margin:14px 0;font-family:monospace;font-size:13px;text-align:center}}
.fole{{display:grid;grid-template-columns:52px 1fr 52px;gap:0;align-items:stretch}}
.fole .sanfona{{background:repeating-linear-gradient(90deg,#191310 0 9px,#46351f 9px 13px,#191310 13px 22px);
border-top:3px solid #120d08;border-bottom:3px solid #120d08}}
.visor{{position:relative;background:#000;border:6px solid #120d08;padding:10px}}
canvas{{display:block;margin:0 auto;image-rendering:pixelated;background:#000}}
.reticula{{position:absolute;inset:10px;pointer-events:none}}
.reticula:before,.reticula:after{{content:"";position:absolute;background:rgba(240,197,105,.55)}}
.reticula:before{{left:50%;top:0;width:1px;height:100%}}
.reticula:after{{top:50%;left:0;height:1px;width:100%}}
.circulo{{position:absolute;left:50%;top:50%;width:150px;height:150px;transform:translate(-50%,-50%);
border:1.5px solid rgba(240,197,105,.65);border-radius:50%;pointer-events:none}}
.painel{{display:grid;grid-template-columns:1fr 1fr;gap:16px;margin-top:16px}}
@media(max-width:700px){{.painel{{grid-template-columns:1fr}}}}
.cartao{{background:#fdf6e0;color:#33302a;border-radius:4px;padding:14px 16px;
box-shadow:0 3px 8px rgba(0,0,0,.5)}}
.cartao h2{{margin:0 0 8px;font-size:17px;border-bottom:2px solid #c9973f;padding-bottom:5px}}
label{{font-family:monospace;font-size:13px}}
input[type=range]{{width:100%;accent-color:#b3541e}}
.leitura{{font-family:monospace;font-size:13.5px;background:#efe3c2;border:1px solid #c9b078;
padding:8px 10px;border-radius:3px;white-space:pre-wrap}}
.modos button{{background:#241a10;color:#f0c569;border:2px solid #c9973f;border-radius:16px;
padding:5px 13px;margin:3px 2px;font-family:Georgia,serif;cursor:pointer}}
.modos button.ativo{{background:#c9973f;color:#241a10}}
.rodape{{text-align:center;color:#8a7a55;font-style:italic;margin:16px 0 26px;font-size:14px}}
</style></head><body><div class="camera"><div class="corpo">
<div class="placa"><h1>ARA 907 · VISÃO COMPUTACIONAL</h1>
<p>máquinas que enxergam — pela câmera de fole</p></div>
<div class="aviso">processamento CLÁSSICO de pixels (histograma, Sobel, limiar, componentes) — sem ML, sem reconhecimento, sem rede</div>
<div class="fole"><div class="sanfona"></div>
<div class="visor"><canvas id="tela" width="480" height="360"></canvas>
<div class="reticula"></div><div class="circulo"></div></div>
<div class="sanfona"></div></div>
<div class="painel">
<section class="cartao"><h2>🎞️ Modo de revelação</h2>
<div class="modos">
<button data-modo="original" class="ativo">original</button>
<button data-modo="bordas">bordas (Sobel)</button>
<button data-modo="limiar">limiar</button>
</div>
<label>limiar de brilho: <span id="vlim">100</span></label>
<input type="range" id="limiar" min="0" max="255" value="100">
<p class="leitura" id="leitura"></p></section>
<section class="cartao"><h2>📊 Histograma da cena</h2>
<svg id="hist" width="330" height="150"></svg>
<p class="leitura" id="ficha"></p></section>
</div></div>
<p class="rodape">ARA 907 · local e privado · 127.0.0.1:9070 · a chapa nunca sai do estúdio</p></div>
<script>
const L={largura},A={altura},PX=[{pixels}],HIST=[{hist}];
const $=id=>document.getElementById(id);
let modo='original';
function sobel(){{
  const px=(x,y)=>PX[Math.min(A-1,Math.max(0,y))*L+Math.min(L-1,Math.max(0,x))];
  const out=new Array(L*A);
  for(let y=0;y<A;y++)for(let x=0;x<L;x++){{
    const gx=-px(x-1,y-1)-2*px(x-1,y)-px(x-1,y+1)+px(x+1,y-1)+2*px(x+1,y)+px(x+1,y+1);
    const gy=-px(x-1,y-1)-2*px(x,y-1)-px(x+1,y-1)+px(x-1,y+1)+2*px(x,y+1)+px(x+1,y+1);
    out[y*L+x]=Math.min(255,Math.sqrt(gx*gx+gy*gy)/4);
  }}
  return out;
}}
const BORDAS=sobel();
function desenha(){{
  const lim=+$('limiar').value; $('vlim').textContent=lim;
  const ctx=$('tela').getContext('2d'), cel=20;
  for(let y=0;y<A;y++)for(let x=0;x<L;x++){{
    let v=PX[y*L+x];
    if(modo==='bordas')v=BORDAS[y*L+x];
    if(modo==='limiar')v=v>=lim?255:0;
    ctx.fillStyle=`rgb(${{v}},${{v}},${{v}})`;
    ctx.fillRect(x*cel,y*cel,cel,cel);
  }}
  fetch('/api/analise?limiar='+lim).then(r=>r.json()).then(d=>{{
    $('leitura').textContent=
     `limiar ${{d.limiar}}: ${{d.acesos}} px acesos\\n`+
     `componentes: ${{d.componentes.length}} (áreas ${{d.componentes.map(c=>c.area).join(', ')}})\\n`+
     `bordas fortes (Sobel>=80): ${{d.bordas_fortes}}`;
  }});
}}
document.querySelectorAll('.modos button').forEach(b=>b.onclick=()=>{{
  document.querySelectorAll('.modos button').forEach(x=>x.classList.remove('ativo'));
  b.classList.add('ativo'); modo=b.dataset.modo; desenha();
}});
$('limiar').oninput=()=>{{if(modo!=='limiar'){{modo='limiar';
  document.querySelectorAll('.modos button').forEach(x=>x.classList.toggle('ativo',x.dataset.modo==='limiar'));}}
  desenha();}};
(function hist(){{
  const max=Math.max(...HIST),W=330,H=150,bw=W/16;let s='';
  HIST.forEach((h,i)=>{{const bh=h/max*(H-18);
    s+=`<rect x="${{i*bw+1}}" y="${{H-bh}}" width="${{bw-2}}" height="${{bh}}" fill="${{i*16>=100?'#d9a441':'#6b5a3e'}}"/>`;}});
  $('hist').innerHTML=s;
}})();
fetch('/api/demo').then(r=>r.json()).then(d=>{{
  $('ficha').textContent=
   `cena sintética ${{d.largura}}x${{d.altura}} · média ${{d.media.toFixed(1)}}\\n`+
   `mín ${{d.minimo}} · mediana ${{d.mediana}} · máx ${{d.maximo}}\\n`+
   `Sobel máximo ${{d.sobel_maximo}}`;
}});
desenha();
</script></body></html>"#,
        largura = cena.largura,
        altura = cena.altura,
        pixels = pixels.join(","),
        hist = hist.join(",")
    )
}
