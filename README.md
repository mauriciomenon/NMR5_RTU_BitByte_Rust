# NMR5 RTU BitByte (Rust)

Ferramenta do SCADA NMR5 em Rust com GPUI (a biblioteca de interface do editor Zed). Mesmas regras das versoes
Web, Java, C++ e Python: calculadora analogica, conversor BITBYT/PNTNO e as tabelas de UTRs, canais/protocolos e
cabos.

Versao 2.0.1. Titulo da janela: "NMR5 RTU BitByte 2.0.1 - Rust". Ajuda > Sobre mostra versao, numero e
data do build, versoes de Rust e GPUI, a licenca e os links (clicaveis) dos repositorios GitHub e GitLab
(github.com/mauriciomenon/NMR5_RTU_BitByte_Rust e gitlab.com/mauricio.menon/nmr5_rtu_bitbyte_rust).
Historico de versoes: CHANGELOG.md.

## Build rapido

Na raiz do repo, com tudo commitado (com alteracao nao commitada o comando para e lista os arquivos). Um comando
por sistema: confere as ferramentas, roda os testes, compila em release, confere que o binario nao tem dado
pessoal e so no fim troca a pasta de produtos.

| Sistema | Comando | Produtos | Ultima conferencia |
|---|---|---|---|
| Windows 11 amd64 | `pwsh -NoProfile -File .\build_w11_amd64.ps1` | `dist\w11\amd64\`: `.exe`, `.zip`, instalador | 2026-11-26 (2.0.0): 55 s com `target\` pronto; do zero, 50 min com a maquina ocupada (2026-11-24) |
| Debian 13 amd64 (do Windows, via WSL) | `pwsh -NoProfile -File .\build_debian_amd64_wsl.ps1` | `dist\debian\amd64\`: `.deb`, `.run`, `.zip` | 2026-11-17 |
| Debian 13 amd64 | `./build_debian_amd64.sh` | `dist/debian/amd64/` | 2026-11-17 |
| macOS arm64 | `./build_macos_arm64.sh` | `dist/macos/arm64/` | nao testado (sem Mac) |

O primeiro build compila o GPUI (4 a 9 minutos); os seguintes reaproveitam `target\` e levam segundos. Limpar:
`pwsh -NoProfile -File .\clean.ps1`. Ferramentas, codigos de saida e o que cada pacote leva: `README-BUILD.txt`.

## Download e uso (Windows 11 amd64)

Em `dist\w11\amd64\` (gerado por `.\build_w11_amd64.ps1`):

| Arquivo | O que e |
|---|---|
| `nmr5-rtu-bitbyte-rust-2.0.1-w11-amd64.exe` | executavel unico: duplo clique, sem instalar, sem pasta extra |
| `nmr5-rtu-bitbyte-rust-2.0.1-w11-amd64.zip` | o mesmo exe com este README e a licenca |
| `nmr5-rtu-bitbyte-rust-2.0.1-w11-amd64-installer.exe` | instalador (pede administrador): Arquivos de Programas, atalho "NMR5 RTU BitByte (Rust)" no menu Iniciar, desinstalar em Configuracoes > Apps |
| `SHA256SUMS.txt` | sha256 dos tres arquivos |

Nao precisa de runtime: o exe e estatico em relacao ao Rust e usa so DLLs do proprio Windows (DirectX 11,
DirectWrite). Placa de video ou driver sem DirectX 11 nao abre a janela.

## Download e uso (Debian 13 amd64)

Em `dist/debian/amd64/` (gerado por `./build_debian_amd64.sh`; do Windows, pelo WSL:
`pwsh -NoProfile -File .\build_debian_amd64_wsl.ps1`):

| Arquivo | O que e |
|---|---|
| `nmr5-rtu-bitbyte-rust-2.0.1-debian-amd64.deb` | pacote: `sudo apt install ./nmr5-rtu-bitbyte-rust-2.0.1-debian-amd64.deb`; instala o comando `nmr5-rtu-bitbyte-rust`, o atalho "NMR5 RTU BitByte (Rust)" no menu e o icone; remover com `sudo apt remove nmr5-rtu-bitbyte-rust` |
| `nmr5-rtu-bitbyte-rust-2.0.1-debian-amd64.run` | executavel unico: `chmod +x` e rodar, sem instalar (extrai para `~/.cache/nmr5_rtu/`) |
| `nmr5-rtu-bitbyte-rust-2.0.1-debian-amd64.zip` | pasta com o binario `nmr5-rtu-bitbyte-rust`, este README e a licenca |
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

## Pontos Analogicos (calculadora)

Aba "Pontos Analógicos" desde a 1.0.0 (antes "Calculadora analogica"). Rotulos "Valor de ENG minimo", "Valor de ENG
maximo" e "Valor de ENG"; BIAS e SCALE com borda de resultado (duas vezes mais grossa). "Dentro da escala" em
verde escuro e "Fora da escala (4-20 mA Unipolar)" em vermelho escuro. Erros curtos: "Valor de ENG inválido.", "INT16 fora de -32768 a 32767.", "HEX16 fora de 0x0000 a 0xffff.", "Mínimo igual ao máximo.", "BIAS igual a SCALE.", "Valor de ENG máximo fora de -1000000000 a 1000000000.". Com a escala invalida nao ha tabela nem grafico, e o erro fica ate ela valer.

Regra do SCADA NMR5 (planilha "Escala de conversao entre a UTR e o SCADA" e banco RANGER_SOANLG):

    eng = BIAS + (SCALE - BIAS) * INT16 / 32767        SCALE = valor de engenharia no INT16 32767
    4-20 mA: BIAS = (5*min - max)/4, SCALE = max       0-20 mA: BIAS = min, SCALE = max

- SCALE e o maximo da faixa (Range sup) direto, nos dois tipos e no Bipolar, como no Java. Ate a 0.3.0 era
  recomposto como BIAS + inclinacao e perdia precisao em faixas extremas.
- Exemplo do banco do SCADA: 4-20 mA, 0..100 -> BIAS -25, SCALE 100 (abre assim). 4-20 mA -10..10 -> BIAS -15,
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
- Fora da escala: corrente fora da faixa do transdutor, ou INT16 digitado fora das contagens da faixa (6553 a 32767 em
  4-20 mA, 0 a 32767 em 0-20 mA). Fora de 16 bits o HEX16 mostra `--`.
- Campos com 10 algarismos, sem expoente; HEX16 em minusculas (0x4ccc). Aceita virgula ou ponto decimal; HEX16 com ou
  sem 0x.
- Mesma conta nas 5 versoes, valor por valor.

## Grafico da escala

Exibir > Grafico da escala (ou o botao Grafico na linha do transdutor, a direita) abre uma janela como o grafico da planilha:
ENG (valor de engenharia do SCADA) x INT16 (com a corrente em mA embaixo), a reta da regra, os 5 pontos da
tabela e, em vermelho, o valor atual da calculadora. Acompanha a calculadora ao vivo. Desde a 1.0.0 um grafico
pequeno fica a direita dos campos Escala e Valor; o botao Grafico abre o grande. Tres tracos: moldura e linhas dos
5 pontos finas e claras, zero tracejado, e do valor atual um pontilhado vermelho fino de cada eixo ate o ponto. O
ponto atual e desenhado por ultimo e maior, entao fica na frente quando cai sobre um dos 5 pontos.

Janela do grafico: titulo "Pontos Analógicos: BIAS, SCALE e Valores de Engenharia", o grafico, logo abaixo a linha "Faixa: 4-20 mA
Unipolar", "mín: 0  máx: 100", "BIAS: -25  SCALE: 100" (grupos a um tab) e "Valor Calculado:
INT16: ...  HEX16: ...  SCADA: ..." com os valores em vermelho. Numeros com no maximo 4 casas decimais. O grafico
sempre acompanha a aba. O ponto vermelho se arrasta com o mouse ao longo da reta (pega a 14 px dele), contagem a
contagem, e atualiza a aba e os campos. O desenho nunca sai da area do grafico, e rotulos de eixo proximos demais sao
omitidos.

A "Tabela" abaixo tem a coluna Ponto (0%, 25%, 50%, 75%, 100% da faixa) e a linha "Atual", com o valor da
calculadora na ordem do INT16 (sobre um dos pontos, a linha do ponto vira "Atual (0%)", por exemplo). Colunas
"Valor de ENG" e "SCADA", valores centralizados com no maximo 4 casas decimais; legenda embaixo (12 px):
"Legenda: Valor de ENG → Valor de Engenharia" e, dois tabs depois, "SCADA: SCADA (INT16 → ENG)".

## Pontos Digitais (conversor BITBYTE/PNTNO)

Aba "Pontos Digitais" desde a 1.0.0 (antes "Conversor BITBYT/PNTNO"). Conversor de pontos digitais (SOSTAT): uma
linha por sentido, "BITBYTE → PNTNO" e "PNTNO → BITBYTE", cada uma com campo, botao Converter (ou Enter) e o
resultado ao lado, num campo so leitura (borda de resultado) que se seleciona e copia.
Abaixo, a tabela "Faixas definidas" na largura da janela, a meia distancia entre o conversor (secao "Conversão") e o
bloco "Referência", que fica no fim da aba. Colunas Tipo, S_F (escrito S com F subscrito: inicio da faixa BITBYTE,
so nas linhas com d), BITBYTE, PNTNO e Equação. Numeros sem ponto nos milhares (o ponto confundia).
Tabela em 13 px. Cada equacao numa linha, com os "=" alinhados e o d em italico; legenda embaixo, numa linha,
em 12 px: "Legenda: d = BITBYTE − S_F  (Exemplo: no 4WAY sem timestamp S_F é 20000)", uns 5 tabs, "div e mod:
quociente e resto da divisão inteira."
Na tela o nome e BITBYTE (nome historico); a
coluna do banco continua BITBYT. Ate a 0.2.0 a tela chamava o BITBYT de "PTNO" e o PNTNO de "BitByte"; os numeros
sao os mesmos.

Regra da Secao 21 do SDRM (IEC-870-5 nao balanceado). Vale para as UTRs padrao. Nao vale para SEMD1, SEMD3, SEMD4,
CAG60 e UTRCLP (numeracao propria: consultar o banco), nem para UTRs pseudo (CCR*, UTRRTC*, UTRDTS*, UTRCMD, UTRDUP,
UTRIDB, UTRIBCAL, AGC*, STAUTR: BITBYT = 0). Nas UTRs CD01, ECCANDE (em parte), 765kV-P e 765kV-A os pontos 4WAY
usam PNTNO = 4096 + 2 x (BITBYT - 25000). Na faixa de pseudo ponto, SEMD1, SEMD3 e SEMD4 tem pontos reais com
BITBYT preenchido: so o banco responde. Ha tambem pontos divergentes em UTRs padrao (ex.: UTR670-1): para um ponto
especifico, o banco e a referencia. Na tela, no bloco Referência, em fonte de 12 px: "Atenção: cálculo não aplicável
para SEMD1, SEMD3, SEMD4, CAG60, UTRCLP, pseudo (UTR), CD-01 (4WAY), ECCANDE e 765kV." e, embaixo, "SDRM Seção 21
(ABB/Hitachi) e database SCADA NMR5."

PNTNO par de 0 a 2046 (PNTNO → BITBYTE) da o BITBYTE do bloco 2WAY sem timestamp. A unica mensagem do conversor e "Entrada
inválida.".

| Tipo | S_F | BITBYTE | PNTNO | Equação (d = BITBYTE - S_F) |
|---|---|---|---|---|
| Analógico | | 0-2047 | 0-2047 | PNTNO = BITBYTE |
| 2WAY sem timestamp | 10000 | 10000-11023 | 0-2046 | PNTNO = 2·d |
| 2WAY com timestamp | 15000 | 15000-16023 | 2048-4094 | PNTNO = 2048 + 2·d |
| 4WAY sem timestamp | 20000 | 20000-20255 | 4096-4599 | PNTNO = 4096 + 16·(d div 8) + (d mod 8) |
| 4WAY com timestamp | 25000 | 25000-25255 | 4608-5111 | PNTNO = 4608 + 16·(d div 8) + (d mod 8) |
| LACH sem timestamp | 33000 | 33000-33255 | 5120-5623 | PNTNO = 5120 + 16·(d div 8) + (d mod 8) |
| LACH com timestamp | 36000 | 36000-36255 | 5632-6135 | PNTNO = 5632 + 16·(d div 8) + (d mod 8) |
| Pseudoponto | | - | 7000-8192 | PNTNO → BITBYTE é 0 |

- PNTNO -> BITBYT: PNTNO impar em 0-4095 e os restos 8 a 15 de cada grupo de 16 dos blocos de 2 bits dao erro.
  Exemplos: 36086 <-> 5798, 36087 <-> 5799, 25133 <-> 4869, 25143 <-> 4887.
- Com/sem timestamp e o nome do bloco no SDRM; o SOETYP do ponto esta no banco.
- Mesma regra, textos e vetores de teste nas 5 versoes (Web, Python, Java, C++ e Rust).

## Temas

Configuracoes > Tema: Gruvbox, Escuro, Claro, Cinza, Azul, Dracula (os mesmos nomes e cores dos apps Python, Java
e C++) e Rust (o visual deste app, o tema de uma primeira execucao). O quadradinho a direita das abas passa para o
proximo tema. A escolha fica em `%APPDATA%\NMR5\nmr5-rtu-bitbyte-rust.ini` (Windows) ou
`~/.config/NMR5/nmr5-rtu-bitbyte-rust.ini` (Linux) e volta na proxima vez. O Guia NMR5 continua uma pagina clara
em todos os temas.

## Guia NMR5

Ajuda > Guia NMR5 abre o guia comum aos 5 apps (SDRM, conta do SCADA, blocos SOSTAT, exemplos resolvidos e
fontes) numa janela propria, com rolagem; a janela principal continua usavel e abrir de novo traz a mesma janela.
O conteudo (`assets/guia/guia.json`, formato `guia-nmr5/1`) e as figuras (`@2x`) vao embutidos no exe. Ajuda > Guia
no navegador grava a copia web (texto selecionavel) em `%LOCALAPPDATA%\NMR5\guia` (Linux: `~/.local/state/nmr5/guia`)
e abre no navegador.

## Tabelas

Busca (como no app Python): so a aba Localizacao das UTRs tem o campo "Buscar na tabela", acima da tabela. Digitar
filtra as linhas por qualquer coluna, sem diferenciar maiusculas nem acentos ("forca" acha "Casa de Força");
aparece "Filtro ativo" e o "×" do campo limpa. "Ir" (ou Enter) marca as celulas encontradas; Editar > Copiar
copia as celulas marcadas.

Copia: clique numa celula seleciona; duplo clique copia a celula. Clique direito na celula: Copiar valor, Copiar
linha, Copiar tabela (e Copiar IP e porta nos canais IEC 104); no cabecalho: Copiar cabecalho, Copiar tabela.
Editar: Copiar (Ctrl+C), Copiar tabela (Ctrl+Shift+C), Selecionar tudo (Ctrl+A). Arquivo > Limpar
filtros/cálculos volta o conversor, a calculadora e a busca ao inicio.

Teclado: Alt (apertado e solto sozinho; Alt+Shift e Alt+Tab nao contam) ou F10 destaca o menu Arquivo; setas andam
pelos menus e itens (seta para a direita abre Tema), Enter ou Espaco executa, Esc fecha um nivel; um menu aberto pelo
mouse tambem pega essas teclas. Tab e Shift+Tab passam de um campo para o outro e selecionam o texto. Enter ou Espaco na linha
Laranja/Violeta clicada abre ou fecha o grupo. Sobre e o aviso do Linux fecham com OK, Enter ou Esc.

Localizacao das UTRs (66 linhas), Canais e protocolos (banco do SCADA) e Cabos (documento 6006-DC-7199-E R1;
clique numa linha Laranja/Violeta abre os 9 condutores). Canais: tipo como na base (PCI = canal serial, TCP = canal
de rede); Baud so em canal serial, IP e porta so em canal TCP. Os dados sao os mesmos arquivos `data/*.csv` da versao
Python, embutidos no exe; desde a 1.0.0 o SOM tem 3 digitos em cada numero, como no SSA (A01R01 virou A001R001,
T75A03 virou T075A003).

Desde a 1.0.0 as colunas sao espacadas pelo centro: larguras iguais, e a coluna cujo texto precisa de mais fica com
o que precisa (as outras dividem o resto). UTRs, canais e cabos todas centralizadas; nos cabos, um quadradinho de cor
em tom sobrio a esquerda de cada nome de cor (Cor, P&B, Cor Anilha), alinhados na vertical. Janela maximizada: o conteudo para em 1240 px de
largura, centralizado, e a aba Pontos Digitais para de crescer na altura em 680 px, para nao abrir vazios no meio.

## Registro de erro

Se o app fechar por falha interna, o relatorio (hora, mensagem, local e backtrace) vai para
`%LOCALAPPDATA%\NMR5\nmr5-rtu-bitbyte-rust-erro.log` (Windows) ou `$XDG_STATE_HOME/nmr5/` (sem a variavel:
`~/.local/state/nmr5/`) no Linux.

## Build

Ver `README-BUILD.txt`. Resumo: Rust (rustup, MSVC) + Windows SDK (fxc.exe), depois `.\build_w11_amd64.ps1`.
Debian: `./build_debian_amd64.sh` (testado no Debian 13 do WSL). macOS: `./build_macos_arm64.sh` esta escrito mas
NAO foi testado (sem Mac); detalhes no README-BUILD.txt. Notas sobre o GPUI e a regra da calculadora: `docs/NOTAS_TECNICAS.md`.

## Testes

`cargo test --release` (o build oficial roda todos; o CI roda no Linux, com `cargo fmt` e `cargo clippy`): 65 testes, 61 da logica (`src/lib.rs` e modulos) e 4 do campo
de texto e dos menus. Referencias de fora: todos os vetores da auditoria do SOSTAT nos dois sentidos, ida e volta dos 3072
enderecos, vetores da planilha e do banco do SCADA (BIAS/SCALE, tabela 4-20 mA, bipolar, caminho inverso), SCALE =
Range sup exato numa faixa extrema, documento 6006-DC-7199-E nos cabos, CSV de UTRs e de canais com os mesmos nomes
e Logic. Tambem: gramatica de numeros, campos que nao se apagam, INT16 alem do i64, larguras de coluna da regra dos
5 apps, rotulos de eixo sem sobreposicao, busca e marcas do "Ir" na tabela real, copia das marcas por linha,
colar sem quebra de linha, IME dentro do texto, escolha X11/Wayland por distro, guia (JSON, figuras, copia web),
contraste dos 7 temas, registro de erro, licenca e nenhum texto da tela com os nomes antigos.

## Licenca

Licenca: GPL v2 ou posterior (`LICENSE`, SPDX `GPL-2.0-or-later`).

Componentes de terceiros mantem as licencas deles: o GPUI e `src/input.rs` (derivado do exemplo `input.rs` do
GPUI, Zed Industries) sao Apache-2.0, compativel com a GPL v2 ou posterior.
