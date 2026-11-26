NMR5 RTU BitByte (Rust) - BUILD, PRODUTOS E LIMPEZA
====================================================
Guia pratico de build. O README.md descreve o app; este arquivo diz onde clicar e onde fica cada coisa.
Versao: Cargo.toml, campo version (fonte unica). Interface: GPUI (crate gpui do editor Zed).
Nomes: todo produto comeca com nmr5-rtu-bitbyte-rust; a janela se chama "NMR5 RTU BitByte <versao> - Rust".


1. REGRAS
---------
- Um comando por sistema e arquitetura. Ele faz tudo: confere ferramentas, roda os testes, compila em release,
  confere que o binario nao tem dado pessoal e so no fim troca dist\<os>\<arch>\. Se algo falhar, os produtos
  anteriores ficam intactos em dist\.
- Commite antes. Com alteracao nao commitada o comando para (codigo 2) e mostra os arquivos. Ele imprime
  "Source: <tag>-<n>-g<commit>" (ou o commit); o commit completo e a data UTC vao para o exe e Ajuda > Sobre
  mostra "Versão 2.0.0 - commit <hash completo> - AAAA-MM-DD". Fora do comando oficial (cargo run) o Sobre diz
  "Versão 2.0.0 - dev".
- Caminhos neutros: o comando passa --remap-path-prefix (pasta do usuario, ~/.cargo, ~/.rustup e a pasta do
  repo) e, no Windows, /PDBALTPATH:%_PDB% ao linker; o binario nao guarda C:\Users\<usuario> nem
  /home/<usuario>, e o comando falha (codigo 1) se achar um desses caminhos nele.
- Sem build cruzado: cada pacote e gerado no proprio sistema/arquitetura.
- Codigos de saida: 0 ok, 1 falha de build/teste/varredura, 2 maquina/pasta errada ou arvore suja,
  3 ferramenta faltando (o comando imprime a linha "sudo apt install ..." no Debian).


2. "MAKE" - BUILD COMPLETO (rodar na raiz do repo, PowerShell 7)
-----------------------------------------------------------------
  Windows 11 amd64   pwsh -NoProfile -File .\build_w11_amd64.ps1   -> dist\w11\amd64\

  Debian 13 amd64    ./build_debian_amd64.sh                       -> dist/debian/amd64/
  Debian 13 amd64 a partir do Windows (WSL), um comando:
                     pwsh -NoProfile -File .\build_debian_amd64_wsl.ps1   -> dist\debian\amd64\
                     (clone em ~/src/<repo> no disco do Linux, mesmo commit, build la, copia de volta
                      conferindo o sha256 de cada arquivo; o target/ do clone e reaproveitado)
  macOS arm64        ./build_macos_arm64.sh                        -> dist/macos/arm64/   (NAO TESTADO)

  O primeiro build compila o GPUI e as dependencias (uns 4 a 9 minutos); os seguintes reaproveitam
  target\<os>-<arch>\ e levam segundos.

  Estado em 2026-11-17:
  - Windows 11 amd64: rodado de ponta a ponta.
  - Debian 13 amd64: rodado de ponta a ponta no Debian 13 do WSL (rustc 1.96.0), pelos dois comandos acima; o
    .run foi aberto no WSLg (X11, Vulkan por software llvmpipe) e a calculadora conferida
    (docs/capturas/debian_calculadora_4-20_0-100.png). Num Xvfb puro a janela abre mas a captura sai preta (causa nao
    investigada); use uma sessao grafica de verdade ou o WSLg.
  - macOS arm64: build_macos_arm64.sh esta ESCRITO MAS NUNCA FOI RODADO (sem Mac aqui). Foi so revisado: usa o
    mesmo scripts/build_unix.sh (testes, build release, varredura) e gera um .tar.gz com o binario, README.md e
    LICENSE; nao gera .app nem .dmg. Trate como rascunho ate alguem rodar num Mac.
  Debian pelo WSL: SEMPRE num clone no disco do Linux (ex.: ~/src/NMR5_RTU_BitByte_Rust). Na pasta do Windows
  (/mnt/c/..., ou ~/git, que e um link para ela) use o build_debian_amd64_wsl.ps1; em /mnt/c o .sh recusa
  (codigo 2).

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
  Debian: Rust 1.88+ por rustup (o do apt, 1.85, e antigo; build de referencia: 1.96.0) e
            sudo apt install build-essential pkg-config libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev \
                             libfontconfig-dev libvulkan1 dpkg-dev zip
          O script nao instala nada: confere e imprime a linha com o que faltar (codigo 3). libxkbcommon-x11-dev
          traz libxcb-xkb-dev; dpkg-dev e zip sao para o .deb e o .zip.
          Para rodar o app: libvulkan1 e um driver Vulkan (mesa-vulkan-drivers serve, inclusive por software).
          Cargo.lock fixa libc 0.2.189 e mio 1.2.4: a libc 0.2.190+ tirou ENOATTR no Linux e o xattr 0.2.3
          (gpui -> zed-async-tar) nao compila com ela. Nao rode "cargo update" sem refazer o build Debian.
  macOS:  Rust 1.88+ por rustup e Xcode completo (o GPUI compila shaders Metal com xcrun metal). Nao testado.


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

