# Notas tecnicas

## GPUI (conferido em 2026-11-16)

- Crate `gpui` 0.2.2 em crates.io, publicada em 2025-10-22; e a ultima publicada. O `crates/gpui/Cargo.toml`
  do repositorio zed-industries/zed (branch main) ainda diz 0.2.2 (codigo mais novo nao publicado). Zed v1.28.1
  saiu em 2026-11-11. Usamos a 0.2.2 de crates.io, fixada (`=0.2.2`) e com `Cargo.lock`.
- Windows: renderizacao DirectX 11 + DirectWrite. No build release o `build.rs` do gpui compila os shaders HLSL
  com `fxc.exe` do Windows SDK (variavel `GPUI_FXC_PATH`, ou PATH, ou o caminho padrao do SDK 10.0.26100.0) e
  embute um manifest com `rc.exe`. Precisa de MSVC (Visual Studio com C++) e Windows SDK.
- Build de referencia: Windows 11 Pro 10.0.26300, rustc 1.99.1, Visual Studio 18 (MSVC 14.5x), fxc.exe do
  SDK 10.0.28000.0. Primeiro build release: cerca de 7 minutos.
- GPUI 0.2.2 nao tem campo de texto pronto nem barra de menu nativa no Windows (`set_menus` so guarda os menus).
  O campo (`src/input.rs`) vem do exemplo `examples/input.rs` do gpui; o menu e desenhado pelo app.
- GPUI nao expoe arvore de UI Automation para o conteudo da janela; as capturas usam PrintWindow da propria janela
  (flag PW_RENDERFULLCONTENT) e os argumentos `--tab N` e `--about`.

## Calculadora (regra do SCADA NMR5)

Fonte: planilha "Escala de conversao entre a UTR e o SCADA - Alexandre.xls" (Plan1) e o banco (RANGER_SOANLG).

    eng = BIAS + (SCALE - BIAS) * INT16 / 32767
    4-20 mA: BIAS = (5*min - max)/4, SCALE = max
    0-20 mA: BIAS = min, SCALE = max
    Bipolar (sempre 0-20, -20..+20 mA): BIAS = valor em 0 mA (centro), SCALE = max, min = valor em -20 mA
    mA = (eng - min) / (max - min) * (20 - lim_inf) + lim_inf     lim_inf = 4, 0 ou -20 (bipolar)
    INT16: positivo INT(mA/20*32767); bipolar negativo ROUNDDOWN(mA/20*32768); unipolar negativo usa 32767

As formulas acima sao as mesmas nas 5 versoes, termo a termo (desde a 2.0.1 a referencia e o analog.py do Python). A
fracao vem primeiro porque x * 20 / x nem sempre da 20 e o INT16 saia 1 a menos; uma contagem a menos de 1e-8 de um
inteiro e esse inteiro, e a sobra de uma soma que devia dar 0 vira 0. Desde a 0.4.0 o SCALE e o maximo (Range sup)
direto, como no Java; ate a 0.3.0 era recomposto como BIAS + inclinacao e perdia precisao em faixas extremas (teste
`extreme_range_scale_is_range_sup_exactly`). Escolher Bipolar seleciona 0-20 mA; escolher 4-20 mA com Bipolar volta
para Unipolar. Campos com 10 algarismos, sem expoente (o app guarda o numero exato do que escreveu); valores aceitos
de -1000000000 a 1000000000. HEX16 em minusculas.

Caminhos inversos so onde a resposta e unica e exata:
- BIAS + SCALE -> minimo/maximo, sempre com o transdutor e a faixa escolhidos (4-20: min = (4*BIAS + SCALE)/5,
  max = SCALE; 0-20: min = BIAS, max = SCALE; Bipolar: min = 2*BIAS - SCALE, max = SCALE).
- INT16/HEX16 -> eng (via mA; no unipolar e exatamente a formula do SCADA). eng -> INT16 trunca, entao a volta
  pode diferir em 1 contagem.
- PNTNO -> BITBYT: pseudo ponto 7000-8192 da BITBYT 0; PNTNO impar em 0-4095 e a metade vazia de cada
  grupo de 16 dos blocos de 2 bits dao erro; nada e inventado.

