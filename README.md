# NMR5 RTU BitByte (Rust)

Ferramenta do SCADA NMR5 em Rust com GPUI (a biblioteca de interface do editor Zed). Mesmas regras das versoes
Web, Java, C++ e Python: calculadora analogica, conversor BITBYT/PNTNO e as tabelas de UTRs, canais/protocolos e
cabos.

Versao 0.5.0. Titulo da janela: "NMR5 RTU BitByte 0.5.0 - Rust". Ajuda > Sobre mostra versao, numero e
data do build, versoes de Rust e GPUI, a licenca e os links (clicaveis) dos repositorios GitHub e GitLab
(github.com/mauriciomenon/NMR5_RTU_BitByte_Rust e gitlab.com/mauricio.menon/nmr5_rtu_bitbyte_rust).
Historico de versoes: CHANGELOG.md.

## Download e uso (Windows 11 amd64)

Em `dist\w11\amd64\` (gerado por `.\build_w11_amd64.ps1`):

| Arquivo | O que e |
|---|---|
| `nmr5-rtu-bitbyte-rust-0.5.0-w11-amd64.exe` | executavel unico: duplo clique, sem instalar, sem pasta extra |
| `nmr5-rtu-bitbyte-rust-0.5.0-w11-amd64.zip` | o mesmo exe com este README e a licenca |
| `nmr5-rtu-bitbyte-rust-0.5.0-w11-amd64-installer.exe` | instalador (pede administrador): Arquivos de Programas, atalho "NMR5 RTU BitByte (Rust)" no menu Iniciar, desinstalar em Configuracoes > Apps |
| `SHA256SUMS.txt` | sha256 dos tres arquivos |

Nao precisa de runtime: o exe e estatico em relacao ao Rust e usa so DLLs do proprio Windows (DirectX 11,
DirectWrite). Placa de video ou driver sem DirectX 11 nao abre a janela.

## Download e uso (Debian 13 amd64)

Em `dist/debian/amd64/` (gerado por `./build_debian_amd64.sh`; do Windows, pelo WSL:
`pwsh -NoProfile -File .\build_debian_amd64_wsl.ps1`):

| Arquivo | O que e |
|---|---|
| `nmr5-rtu-bitbyte-rust-0.5.0-debian-amd64.deb` | pacote: `sudo apt install ./nmr5-rtu-bitbyte-rust-0.5.0-debian-amd64.deb`; instala o comando `nmr5-rtu-bitbyte-rust`, o atalho "NMR5 RTU BitByte (Rust)" no menu e o icone; remover com `sudo apt remove nmr5-rtu-bitbyte-rust` |
| `nmr5-rtu-bitbyte-rust-0.5.0-debian-amd64.run` | executavel unico: `chmod +x` e rodar, sem instalar (extrai para `~/.cache/nmr5_rtu/`) |
| `nmr5-rtu-bitbyte-rust-0.5.0-debian-amd64.zip` | pasta com o binario `nmr5-rtu-bitbyte-rust`, este README e a licenca |
| `SHA256SUMS.txt` | sha256 dos tres arquivos |

O GPUI desenha com Vulkan: precisa de `libvulkan1` e de um driver Vulkan (o da placa de video, ou
`mesa-vulkan-drivers`, que tambem traz o driver por software). O `.deb` ja pede `libvulkan1` e as bibliotecas de
X11/Wayland; para o `.run` e o `.zip`: `sudo apt install libvulkan1 mesa-vulkan-drivers libxkbcommon-x11-0`.
Funciona em X11 e Wayland (X11 preferido, ver abaixo).

## Linux: X11 e Wayland

O programa abre em X11 sempre que houver servidor X (`DISPLAY`), inclusive num desktop Wayland (via XWayland).
Sem servidor X, usa Wayland como reserva e mostra na abertura o aviso "Modo de exibicao" com a causa e o comando
de instalacao da distro (o mesmo texto vai para o terminal e para o registro de erro). Sem X11 e sem Wayland: mensagem
no terminal e saida com codigo 2.

Para escolher o modo: `NMR5_BACKEND=x11` ou `NMR5_BACKEND=wayland` (sem aviso). `WAYLAND_DISPLAY=` (vazio) tambem
fixa o X11.

| Distro | Bibliotecas X11 (sem elas o programa nao abre) | Servidor X num desktop Wayland |
|---|---|---|
| Debian / Ubuntu | `sudo apt install libxcb1 libxkbcommon0 libxkbcommon-x11-0` | `sudo apt install xwayland` |
| Fedora / RHEL | `sudo dnf install libxcb libxkbcommon libxkbcommon-x11` | `sudo dnf install xorg-x11-server-Xwayland` |
| Arch | `sudo pacman -S libxcb libxkbcommon libxkbcommon-x11` | `sudo pacman -S xorg-xwayland` |
| openSUSE | `sudo zypper install libxcb1 libxkbcommon0 libxkbcommon-x11-0` | `sudo zypper install xwayland` |

O `.deb` ja instala as bibliotecas. Nos dois modos o desenho usa Vulkan (`libvulkan1` e um driver, ver acima).
No WSLg (Windows) o modo Wayland nao abre: o GPUI 0.2.2 exige `xdg_wm_base` 2 ou mais e o compositor do WSLg nao
oferece; la o programa usa o X11 do proprio WSLg.

## Calculadora analogica

Regra do SCADA NMR5 (planilha "Escala de conversao entre a UTR e o SCADA" e banco RANGER_SOANLG):

    eng = BIAS + (SCALE - BIAS) * INT16 / 32767        SCALE = valor de engenharia no INT16 32767
    4-20 mA: BIAS = (5*min - max)/4, SCALE = max       0-20 mA: BIAS = min, SCALE = max

- SCALE e o maximo da faixa (Range sup) direto, nos dois tipos e no Bipolar, como no Java. Ate a 0.3.0 era
  recomposto como BIAS + inclinacao e perdia precisao em faixas extremas (4-20 mA, -10000000000000000..0.1 dava
  SCALE 0; agora 0.1).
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
- Mesmas regras e vetores de teste da versao Web 0.4.0 (paridade entre as 5 versoes).

## Grafico da escala

Exibir > Grafico da escala (ou o botao Grafico na linha do transdutor, a direita) abre uma janela como o grafico da planilha:
ENG (valor de engenharia do SCADA) x INT16 (com a corrente em mA embaixo), a reta da regra, os 5 pontos da
tabela e, em vermelho, o valor atual da calculadora. Acompanha a calculadora ao vivo. Desde a 0.5.0 um grafico
pequeno fica a direita dos campos Escala e Valor; o botao Grafico abre o grande.

A "Tabela" abaixo tem a coluna Ponto (0%, 25%, 50%, 75%, 100% da faixa) e a linha "Atual", com o valor da
calculadora na ordem do INT16 (sobre um dos pontos, a linha do ponto vira "Atual (0%)", por exemplo). Valores
centralizados, como na tabela de faixas do Conversor.

## Conversor BITBYTE/PNTNO

Conversor de pontos digitais (SOSTAT). Desde a 0.5.0, uma linha por sentido: "BITBYTE → PNTNO" e "PNTNO → BITBYTE",
cada uma com campo, botao Converter (ou Enter) e o resultado ao lado, num campo so leitura que se seleciona e copia.
Abaixo, a tabela "Faixas definidas" na largura da janela, a meia distancia entre o conversor (secao "Conversao") e o
bloco "Referencia", que fica no fim da aba. Numeros com ponto nos milhares (10.000-11.023). Cada regra numa linha,
com os "=" alinhados e o d em italico; embaixo da tabela, a legenda: d = BITBYTE - inicio da faixa BITBYTE da linha;
div e mod = quociente e resto da divisao inteira.
Na tela o nome e BITBYTE (nome historico); a
coluna do banco continua BITBYT. Ate a 0.2.0 a tela chamava o BITBYT de "PTNO" e o PNTNO de "BitByte"; os numeros
sao os mesmos.

Regra da Secao 21 do SDRM (IEC-870-5 nao balanceado). Vale para as UTRs padrao. Nao vale para SEMD1, SEMD3, SEMD4,
CAG60 e UTRCLP (numeracao propria: consultar o banco), nem para UTRs pseudo (CCR*, UTRRTC*, UTRDTS*, UTRCMD, UTRDUP,
UTRIDB, UTRIBCAL, AGC*, STAUTR: BITBYT = 0). Nas UTRs CD01, ECCANDE (em parte), 765kV-P e 765kV-A os pontos 4WAY
usam PNTNO = 4096 + 2 x (BITBYT - 25000). Na faixa de pseudo ponto, SEMD1, SEMD3 e SEMD4 tem pontos reais com
BITBYT preenchido: so o banco responde. Ha tambem pontos divergentes em UTRs padrao (ex.: UTR670-1): para um ponto
especifico, o banco e a referencia. Na tela, no bloco Referencia, em fonte de 12 px: "SDRM Secao 21 e banco de dados
do SCADA NMR5." e, embaixo, "SEMD1, SEMD3, SEMD4, CAG60, UTRCLP, pseudo (UTR), CD-01 (4WAY), ECCANDE e 765kV nao
seguem a regra acima."

PNTNO 0-2047 (PNTNO → BITBYT) da o BITBYT do bloco 2WAY sem timestamp, com a mensagem "Bloco 2WAY sem timestamp
(Secao 21). Se for analogico (SOANLG): BITBYT = PNTNO."

| Tipo | BITBYT (endereco IEC) | PNTNO (ponto NM) | Regra |
|---|---|---|---|
| Analogico | 0-2047 | 0-2047 | PNTNO = BITBYT (so BITBYT → PNTNO) |
| 2WAY sem timestamp | 10000-11023 | 0-2046 | PNTNO = (BITBYT - 10000) x 2 |
| 2WAY com timestamp | 15000-16023 | 2048-4094 | PNTNO = (BITBYT - 15000) x 2 + 2048 |
| 4WAY sem timestamp | 20000-20255 | 4096-4599 | d = BITBYT - 20000; PNTNO = int(d/8) x 16 + d mod 8 + 4096 |
| 4WAY com timestamp | 25000-25255 | 4608-5111 | d = BITBYT - 25000; PNTNO = int(d/8) x 16 + d mod 8 + 4608 |
| LACH sem timestamp | 33000-33255 | 5120-5623 | d = BITBYT - 33000; PNTNO = int(d/8) x 16 + d mod 8 + 5120 |
| LACH com timestamp | 36000-36255 | 5632-6135 | d = BITBYT - 36000; PNTNO = int(d/8) x 16 + d mod 8 + 5632 |
| Pseudo ponto | - | 7000-8192 | PNTNO → BITBYT da 0 |

- PNTNO -> BITBYT: PNTNO impar em 0-4095 e os restos 8 a 15 de cada grupo de 16 dos blocos de 2 bits dao erro.
  Exemplos: 36086 <-> 5798, 36087 <-> 5799, 25133 <-> 4869, 25143 <-> 4887.
- Com/sem timestamp e o nome do bloco no SDRM; o SOETYP do ponto esta no banco.
- Mesma regra, textos e vetores de teste nas 5 versoes (Web, Python, Java, C++ e Rust).

## Guia NMR5

Ajuda > Guia NMR5 abre o guia comum aos 5 apps (SDRM, conta do SCADA, blocos SOSTAT, exemplos resolvidos e
fontes) numa janela propria, com rolagem; a janela principal continua usavel e abrir de novo traz a mesma janela.
O conteudo (`assets/guia/guia.json`, formato `guia-nmr5/1`) e as figuras (`@2x`) vao embutidos no exe.

## Tabelas

Localizacao das UTRs (66 linhas), Canais e protocolos (base de 2026-07-14) e Cabos (documento 6006-DC-7199-E R1;
clique numa linha Laranja/Violeta abre os 9 condutores). Canais: tipo como na base (PCI = canal serial, TCP = canal
de rede); Baud so em canal serial, IP e porta so em canal TCP. Os dados sao os mesmos arquivos `data/*.csv` da versao
Python, embutidos no exe.

## Registro de erro

Se o app fechar por falha interna, o relatorio (hora, mensagem, local e backtrace) vai para
`%LOCALAPPDATA%\NMR5\nmr5-rtu-bitbyte-rust-erro.log` (Windows) ou `$XDG_STATE_HOME/nmr5/` (sem a variavel:
`~/.local/state/nmr5/`) no Linux.

## Build

Ver `README-BUILD.txt`. Resumo: Rust (rustup, MSVC) + Windows SDK (fxc.exe), depois `.\build_w11_amd64.ps1`.
Debian: `./build_debian_amd64.sh` (testado no Debian 13 do WSL). macOS: `./build_macos_arm64.sh` esta escrito mas
NAO foi testado (sem Mac); detalhes no README-BUILD.txt. Notas sobre o GPUI e a regra da calculadora: `docs/NOTAS_TECNICAS.md`.

## Testes

`cargo test --release --lib`: 50 testes (alinhamento das colunas; registro de erro; escolha X11/Wayland em debian, fedora, arch, opensuse, outra distro e escolha do usuario; guia: JSON valido, toda figura citada embutida, versao web com as figuras e tabelas largas dentro da borda direita; vetores da planilha e do banco, SCALE = Range sup exato numa faixa extrema, bipolar, caminho inverso, campos que
nao se apagam, gramatica de numeros, tabelas e cabos; no conversor: todos os vetores da auditoria do SOSTAT nos
dois sentidos com titulo e mensagem, ida e volta dos 3072 enderecos, a varredura de -5 a 70000 contra a regra da
0.2.0, que prova que nenhuma resposta que ja era numero mudou, so as 5 mensagens de -5 a 9000, nenhum texto da tela
com os nomes antigos e a licenca).

## Licenca

Licenca: GPL v2 ou posterior (`LICENSE`, SPDX `GPL-2.0-or-later`).

Componentes de terceiros mantem as licencas deles: o GPUI e `src/input.rs` (derivado do exemplo `input.rs` do
GPUI, Zed Industries) sao Apache-2.0, compativel com a GPL v2 ou posterior.
