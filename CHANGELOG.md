# Changelog

## 0.5.0 - 2026-11-18

Prova de conceito de interface (TAREFA_rust_poc_ui.md); depois de aprovada, vai para Python, C++, Java e Web.

- Copiar em tudo: menu Editar (Copiar Ctrl+C, Copiar tabela Ctrl+Shift+C em TSV que cola no Excel, Selecionar tudo
  Ctrl+A); clique seleciona a celula; clique direito em celulas (Copiar valor / linha / tabela), cabecalhos
  (Copiar cabecalho / tabela) e campos (Copiar valor). Duplo clique num campo seleciona o texto.
- Menus Arquivo / Editar / Exibir / Ajuda com atalhos (Ctrl+1..5 abas, Ctrl+G grafico, F1 guia, Ctrl+Q sair).
- Conversor: BITBYTE na tela; uma linha por sentido com Converter (azul, como na 0.4.0) e resultado selecionavel;
  sem Limpar. Secao "Conversao"; a tabela "Faixas definidas", na largura da janela, fica a meia distancia entre o
  conversor e o bloco "Referencia", que vai para o fim da aba. Ponto nos milhares; regras curtas, uma linha cada,
  com o mesmo d (legenda embaixo da tabela): PNTNO = 4.096 + 16·(d div 8) + (d mod 8), "=" alinhados, d em italico.
  Referencia em 12 px, so "SDRM Secao 21 e banco de dados do SCADA NMR5." e "SEMD1, SEMD3, SEMD4, CAG60, UTRCLP,
  pseudo (UTR), CD-01 (4WAY), ECCANDE e 765kV nao seguem a regra acima."
- Todas as tabelas: linhas mais fortes e mais espaco antes e depois do texto de cada celula.
- Canais e protocolos: IP e Porta sairam das colunas; viram dica na linha da UTR506 e UTR506-1 e "Copiar IP e porta".
- Cabos: marcas ▸/▾ no numero do par; linhas de grupo e condutores abertos com o visual das linhas comuns.
- Calculadora: campos mais estreitos e um grafico pequeno a direita deles, que acompanha o calculo; o botao Grafico
  continua na linha do transdutor e abre o grande. Mais espaco entre as secoes. "Tabela de 5 pontos" virou
  "Tabela", com a coluna Ponto (0% a 100%), a linha "Atual" com o valor calculado e os valores centralizados como
  na tabela de faixas do Conversor.
- Todas as abas: espaco entre a barra de abas e o primeiro conteudo.
- Guia NMR5: figuras e tabelas cabem na largura da janela (a linha "4-20 mA a partir de 0 ..." passava da borda
  direita; agora o texto quebra dentro da celula), mais espaco em volta das caixas, botao "Abrir no navegador"
  (Ajuda > Guia no navegador) com a versao web, de texto selecionavel. Tabelas com fonte menor, titulo em
  destaque e celulas marcadas so com o texto colorido (sem fundo, sem negrito). Tabela de blocos: "Bloco
  (BITBYTE)", tipos abreviados (ST/CT, com legenda), coluna "Seguem a Secao 21", situacao com maiuscula
  ("Utilizado", "Definido, nao utilizado") e nota sobre a formula estendida do GTW-L50; "usar" virou "utilizar".

## 0.4.0 - 2026-11-18

Rodada 3 das 5 versoes (Web 0.4.0, Python 1.6.0, Java 7.7.0, C++ 1.6.0 e Rust 0.4.0), com os mesmos textos e
vetores de teste.

- SCALE agora e o Range sup direto (corrige perda de precisao com faixas extremas). Ate a 0.3.0 o SCALE era
  recomposto como BIAS + inclinacao: 4-20 mA com faixa -10000000000000000..0.1 dava SCALE 0; agora da 0.1, no
  Unipolar e no Bipolar. Os vetores de antes nao mudam (4-20 mA 0..100 continua BIAS -25, SCALE 100).
