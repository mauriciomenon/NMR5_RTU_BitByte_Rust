# Changelog

## 0.3.0 - 2026-11-17

Correcao do conversor de pontos digitais (SOSTAT), aba BitByte <-> PTNO. A mesma correcao, com os mesmos textos e
vetores de teste, sai nas 5 versoes: Web 0.3.0, Python 1.5.0, Java 7.6.0, C++ 1.5.0 e Rust 0.3.0.

- Erro corrigido: o conversor so conhecia parte dos blocos de 2 bits (4WAY e LATCH) da Secao 21 do SDRM e
  respondia "erro" para enderecos validos que existem no banco: 36086 <-> 5798 e 36087 <-> 5799 (UTR509A e
  UTR618A), 25133 <-> 4869 e 25143 <-> 4887 (ECCANDE), entre outros. Agora os quatro blocos estao inteiros, nos dois
  sentidos:
  - 4WAY sem timestamp: PTNO 20000-20255 <-> BitByte 4096-4599 (antes: nada)
  - 4WAY com timestamp: PTNO 25000-25255 <-> BitByte 4608-5111 (antes: so 25000-25063)
  - LATCH sem timestamp: PTNO 33000-33255 <-> BitByte 5120-5623 (antes: nada)
  - LATCH com timestamp: PTNO 36000-36255 <-> BitByte 5632-6135 (antes: so 36000-36063 e 36088-36095)
- Nenhuma resposta que ja era numero mudou: 888 entradas em cada sentido passaram de "erro" para numero (teste de
  varredura de -5 a 70000 contra a regra da 0.2.0).
- BitByte 7000-8192 continua dando 0, com aviso novo: "Faixa de pseudo ponto (7000-8192): nas UTRs padrao nao ha
  endereco IEC (BITBYT = 0). SEMD1, SEMD3 e SEMD4 tem pontos reais nesta faixa: consultar o banco."
- Nota fixa na aba dizendo para quais UTRs a regra vale: "Regra da Secao 21 do SDRM (IEC-870-5 nao balanceado).
  Vale para as UTRs padrao. Nao vale para SEMD1, SEMD3, SEMD4, CAG60 e UTRCLP (numeracao propria: consultar o
  banco), nem para UTRs pseudo (CCR*, UTRRTC*, UTRDTS*, UTRCMD, UTRDUP, UTRIDB, UTRIBCAL, AGC*, STAUTR: BITBYT =
  0). Nas UTRs CD01, ECCANDE (em parte), 765kV-P e 765kV-A os pontos 4WAY usam PNTNO = 4096 + 2 x (BITBYT -
  25000)."
- Rotulos com o nome da coluna do banco: "PTNO (endereco IEC = BITBYT no banco)" e "BitByte (ponto NM = PNTNO no
  banco)". Os campos e os numeros nao mudaram. O resultado agora mostra o sentido ("PTNO 36086 -> BitByte 5798").
- BitByte 0-2047: o aviso passa a ser "2WAY sem timestamp (Secao 21)" (saiu "verificar se e analogico"). Com/sem
  timestamp vem so do bloco do endereco; o tipo de SOE real esta no banco (SOETYP).
- Tabela das faixas na propria aba (os 6 blocos e a faixa de pseudo ponto).
- Janela principal 40 px mais alta (1060 x 760) para caber a tabela e a nota.
- `--ptno N` e `--bitbyte N` na linha de comando preenchem o campo e convertem (para capturas, sem digitar).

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
