# Changelog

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
