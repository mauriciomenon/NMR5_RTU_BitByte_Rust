# Changelog

## 2.0.1 - 2026-12-25

Correcoes de calculo da calculadora de Pontos Analogicos, as mesmas nas cinco versoes (Java, Python, C++, Rust e Web).

- Corrigido: INT16 saia 1 a menos em alguns valores (0-20 mA, maximo 0,94, ENG 0,94: 32766 em vez de 32767).
- Corrigido: o app recusava numero que ele mesmo escrevia com expoente (`8e-05`, `1e+06`, `-1.38778e-17`): os campos
  saem com 10 algarismos, sem expoente, e a sobra de arredondamento vira 0. Tabela e grafico tambem sem expoente.
- Corrigido: "Dentro da escala" aparecia com BIAS ou SCALE invalido na tela: o erro fica, sem tabela nem grafico, ate a
  escala valer.
- Corrigido: editar o BIAS mudava o Valor de ENG maximo digitado (123456,7 virava 123457).
- Corrigido: valor invalido (ENG `abc`) deixava o ponto anterior no grafico e na legenda; a janela do grafico mostra
  agora a mesma mensagem da aba.
- Corrigido: INT16 6553 em 4-20 mA (a contagem de ENG no minimo) dizia "Fora da escala".
- Corrigido: a celula selecionada na tabela da calculadora apontava para outro ponto quando a linha "Atual" entrava ou
  saia.
- Corrigido: copiar um campo ou uma celula vazia apagava a area de transferencia.
- Corrigido: as janelas abriam maiores que uma tela pequena (1920x1080 com escala de 150%); agora cabem nela, e a aba
  Pontos Analogicos rola quando nao cabe.
- Linux e FreeBSD: os rotulos "Valor de ENG minimo" e "maximo" saiam em duas linhas com fontes mais largas.
- FreeBSD: o app fechava ao abrir por nao achar as fontes sem a variavel `FONTCONFIG_FILE`.
- Valores aceitos de -1000000000 a 1000000000; fora disso, "Valor de ENG máximo fora de -1000000000 a 1000000000.".
- CI no GitHub: formato, clippy e testes no Linux, checagem de publicacao e de segredos.

## 2.0.0 - 2026-12-25

- Teclado: Alt (apertado e solto sozinho) ou F10 destaca o menu Arquivo; setas, Enter ou Espaco e Esc andam, abrem e
  fecham, e um menu aberto pelo mouse tambem pega essas teclas; Tab e Shift+Tab entre os campos; Enter ou
  Espaco abre e fecha o grupo Laranja/Violeta da linha clicada; Sobre e o aviso do Linux fecham com Enter e Esc.
- Corrigido: Valor de ENG enorme (1e17 em 0..100) mostrava INT16 9223372036854775807; agora "Resultado fora da faixa
  numérica.".
- Corrigido: Valor de ENG maximo com mais de 300 algarismos fechava o app; agora a celula sem numero mostra "--".
- Linha separadora antes de "Gráfico da escala" (menu Exibir) e de "Copiar IP e porta" (clique direito), como nos apps
  Python, C++ e Java.
- Corrigido: janela do grafico maximizada deixava o grafico encostado a esquerda; agora fica no centro, sob o titulo.
- Corrigido: colar uma celula do Excel deixava o fim de linha no campo (a busca nao achava).
- Corrigido: escrita por IME (chines, japones) podia fechar o app ao copiar.
- Corrigido: Editar > Copiar pelo mouse nao copiava o campo de texto com o foco (o clique na barra tirava o foco).
- Menu do clique direito sempre inteiro dentro da janela, tambem perto da borda de baixo.
- Sobre com 600 px de largura: a linha "Versão ... - commit ... - data" cabe numa linha (sobram uns 40 px); o OK
  ganhou a borda dos outros botoes (2 px maior, como o Converter).
