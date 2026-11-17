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
    mA = 20 * (eng - BIAS) / (SCALE - BIAS)       (vale para os dois transdutores)
    INT16: positivo INT(mA/20*32767), negativo ROUNDDOWN(mA/20*32768)

Caminhos inversos so onde a resposta e unica e exata:
- BIAS + SCALE -> minimo/maximo, sempre com o transdutor escolhido (4-20: min = (4*BIAS + SCALE)/5, max = SCALE;
  0-20: min = BIAS, max = SCALE).
- INT16/HEX16 -> eng pela formula do SCADA. eng -> INT16 trunca, entao a volta pode diferir em 1 contagem.
- BitByte -> PTNO segue a versao Java: PseudoPoint 7000-8192 da PTNO 0 com aviso e os blocos sem ponto dao erro;
  nada e inventado.

Vetores conferidos nos testes (`cargo test --release --lib`):
- 4-20 mA 0..80: BIAS -20, SCALE 80; eng 0/20/40/60/80 -> 4/8/12/16/20 mA -> 6553/13106/19660/26213/32767.
- Banco DB4: 4-20 0..100 -> -25/100; 4-20 -10..10 -> -15/10; 0-20 -36..36 -> -36/36.
- Inverso: BIAS -25, SCALE 100, 4-20 -> 0..100.
- Bipolar 0-20 0..100: -100/-50/0/50/100 -> -20/-10/0/10/20 mA -> -32768/-16384/0/16383/32767.

Capturas do exe release (build 8) em `docs/capturas/`: calculadora 4-20 mA 0..100 (BIAS -25, SCALE 100),
grafico da escala, Sobre e canais/protocolos.