Debian - dist/debian/amd64/
  <p>-debian-amd64.deb   PACOTE nmr5-rtu-bitbyte-rust: sudo apt install ./<arquivo>.deb
                      instala o comando /usr/bin/nmr5-rtu-bitbyte-rust, o atalho de menu
                      /usr/share/applications/nmr5-rtu-bitbyte-rust.desktop, o icone
                      /usr/share/pixmaps/nmr5-rtu-bitbyte-rust.png e README.md, LICENSE e copyright em
                      /usr/share/doc/nmr5-rtu-bitbyte-rust/. Dependencias calculadas pelo dpkg-shlibdeps
                      (libc6, libgcc-s1, libxcb1, libxkbcommon0, libxkbcommon-x11-0) mais libvulkan1.
  <p>-debian-amd64.run   EXECUTAVEL unico: chmod +x e rodar. Extrai para
                      ~/.cache/nmr5_rtu/nmr5-rtu-bitbyte-rust-<versao>-<hash>/ (confere essa pasta a cada
                      execucao pelo manifesto .nmr5-manifest; extracoes antigas deste app sao apagadas quando
                      nao estao abertas). Mesmo esquema da versao C++ (scripts/run_header.sh).
  <p>-debian-amd64.zip   pasta <p>-debian-amd64/ com o binario nmr5-rtu-bitbyte-rust, README.md e LICENSE.
  SHA256SUMS.txt      sha256 dos tres arquivos acima.
  O binario nao leva bibliotecas junto: usa as do sistema (X11/Wayland, xkbcommon, Vulkan).

macOS (nao testado) - dist/macos/arm64/
  <p>-macos-arm64.tar.gz   pasta <p>-macos-arm64/ com o binario <p>-macos-arm64, README.md e LICENSE.
  SHA256SUMS.txt

Intermediarios: target\<os>-<arch>\ (cargo) e dist\.stage\ (montagem, apagada no fim).


5. DESENVOLVIMENTO
------------------
  cargo test --release           todos os testes (logica da lib e funcoes puras do binario; nao abre janela)
  cargo run --release            abre o app ("build dev" no Sobre)
  cargo run --release -- --tab 3 abre na aba 3 (0 calculadora, 1 conversor, 2 UTRs, 3 canais, 4 cabos)
  cargo run --release -- --tab 1 --bitbyt 36086   conversor ja com BITBYT 36086 -> PNTNO (--pntno N: o inverso)
  cargo run --release -- --about abre ja com Ajuda > Sobre (usado nas capturas automaticas)
  cargo run --release -- --chart abre ja com Exibir > Grafico da escala
  cargo run --release -- --guide abre ja com Ajuda > Guia NMR5

Pastas: src\ (codigo; logica sem GPUI em analog.rs, bitbyte.rs, data.rs), data\ (tabelas CSV, as mesmas da
versao Python), assets\ (icone; assets\linux\ = atalho de menu e icone do .deb), docs\ (notas tecnicas e
capturas), scripts\ (build_unix.sh = build Linux/macOS, run_header.sh = cabecalho do .run, installer.nsi), dist\
(produtos, fora do git).