- Aviso do Linux: o campo do comando de instalacao e so leitura.
- Guia no navegador grava a copia web na pasta do app do usuario (`%LOCALAPPDATA%\NMR5\guia`,
  `~/.local/state/nmr5/guia`), nao mais num nome fixo da pasta temporaria.
- Larguras medidas pela fonte, sem estimativa por caractere: bloco de cor dos cabos, coluna das equacoes (os "="
  ficam logo depois de "PNTNO") e rotulos "INT16"/"mA" do grafico.
- Menu do Linux e pacote .deb com o texto do Sobre: "Conversão BITBYTE/PNTNO, calculadora analógica, UTRs e cabos do
  SCADA NMR5.".
- O build oficial roda todos os testes.
- Temas como nos apps Python, Java e C++: Configuracoes > Tema com Gruvbox, Escuro, Claro, Cinza, Azul, Dracula e
  Rust (o visual da 1.0.0, tema de uma primeira execucao); quadradinho a direita das abas troca o tema. A escolha
  volta na proxima execucao.
- Busca na aba Localizacao das UTRs, no mesmo lugar e formato do app Python: "Buscar na tabela" (com "×" para
  limpar), "Filtro ativo" e "Ir". Filtra por qualquer coluna sem diferenciar maiusculas nem acentos; "Ir" (ou
  Enter) marca as celulas encontradas so pela cor do texto, sem fundo.
- Clique direito no campo de busca: `Copiar valor`, como nos outros campos.
- Corrigido: Ctrl+C copiava a celula selecionada de outra aba; agora so a da aba na tela.
- Corrigido: a linha "Atual" mostra INT16 e HEX16 do valor calculado (`0x1999`), nao o texto digitado.
- Corrigido: duplo clique num grupo de cabos (Laranja/Violeta) abria e fechava de novo.
- O app so fecha em evento critico (falha da janela principal, invariante quebrada): uma janela Sobre, Grafico,
  Guia ou aviso que nao abre vai para o log e o app segue.
- Copiar linhas e tabelas usa o fim de linha do sistema (Windows CRLF; Linux e macOS LF, antes CRLF), como o app
  Python.
- Corrigido: uma faixa perto do limite numerico ainda desenhava tabela e grafico com BIAS infinito; agora so a
  mensagem "Resultado fora da faixa numerica.".
- Cursor e selecao de texto dos campos nas cores do tema (o azul fixo quase sumia nos temas escuros).
- Cinza: texto escuro na celula selecionada (branco nao se lia). Selecionar tudo tira as marcas do `Ir`.
- Links legiveis (Sobre, aviso do Linux): Azul #5fa8ff e Cinza #2d4a63 (tambem o quadradinho do tema).
- Gruvbox: celula selecionada com fundo #504945 (amarelo legivel, 5,2:1; era 3,8:1).
- Corrigido: valor enorme (perto de 1e308) em Valor de ENG maximo ou em BIAS fechava o app; agora mostra "Resultado
  fora da faixa numerica.".
- Icone novo ("SCADA" sobre "NMR5"; em 16-24 px so "NMR5") no exe, no instalador e no menu do Linux.
- Duplo clique numa celula copia o valor, como no app Python.
- Clique no cabecalho ordena as tabelas de UTRs, canais e cabos, como no app Python: numeros pelo valor (`127,6`),
  depois texto sem diferenciar maiusculas; novo clique no mesmo cabecalho inverte, com a seta do sentido ao lado do
  titulo. Um grupo de cabos aberto fica com seus 9 condutores logo abaixo.
- Arquivo > Limpar filtros/calculos.
- Legenda da tabela de Pontos Analogicos: "Legenda: Valor de ENG → Valor de Engenharia".
- Guia NMR5, README e notas sem o nome nem a data da copia do banco.

## 1.0.0 - 2026-11-20

- Copiar em tudo: menu Editar (Copiar Ctrl+C, Copiar tabela Ctrl+Shift+C em TSV que cola no Excel, Selecionar tudo
  Ctrl+A); clique seleciona a celula; clique direito em celulas (Copiar valor / linha / tabela), cabecalhos
  (Copiar cabecalho / tabela) e campos (Copiar valor). Duplo clique num campo seleciona o texto.
