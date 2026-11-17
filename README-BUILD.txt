NMR5 RTU BitByte (Rust) - BUILD, PRODUTOS E LIMPEZA
====================================================
Guia pratico de build. O README.md descreve o app; este arquivo diz onde clicar e onde fica cada coisa.
Versao: Cargo.toml, campo version (fonte unica). Interface: GPUI (crate gpui do editor Zed).
Nomes: todo produto comeca com nmr5-rtu-bitbyte-rust; a janela se chama "NMR5 RTU BitByte <versao> - Rust".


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

  Debian 13 amd64    ./build_debian_amd64.sh                       -> dist/debian/amd64/
  macOS arm64        ./build_macos_arm64.sh                        -> dist/macos/arm64/

  O primeiro build compila o GPUI e as dependencias (uns 7 a 9 minutos); os seguintes reaproveitam
  target\<os>-<arch>\ e levam segundos.

  Estado em 2026-11-16: Windows amd64 rodado de ponta a ponta. Debian amd64: no WSL Debian 13 desta maquina o
  script parou na conferencia de ferramentas (rustc 1.85.1 do apt; o gpui 0.2.2 pede 1.88+; e falta
  libxkbcommon-x11-dev, que precisa de sudo); o build Linux em si ainda nao foi rodado. macOS arm64: escrito,
  nao rodado (sem Mac aqui). Os dois fazem o mesmo que o do Windows (scripts/build_unix.sh) e geram um .tar.gz
  com o binario, README.md e LICENSE.
  Debian pelo WSL: SEMPRE num clone no disco do Linux (ex.: ~/src/NMR5_RTU_BitByte_Rust); em /mnt/c o script
  recusa (codigo 2).

Requisitos (versoes usadas no build de referencia, 2026-11-16):
  - Rust 1.99.1 estavel, alvo x86_64-pc-windows-msvc (rustup: https://rustup.rs). Mudou a versao? O Sobre
    mostra a do build; atualize esta linha.
  - Visual Studio 2026 (versao 18) com "Desenvolvimento para desktop com C++" (MSVC 14.5x, link.exe, rc.exe).
  - Windows SDK 10.0.26100 ou mais novo: fxc.exe (compilador de shader HLSL que o GPUI usa no build release).
    O comando usa o fxc.exe mais novo de C:\Program Files (x86)\Windows Kits\10\bin\<versao>\x64\.
  - Git e PowerShell 7.
  - NSIS 3.12 (instalador): o comando baixa o zip oficial para .tools\nsis-3.12\ e confere o SHA-256
    (56581f90...2c4f, o mesmo das versoes Python e C++). Para trocar a versao, edite as tres linhas $nsis* no
    inicio de build_w11_amd64.ps1.
  - gpui 0.2.2 (crates.io, 2025-10-22): fixado em Cargo.toml (gpui = "=0.2.2") e Cargo.lock; ao trocar,
    atualize tambem GPUI_VERSION em src\lib.rs (um teste confere).
  Debian: Rust 1.88+ por rustup e: sudo apt install build-essential pkg-config libxkbcommon-x11-dev
          libwayland-dev libx11-xcb-dev libfontconfig-dev libvulkan1 (o script imprime o que faltar).
  macOS:  Rust 1.88+ por rustup e Xcode completo (o GPUI compila shaders Metal com xcrun metal).


3. "MAKE CLEAN" - LIMPAR
------------------------
  .\clean.ps1          apaga target\ (todo o build do cargo) e dist\.stage\
  .\clean.ps1 -Dist    idem e tambem dist\ (todos os produtos)
  .tools\ (NSIS baixado) nunca e apagado; apague a mao para forcar novo download.


4. ONDE FICA CADA PRODUTO
-------------------------
<p> = nmr5-rtu-bitbyte-rust-<versao>

Windows - dist\w11\amd64\
  <p>-w11-amd64.exe   EXECUTAVEL unico (release, sem console): duplo clique, sem instalar, nao cria pastas.
  <p>-w11-amd64.zip   pasta <p>-w11-amd64\ com o mesmo exe, README.md e LICENSE.
  <p>-w11-amd64-installer.exe   INSTALADOR (NSIS, pede administrador): instala em
                      C:\Program Files\NMR5 RTU BitByte (Rust)\ (exe, README.md, LICENSE, uninstall.exe), cria
                      "NMR5 RTU BitByte (Rust)" no menu Iniciar; desinstalar por Configuracoes > Apps. Uma versao
                      anterior e atualizada no mesmo lugar (feche o app antes).
  SHA256SUMS.txt      sha256 dos tres arquivos acima.

Debian / macOS - dist/debian/amd64/, dist/macos/arm64/
  <p>-<os>-<arch>.tar.gz   pasta <p>-<os>-<arch>/ com o binario <p>-<os>-<arch>, README.md e LICENSE.

Intermediarios: target\<os>-<arch>\ (cargo) e dist\.stage\ (montagem, apagada no fim).


5. DESENVOLVIMENTO
------------------
  cargo test --release --lib     testes da logica (sem GPUI na logica; nao abre janela)
  cargo run --release            abre o app ("build dev" no Sobre)
  cargo run --release -- --tab 3 abre na aba 3 (0 calculadora, 1 BitByte, 2 UTRs, 3 canais, 4 cabos)
  cargo run --release -- --about abre ja com Ajuda > Sobre (usado nas capturas automaticas)
  cargo run --release -- --chart abre ja com Exibir > Grafico da escala

Pastas: src\ (codigo; logica sem GPUI em analog.rs, bitbyte.rs, data.rs), data\ (tabelas CSV, as mesmas da
versao Python), assets\ (icone), docs\ (notas tecnicas e capturas), scripts\ (build Linux/macOS), dist\
(produtos, fora do git).