- Conversor BITBYT/PNTNO (SOSTAT): nota "Regra do SDRM Secao 21. Para um ponto especifico, o banco e a
  referencia."; no "?": "Excecoes: SEMD1, SEMD3, SEMD4, CAG60, UTRCLP, UTRs pseudo e 4WAY de CD01, ECCANDE e 765kV.
  Ha pontos divergentes tambem em UTRs padrao (ex.: UTR670-1)."; PNTNO 0-2047 (PNTNO → BITBYT) mostra "Bloco 2WAY
  sem timestamp (Secao 21). Se for analogico (SOANLG): BITBYT = PNTNO.".
- Guia NMR5 revisado (tom formal, explicacoes mais completas, pontos fora da regra em UTRs padrao e a ambiguidade
  do PNTNO 0-2047), com as figuras regeneradas.
- Retoques: grafico com "ENG (SCADA)" no eixo vertical e as linhas "INT16" e "mA" no eixo horizontal, resumo na
  fonte base e janela um pouco menor; o "?" do conversor na fonte base.
- Setas na tela com → ("Escala (UTR → SCADA)", "SCADA (INT16 → ENG)" e o valor atual do grafico); tabelas com
  numeros a direita, faixas e codigos (0-2047, 0x4ccc, IP) centralizados e texto a esquerda, cabecalho junto.
- Registro de erro: se o app fechar por falha interna, hora, mensagem, local e backtrace vao para
  `nmr5-rtu-bitbyte-rust-erro.log` (Windows `%LOCALAPPDATA%\NMR5`, Linux `~/.local/state/nmr5`).
- Linux: abre em X11 quando ha servidor X (antes o GPUI ia direto para o Wayland); Wayland so como reserva, com
  aviso "Modo de exibicao" na abertura e o comando da distro; `NMR5_BACKEND=x11|wayland` escolhe o modo.

## 0.3.0 - 2026-11-17

Correcao do conversor digital (SOSTAT), agora aba "Conversor BITBYT/PNTNO". A mesma correcao, com os mesmos textos e
vetores de teste, sai nas 5 versoes: Web 0.3.0, Python 1.5.0, Java 7.6.0, C++ 1.5.0 e Rust 0.3.0.

- Conversor digital (SOSTAT): os blocos de 2 bits do SDRM Secao 21.4 estavam incompletos. O app so conhecia
  25000-25063, 36000-36063 e 36088-36095; o resto dos blocos dava "Entrada invalida". Agora valem os quatro
  blocos inteiros, nos dois sentidos: 20000-20255 <-> 4096-4599, 25000-25255 <-> 4608-5111,
  33000-33255 <-> 5120-5623 e 36000-36255 <-> 5632-6135. Pontos que existem no banco e davam erro:
  36086/5798, 36087/5799 (UTR509A e UTR618A), 25133/4869 e 25143/4887 (ECCANDE).
- Nenhum numero que a versao anterior ja dava mudou (conferido de -5 a 70000 nos dois sentidos, teste
  `non_regression_sweep_against_the_old_rule`); 888 entradas em cada sentido passaram de erro para numero.
- Nomes alinhados ao banco e ao SDRM: o antigo campo PTNO e o BITBYT; o antigo BitByte e o PNTNO.
- Textos iguais aos da versao Web 0.3.0: um campo "BITBYT (endereco IEC) ou PNTNO (ponto NM)", botoes
  "BITBYT → PNTNO" (tambem Enter), "PNTNO → BITBYT" e "Limpar", nota de uma linha "Regra do SDRM Secao 21, valida
  para as UTRs padrao." com as excecoes no "?" (ao passar o mouse), mensagens curtas ("Resultado", "Aviso",
  "Erro") e a tabela "Faixas aceitas pelo conversor" com os quatro blocos inteiros.