- Menus Arquivo / Editar / Exibir / Ajuda com atalhos (Ctrl+1..5 abas, Ctrl+G grafico, F1 guia, Ctrl+Q sair).
- Textos da tela com acentos ("Conversão", "Referência", "Localização", "Gráfico", mensagens de erro etc.).
- Abas "Pontos Analógicos" (era Calculadora analogica) e "Pontos Digitais" (era Conversor BITBYT/PNTNO).
- Pontos Digitais: BITBYTE na tela; uma linha por sentido com Converter (azul, como na 0.4.0) e resultado
  selecionavel, com borda de resultado (duas vezes mais grossa); sem Limpar. Secao "Conversão"; a tabela "Faixas
  definidas", na largura da janela, fica a meia distancia entre o conversor e o bloco "Referência", que vai para o
  fim da aba. Colunas Tipo, S_F (S com F subscrito: inicio da faixa BITBYTE, so onde ha d), BITBYTE, PNTNO e
  "Equação"; tabela em 13 px, numeros sem ponto nos milhares; uma equacao por linha, "=" alinhados, d em italico:
  PNTNO = 4096 + 16·(d div 8) + (d mod 8). Legenda numa linha: "Legenda: d = BITBYTE − S_F  (Exemplo: no
  4WAY sem timestamp S_F é 20000)" e, uns 5 tabs depois, "div e mod: quociente e resto da divisão inteira." Pseudo
  ponto: "PNTNO → BITBYTE é 0". Referência em 12 px: "Atenção: cálculo não aplicável para SEMD1, SEMD3, SEMD4,
  CAG60, UTRCLP, pseudo (UTR), CD-01 (4WAY), ECCANDE e 765kV." e embaixo "SDRM Seção 21 (ABB/Hitachi) e database
  SCADA NMR5."
- Todas as tabelas: linhas mais fortes e mais espaco antes e depois do texto de cada celula. Colunas espacadas pelo
  centro (larguras iguais; a coluna cujo texto precisa de mais fica com o que precisa) e numeros centralizados;
  UTRs, canais e cabos todas centralizadas.
- Janela maximizada: o conteudo para em 1240 px de largura, centralizado, e a aba Pontos Digitais para de crescer na
  altura em 680 px (sem vazios no meio da tela).
- Localizacao das UTRs: SOM com 3 digitos em cada numero, como no SSA (A01R01 → A001R001); "Casa de Força".
- Cabos: quadradinho de cor em tom sobrio a esquerda de cada nome de cor (Cor, P&B, Cor Anilha), como na versao Web,
  com os quadradinhos alinhados na vertical (bloco do nome mais longo, centralizado na coluna); "Cor an." virou "Cor
  Anilha"; uma linha vazia de nota entre a tabela e a borda da janela (tambem em Localizacao das UTRs).
- Canais e Protocolos (titulo da aba): notas "Fonte: database SCADA NMR5 de 2026-07-14 (...)" e "Obs: UTR-506 e`n  UTR-506-1 utilizam o protocolo IEC 60870-5-104 atualmente.", com * no nome das duas na tabela; IP e Porta sairam das colunas; viram dica na linha da UTR506 e UTR506-1 e "Copiar IP e porta".
- Cabos: marcas ▸/▾ no numero do par; linhas de grupo e condutores abertos com o visual das linhas comuns.
- Pontos Analógicos: campos mais estreitos e um grafico pequeno a direita deles, que acompanha o calculo; o botao
  Gráfico continua na linha do transdutor e abre o grande. Escala e Valor mais proximos entre si (16 px) que dos
  outros blocos (24 px). Rotulos "Valor de ENG mínimo", "Valor de ENG máximo" e "Valor de ENG"; BIAS e SCALE com
  borda de resultado. "Dentro da escala" em verde escuro, "Fora da escala (4-20 mA Unipolar)" em vermelho escuro; erros curtos, sem tom de instrucao ("Valor de ENG inválido.", "INT16 fora de -32768 a 32767.", "Mínimo igual ao máximo.", "BIAS igual a SCALE."). "Tabela de 5
  pontos" virou "Tabela", com a coluna Ponto (0% a 100%), a linha "Atual" com o valor calculado, colunas "Valor de
  ENG" e "SCADA", no maximo 4 casas decimais, e a legenda "Legenda: valor de ENG: Valor de Engenharia" /
  "SCADA: SCADA (INT16 → ENG)".
