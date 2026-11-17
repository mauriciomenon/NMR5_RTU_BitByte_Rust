# NMR5 RTU BitByte (Rust)

Ferramenta do SCADA NMR5 em Rust com GPUI (a biblioteca de interface do editor Zed). Mesmas regras das versoes
Java, C++ e Python: calculadora analogica, conversao BitByte <-> PTNO e as tabelas de UTRs, canais/protocolos e
cabos.

Versao 0.2.0. Titulo da janela: "NMR5 RTU BitByte 0.2.0 - Rust". Ajuda > Sobre mostra versao, numero e
data do build, versoes de Rust e GPUI e os links (clicaveis) dos repositorios GitHub e GitLab
(github.com/mauriciomenon/NMR5_RTU_BitByte_Rust e gitlab.com/mauricio.menon/nmr5_rtu_bitbyte_rust).
Historico de versoes: CHANGELOG.md.

## Download e uso (Windows 11 amd64)

Em `dist\w11\amd64\` (gerado por `.\build_w11_amd64.ps1`):

| Arquivo | O que e |
|---|---|
| `nmr5-rtu-bitbyte-rust-0.2.0-w11-amd64.exe` | executavel unico: duplo clique, sem instalar, sem pasta extra |
| `nmr5-rtu-bitbyte-rust-0.2.0-w11-amd64.zip` | o mesmo exe com este README e a licenca |
| `nmr5-rtu-bitbyte-rust-0.2.0-w11-amd64-installer.exe` | instalador (pede administrador): Arquivos de Programas, atalho "NMR5 RTU BitByte (Rust)" no menu Iniciar, desinstalar em Configuracoes > Apps |
| `SHA256SUMS.txt` | sha256 dos tres arquivos |

Nao precisa de runtime: o exe e estatico em relacao ao Rust e usa so DLLs do proprio Windows (DirectX 11,
DirectWrite). Placa de video ou driver sem DirectX 11 nao abre a janela.

## Download e uso (Debian 13 amd64)

Em `dist/debian/amd64/` (gerado por `./build_debian_amd64.sh`; do Windows, pelo WSL:
`pwsh -NoProfile -File .\build_debian_amd64_wsl.ps1`):

| Arquivo | O que e |
|---|---|
| `nmr5-rtu-bitbyte-rust-0.2.0-debian-amd64.deb` | pacote: `sudo apt install ./nmr5-rtu-bitbyte-rust-0.2.0-debian-amd64.deb`; instala o comando `nmr5-rtu-bitbyte-rust`, o atalho "NMR5 RTU BitByte (Rust)" no menu e o icone; remover com `sudo apt remove nmr5-rtu-bitbyte-rust` |
| `nmr5-rtu-bitbyte-rust-0.2.0-debian-amd64.run` | executavel unico: `chmod +x` e rodar, sem instalar (extrai para `~/.cache/nmr5_rtu/`) |
| `nmr5-rtu-bitbyte-rust-0.2.0-debian-amd64.zip` | pasta com o binario `nmr5-rtu-bitbyte-rust`, este README e a licenca |
| `SHA256SUMS.txt` | sha256 dos tres arquivos |

O GPUI desenha com Vulkan: precisa de `libvulkan1` e de um driver Vulkan (o da placa de video, ou
`mesa-vulkan-drivers`, que tambem traz o driver por software). O `.deb` ja pede `libvulkan1` e as bibliotecas de
X11/Wayland; para o `.run` e o `.zip`: `sudo apt install libvulkan1 mesa-vulkan-drivers libxkbcommon-x11-0`.
Funciona em X11 e Wayland.

## Calculadora analogica

Regra do SCADA NMR5 (planilha "Escala de conversao entre a UTR e o SCADA" e banco RANGER_SOANLG):

    eng = BIAS + (SCALE - BIAS) * INT16 / 32767        SCALE = valor de engenharia no INT16 32767
    4-20 mA: BIAS = (5*min - max)/4, SCALE = max       0-20 mA: BIAS = min, SCALE = max

- Exemplo do banco DB4: 4-20 mA, 0..100 -> BIAS -25, SCALE 100 (abre assim). 4-20 mA -10..10 -> BIAS -15,
  SCALE 10. 0-20 mA -36..36 -> BIAS -36, SCALE 36.
- Caminho inverso: digitar BIAS e SCALE (do banco) da minimo e maximo para o transdutor escolhido.
- Qualquer campo de valor (engenharia, mA, INT16, HEX16) recalcula os outros. Mudar um valor nunca apaga os
  outros campos; valor invalido mostra o erro e mantem o resto.
- Faixa Unipolar (pontos min, 25%, 50%, 75%, max) ou Bipolar: sempre -20..+20 mA (tipo 0-20), INT16
  -32768..32767; minimo = valor em -20 mA, BIAS = valor em 0 mA (o centro; 0 numa faixa simetrica), SCALE = max;
  pontos -max, -50%, BIAS, +50%, max. Escolher Bipolar seleciona 0-20 mA; escolher 4-20 mA volta para Unipolar.
- INT16 como a planilha: positivo INT(mA/20*32767); negativo no Bipolar ROUNDDOWN(mA/20*32768) (e volta *20/32768);
  no Unipolar um valor negativo usa 32767 e fica fora de escala. Por isso eng -> INT16 -> eng pode diferir em 1
  contagem.
- Numeros como as outras versoes (Python "%.6g"); HEX16 em minusculas (0x4ccc). Aceita virgula ou ponto decimal;
  HEX16 com ou sem 0x.
- Mesmas regras e vetores de teste da versao Web 0.2.0 (paridade entre as 5 versoes).

## Grafico da escala

Exibir > Grafico da escala (ou o botao Grafico ao lado da tabela) abre uma janela como o grafico da planilha:
valor de engenharia do SCADA x INT16 (com a corrente em mA), a reta da regra, os 5 pontos da tabela e, em
vermelho, o valor atual da calculadora. Acompanha a calculadora ao vivo.

## BitByte <-> PTNO

Um campo e dois botoes: BitByte (PTNO -> BitByte) e PTNO (BitByte -> PTNO). Avisos iguais aos das outras
versoes (SOSTAT, 2WAY sem timestamp, PseudoPoint 7000-8192 retorna PTNO 0).

## Tabelas

Localizacao das UTRs (66 linhas), Canais e protocolos (base de 2026-07-14) e Cabos (documento 6006-DC-7199-E R1;
clique numa linha Laranja/Violeta abre os 9 condutores). Os dados sao os mesmos arquivos `data/*.csv` da versao
Python, embutidos no exe.

## Build

Ver `README-BUILD.txt`. Resumo: Rust (rustup, MSVC) + Windows SDK (fxc.exe), depois `.\build_w11_amd64.ps1`.
Debian: `./build_debian_amd64.sh` (testado no Debian 13 do WSL). macOS: `./build_macos_arm64.sh` esta escrito mas
NAO foi testado (sem Mac); detalhes no README-BUILD.txt. Notas sobre o GPUI e a regra da calculadora: `docs/NOTAS_TECNICAS.md`.

## Testes

`cargo test --release --lib`: 28 testes (vetores da planilha e do banco, bipolar, caminho inverso, campos que
nao se apagam, gramatica de numeros, todos os casos do BitByte da versao Python, tabelas e cabos).

## Licenca

BSD 2-Clause (`LICENSE`). `src/input.rs` deriva do exemplo `input.rs` do GPUI (Apache-2.0, Zed Industries).
