# Changelog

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