- Pontos Analógicos: linha "Atual" da tabela em negrito; logo abaixo do grafico pequeno, centralizada no grafico e em
  negrito, "BIAS: -25   SCALE: 100   (16383, 37.4981)" (ponto calculado, no formato dos campos).
- Notas numa linha: "Fonte: ..." a esquerda e "Obs. ..." / "Atenção: ..." a direita, em Canais e Protocolos (sem a
  data da base) e na Referencia de Pontos Digitais ("Fonte: SDRM Seção 21 (ABB/Hitachi) e database SCADA NMR5.").
- Sobre: "Versão 1.0.0 - commit <hash completo> - <data>" (antes "build N (data)").
- Grafico (pequeno e grande): moldura fina em volta da area, zero tracejado e, do valor atual, um pontilhado vermelho
  fino de cada eixo ate o ponto; o ponto atual fica na frente quando cai sobre um dos 5 pontos. Janela do grafico:
  titulo centralizado "Pontos Analógicos: BIAS, SCALE e Valores de Engenharia"; linha "Faixa: ...  mín: ... máx: ...  BIAS: ...
  SCALE: ..." em tres grupos; embaixo "Valor Calculado: INT16 ... HEX16 ... SCADA ..." com os valores em vermelho; 4 casas
  decimais; o grafico sempre acompanha a aba.
- Todas as abas: espaco entre a barra de abas e o primeiro conteudo. Textos embaixo das tabelas, legendas e mensagens
  do conversor em 12 px, como a Referencia.
- Pontos Digitais: sairam as mensagens informativas (faixa analogica, bloco 2WAY, pseudo ponto); fica so o erro
  "Entrada inválida.", a direita do resultado, numa caixa de altura fixa; a tela nao se mexe quando ele aparece.
- Grafico: o ponto vermelho nunca sai da area do grafico (INT16 negativo no Unipolar alarga o eixo; o desenho e
  recortado na area); rotulos dos eixos proximos demais sao omitidos (os das pontas ficam). Na janela: linha da Faixa
  logo abaixo do grafico, valores calculados em vermelho e negrito, e o ponto vermelho se arrasta com o mouse ao longo
  da reta (pega a 14 px dele), contagem a contagem, atualizando a aba e os campos.
- Guia NMR5: figuras e tabelas cabem na largura da janela (a linha "4-20 mA a partir de 0 ..." passava da borda
  direita; agora o texto quebra dentro da celula), mais espaco em volta das caixas, botao "Abrir no navegador"
  (Ajuda > Guia no navegador) com a versao web, de texto selecionavel. Tabelas com fonte menor, titulo em
  destaque e celulas marcadas so com o texto colorido (sem fundo, sem negrito). Tabela de blocos: "Bloco
  (BITBYTE)", tipos abreviados (ST/CT, com legenda), coluna "Seguem a Secao 21", situacao com maiuscula
  ("Utilizado", "Definido, nao utilizado") e nota sobre a formula estendida do GTW-L50; "usar" virou "utilizar".
  Guia com acentos; tabela "Blocos digitais nas UTRs IEC 60870-5-101 - Pontos do db NMR5", coluna "Pontos
  conformes" e legenda curta; saiu o quadro do erro antigo do SCALE e a tabela de casos; a figura virou explicacao
  de que SCALE e o valor no fundo de escala, nao a amplitude.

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
