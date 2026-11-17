NMR5 RTU BitByte (Rust) - BUILD, PRODUTOS E LIMPEZA
====================================================
Guia pratico de build. O README.md descreve o app; este arquivo diz onde clicar e onde fica cada coisa.
Versao: Cargo.toml, campo version (fonte unica). Interface: GPUI (crate gpui do editor Zed).
Nomes: todo produto comeca com nmr5-rtu-bitbyte-rust; a janela se chama "NMR5 RTU BitByte <versao> - Rust + GPUI".


1. REGRAS
---------
- Um comando por sistema e arquitetura. Ele faz tudo: confere ferramentas, roda os testes, compila em release,
  confere que o exe nao tem dado pessoal e so no fim troca dist\w11\amd64\. Se algo falhar, os produtos
  anteriores ficam intactos em dist\.
- Commite antes. Com alteracao nao commitada o comando para (codigo 2) e mostra os arquivos. Ele imprime
  "Source: <tag>-<n>-g<commit>" (ou o commit) e "build N (AAAA-MM-DD)": N = git rev-list --count HEAD e a
  data UTC, gravados no exe e mostrados em Ajuda > Sobre. Fora do comando oficial (cargo run) o Sobre diz
  "build dev".
- Caminhos neutros: o comando passa --remap-path-prefix (pasta do usuario, ~/.cargo, ~/.rustup e a pasta do
  repo) e /PDBALTPATH:%_PDB% ao linker; o exe nao guarda C:\Users\<usuario>.
- Codigos de saida: 0 ok, 1 falha de build/teste/varredura, 2 arvore suja, 3 ferramenta faltando.


2. "MAKE" - BUILD COMPLETO (rodar na raiz do repo, PowerShell 7)
-----------------------------------------------------------------
  Windows 11 amd64   pwsh -NoProfile -File .\build_w11_amd64.ps1   -> dist\w11\amd64\

  O primeiro build compila o GPUI e as dependencias (uns 7 minutos); os seguintes reaproveitam
  target\w11-amd64\ e levam segundos.

Requisitos (versoes usadas no build de referencia, 2026-11-16):
  - Rust 1.99.1 estavel, alvo x86_64-pc-windows-msvc (rustup: https://rustup.rs). Mudou a versao? O Sobre
    mostra a do build; atualize esta linha.
  - Visual Studio 2026 (versao 18) com "Desenvolvimento para desktop com C++" (MSVC 14.5x, link.exe, rc.exe).
  - Windows SDK 10.0.26100 ou mais novo: fxc.exe (compilador de shader HLSL que o GPUI usa no build release).
    O comando usa o fxc.exe mais novo de C:\Program Files (x86)\Windows Kits\10\bin\<versao>\x64\.
  - Git e PowerShell 7.
  - gpui 0.2.2 (crates.io, 2025-10-22): fixado em Cargo.toml (gpui = "=0.2.2") e Cargo.lock; ao trocar,
    atualize tambem GPUI_VERSION em src\lib.rs (um teste confere).


3. "MAKE CLEAN" - LIMPAR
------------------------
  .\clean.ps1          apaga target\ (todo o build do cargo) e dist\.stage\
  .\clean.ps1 -Dist    idem e tambem dist\ (todos os produtos)


4. ONDE FICA CADA PRODUTO
-------------------------
<p> = nmr5-rtu-bitbyte-rust-<versao>

Windows - dist\w11\amd64\
  <p>-w11-amd64.exe   EXECUTAVEL unico (release, sem console): duplo clique, sem instalar, nao cria pastas.
  <p>-w11-amd64.zip   pasta <p>-w11-amd64\ com o mesmo exe, README.md e LICENSE.

Intermediarios: target\w11-amd64\ (cargo) e dist\.stage\ (montagem, apagada no fim).


5. DESENVOLVIMENTO
------------------
  cargo test --release --lib     testes da logica (sem GPUI na logica; nao abre janela)
  cargo run --release            abre o app ("build dev" no Sobre)
  cargo run --release -- --tab 3 abre na aba 3 (0 calculadora, 1 BitByte, 2 UTRs, 3 canais, 4 cabos)
  cargo run --release -- --about abre ja com Ajuda > Sobre (usado nas capturas automaticas)