- PNTNO 7000-8192 continua dando 0, com o aviso "Faixa de pseudo ponto: BITBYT 0 nas UTRs padrao. SEMD1, SEMD3 e
  SEMD4 tem pontos reais aqui."
- Telas so com dados e rotulos: sairam as linhas de explicacao (formulas embaixo da calculadora, "qualquer campo
  recalcula os outros", legenda do grafico, dica dos cabos, explicacao dos tipos de canal); o detalhe fica no
  README. Nos grupos Laranja/Violeta dos cabos o "abrir/fechar" aparece ao passar o mouse.
- Ajuda > Guia NMR5: o guia comum aos 5 apps (pontos analogicos e digitais, do transdutor ao SCADA) numa janela
  propria, nao modal, com rolagem, figuras e tabelas; a janela principal continua usavel. Conteudo e figuras
  embutidos no exe (`assets/guia/`).
- Tabelas ocupam a largura da janela (padrao e maximizada): cada coluna tem pelo menos a largura do texto mais
  longo, sem quebrar valor nem cabecalho; o espaco que sobra e dividido entre as colunas.
- "eng" virou "ENG" (rotulos, cabecalho da tabela de 5 pontos e grafico), com "Unidades de Engenharia" ao passar o
  mouse.
- Nota das UTRs: "Obs.: UTR506 e UTR506-1 utilizam o protocolo IEC 60870-5-104 (TCP); os valores de Link mantidos
  sao os do enlace anterior."
- Janela do grafico com a fonte base do app (14 px).
- Janela principal 40 px mais alta (1060 x 760) para caber a tabela.
- `--bitbyt N` e `--pntno N` na linha de comando preenchem o campo e convertem (para capturas, sem digitar).
- Licenca: GPL v2 ou posterior (antes: BSD 2-Clause). O Sobre mostra a licenca; o zip, o instalador, o .deb e o .run
  levam o LICENSE.

## 0.2.0 - 2026-11-17

Debian amd64: o app agora e gerado e testado tambem no Linux.

- Debian 13 amd64: pacote `.deb` (comando `nmr5-rtu-bitbyte-rust`, atalho no menu e icone), executavel unico
  `.run` e `.zip`, gerados por `./build_debian_amd64.sh` ou, do Windows, por `build_debian_amd64_wsl.ps1` (WSL).
- Build Linux corrigido: o `Cargo.lock` fixa libc 0.2.189 e mio 1.2.4 (a libc 0.2.190+ nao compila com o gpui 0.2.2
  no Linux).
- Caminhos neutros tambem no binario Linux (sem pasta do usuario).
- Calculadora, BitByte e tabelas: sem mudanca de regra em relacao a 0.1.0.
- Windows 11 amd64: mesmos tres produtos (exe unico, zip, instalador), agora 0.2.0.

## 0.1.0 - 2026-11-17

Primeira versao: ferramenta do SCADA NMR5 em Rust com GPUI, com as mesmas regras das versoes Java 7.5.0,
Python 1.4.0, C++ 1.4.0 e Web 0.2.0.

- Calculadora analogica com o SCALE certo (valor de engenharia no INT16 32767): 4-20 mA 0..100 da BIAS -25,
  SCALE 100, como no banco e na planilha original.
- Faixa Unipolar ou Bipolar (-20..+20 mA, INT16 -32768..32767, como a planilha).
- Caminho inverso: BIAS e SCALE do banco dao minimo e maximo, so com transdutor 4-20, 0-20 ou Bipolar.
- Qualquer campo (engenharia, mA, INT16, HEX16) recalcula os outros sem apagar o que foi digitado.
- Tabela de 5 pontos e grafico da escala (Exibir > Grafico da escala).
- BitByte <-> PTNO e tabelas de UTRs, canais/protocolos e cabos.
- Titulo "NMR5 RTU BitByte 0.1.0 - Rust"; Ajuda > Sobre com links clicaveis do GitHub e GitLab.
- Windows 11 amd64: exe unico, zip e instalador.
