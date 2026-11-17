#Requires -Version 7
<#
Build oficial Windows 11 amd64: testes + exe release unico + zip em dist\w11\amd64\.
Codigos de saida: 0 ok, 1 falha de build/teste/varredura, 2 arvore suja, 3 ferramenta faltando.
#>
param()
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

function Fail([int]$Code, [string]$Message) {
    Write-Host "ERRO: $Message" -ForegroundColor Red
    exit $Code
}

# 1. Tools
foreach ($tool in "git", "cargo", "rustc") {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        Fail 3 "$tool nao encontrado. Instale o Rust com rustup (https://rustup.rs) e o Git."
    }
}
# GPUI compiles its HLSL shaders with fxc.exe (Windows SDK) in release builds.
$fxc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\fxc.exe" -ErrorAction SilentlyContinue |
    Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $fxc) {
    Fail 3 "fxc.exe nao encontrado. Instale o Windows SDK (Visual Studio Installer > Windows 11 SDK)."
}
$env:GPUI_FXC_PATH = $fxc.FullName

# 2. Clean tree: the exe must come from a commit.
$dirty = git status --porcelain
if ($dirty) {
    Write-Host ($dirty -join "`n")
    Fail 2 "arvore com alteracoes nao commitadas; commite antes do build."
}
$source = git describe --tags --always --long 2>$null
if (-not $source) { $source = git rev-parse --short HEAD }
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$rustc = ((rustc --version) -split " ")[1]
$env:NMR5_BUILD_NUMBER = (git rev-list --count HEAD).Trim()
$env:NMR5_BUILD_DATE = (Get-Date).ToUniversalTime().ToString("yyyy-MM-dd")
$env:NMR5_RUSTC_VERSION = $rustc
Write-Host "Source: $source  versao $version  build $env:NMR5_BUILD_NUMBER ($env:NMR5_BUILD_DATE)  rustc $rustc"
Write-Host "fxc: $($fxc.FullName)"

# 3. Neutral paths in the exe: remap the source, cargo and rustup folders; PDB path without folder.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME ".cargo" }
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $HOME ".rustup" }
$flags = @(
    "--remap-path-prefix=$HOME=~",
    "--remap-path-prefix=$cargoHome=cargo",
    "--remap-path-prefix=$rustupHome=rustup",
    "--remap-path-prefix=$PSScriptRoot=nmr5-rtu-bitbyte-rust",
    "-Clink-arg=/PDBALTPATH:%_PDB%"
)
# Encoded form: folders with spaces stay one argument.
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
$env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot "target\w11-amd64"

# 4. Tests and build
cargo test --release --lib
if ($LASTEXITCODE -ne 0) { Fail 1 "testes falharam" }
cargo build --release --locked
if ($LASTEXITCODE -ne 0) { Fail 1 "cargo build falhou" }
$built = Join-Path $env:CARGO_TARGET_DIR "release\nmr5-rtu-bitbyte-rust.exe"

# 5. Personal data gate: no user folder or user name in the exe (ASCII and UTF-16).
$bytes = [System.IO.File]::ReadAllBytes($built)
$text = [System.Text.Encoding]::ASCII.GetString($bytes) + [System.Text.Encoding]::Unicode.GetString($bytes)
foreach ($needle in @($HOME, $HOME.Replace("\", "/"), $HOME.Replace("\", "\\"), "\$env:USERNAME\", "/$env:USERNAME/")) {
    if ($text.IndexOf($needle, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        Fail 1 "o exe contem '$needle' (dado pessoal)"
    }
}
Write-Host "Varredura: 0 caminhos de usuario no exe"

# 6. Products: swap dist\w11\amd64 only at the end.
$name = "nmr5-rtu-bitbyte-rust-$version-w11-amd64"
$stage = Join-Path $PSScriptRoot "dist\.stage"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
$appDir = New-Item -ItemType Directory -Force (Join-Path $stage $name)
Copy-Item $built (Join-Path $appDir "$name.exe")
Copy-Item README.md, LICENSE $appDir
Copy-Item $built (Join-Path $stage "$name.exe")
Compress-Archive -Path $appDir -DestinationPath (Join-Path $stage "$name.zip")
Remove-Item -Recurse -Force $appDir
$out = Join-Path $PSScriptRoot "dist\w11\amd64"
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null
Move-Item $stage $out
Get-ChildItem $out | ForEach-Object {
    "{0}  {1,12:N0}  {2}" -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Length, $_.FullName
}
Write-Host "Source: $source"
exit 0