## Conversor BITBYT/PNTNO (SOSTAT, desde a 0.3.0)

Regra da Secao 21 do SDRM (IEC-870-5 nao balanceado), igual nas 5 versoes (canonica: Web 0.4.0, textos de
TEXTOS_sostat.md e da rodada 3). x = BITBYT (endereco IEC), n = PNTNO (ponto NM); ate a 0.2.0 a tela os chamava de "PTNO" e
"BitByte". No codigo (2.0.0): pntno_from_bitbyte e bitbyte_from_pntno, com os blocos em ONE_BIT_BLOCKS e
TWO_BIT_BLOCKS (os mesmos nomes do Python).

    1 bit:  10000-11023 -> (x - 10000) * 2          15000-16023 -> (x - 15000) * 2 + 2048
    2 bits: d = x - inicio -> int(d / 8) * 16 + d mod 8 + base
            20000-20255 base 4096, 25000-25255 base 4608, 33000-33255 base 5120, 36000-36255 base 5632
    volta:  0-4095 impar -> erro; blocos de 2 bits: d = n - base, d mod 16 > 7 -> erro,
            senao inicio + int(d / 16) * 8 + d mod 16; 6144-6999 erro; 7000-8192 -> 0; > 8192 erro

Ate a 0.2.0 os blocos de 2 bits estavam incompletos (so 25000-25063, 36000-36063 e 36088-36095). Testes em
`src/bitbyte.rs`: todos os vetores da auditoria (ida e volta), e ida e volta dos 3072 enderecos.

Vetores conferidos nos testes (`cargo test --release`):
- 4-20 mA 0..80: BIAS -20, SCALE 80; eng 0/20/40/60/80 -> 4/8/12/16/20 mA -> 6553/13106/19660/26213/32767.
- Banco do SCADA: 4-20 0..100 -> -25/100; 4-20 -10..10 -> -15/10; 0-20 -36..36 -> -36/36.
- Inverso: BIAS -25, SCALE 100, 4-20 -> 0..100.
- Bipolar -80..80: -80/-40/0/40/80 -> -20/-10/0/10/20 mA -> -32768/-16384/0/16383/32767 (0x8000..0x7fff),
  BIAS 0, SCALE 80; INT16 de -20 a 20 mA (passo 0,1) igual a formula da planilha; -32768 e 0x8000 -> -20 mA, -80.
- Inverso Bipolar: BIAS 0, SCALE 100 -> -100..100; ida e volta BIAS/SCALE nos 6 casos da versao Web.
- Unipolar 0-20 0..100: -10 mA -> -16383, fora de escala.
- INT16 0..32767 -> eng igual ao SCADA (4-20 e 0-20); eng -> INT16 -> eng ate 1 contagem abaixo (4001 valores).
- Formulario: os casos da versao Web e 5000 edicoes aleatorias (campo digitado nunca reescrito, nada apagado).

Capturas do exe release (build 12) em `docs/capturas/`: calculadora 4-20 mA 0..100 (BIAS -25, SCALE 100),
grafico da escala, Sobre e canais/protocolos.

## Linux (conferido em 2026-11-17, Debian 13 no WSL)

- GPUI no Linux: X11 (xcb, xkbcommon) ou Wayland, renderizacao Vulkan (blade). O binario so liga libxcb,
  libxkbcommon e libxkbcommon-x11; o Vulkan (libvulkan1 + driver) e carregado ao abrir a janela.
- `Cargo.lock` fixa libc 0.2.189 e mio 1.2.4: a libc 0.2.190+ nao tem mais `ENOATTR` no Linux e o xattr 0.2.3
  (gpui -> gpui_http_client -> zed-async-tar) deixa de compilar. O Windows nao e afetado.
- A janela usa `app_id` "nmr5-rtu-bitbyte-rust" (WM_CLASS no X11), igual ao arquivo .desktop do .deb.
- Captura `docs/capturas/debian_calculadora_4-20_0-100.png`: o `.run` (build 16) no WSLg, X11, Vulkan llvmpipe,
  capturado com `import -window <id>` da propria janela. Num Xvfb puro a mesma captura sai preta.
