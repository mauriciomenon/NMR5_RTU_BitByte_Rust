#Requires -Version 7
<#
Build oficial Windows 11 amd64: testes + exe release unico + zip + instalador + SHA256SUMS.txt em dist\w11\amd64\.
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

# NSIS for the installer: pinned official zip in .tools\, SHA-256 checked (same asset as the Python/C++ repos).
$nsisVersion = "3.12"
$nsisUrl = "https://downloads.sourceforge.net/project/nsis/NSIS%203/3.12/nsis-3.12.zip"
$nsisSha256 = "56581f90db321581c5381193d796fffcf2d24b2f8fed2160a6c6a3baa67f2c4f"
$nsisDir = Join-Path $PSScriptRoot ".tools\nsis-$nsisVersion"
$makensis = Join-Path $nsisDir "makensis.exe"
if (-not (Test-Path $makensis)) {
    $zip = "$nsisDir.download.zip"
    New-Item -ItemType Directory -Force (Split-Path $nsisDir) | Out-Null
    try {
        $ProgressPreference = "SilentlyContinue"
        # SourceForge answers a browser-like user agent with an HTML page, not the file.
        Invoke-WebRequest -Uri $nsisUrl -OutFile $zip -UseBasicParsing -UserAgent "curl/8.0"
    } catch {
        Fail 3 "nao baixou $nsisUrl ($($_.Exception.Message)); descompacte esse zip para que exista $makensis"
    }
    $got = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLowerInvariant()
    if ($got -ne $nsisSha256) {
        Remove-Item -Force $zip
        Fail 3 "SHA-256 errado em $nsisUrl ($got, esperado $nsisSha256); download apagado"
    }
    $partial = "$nsisDir.partial"
    if (Test-Path $partial) { Remove-Item -Recurse -Force $partial }
    Expand-Archive $zip -DestinationPath $partial
    Remove-Item -Force $zip
    # The zip holds one top-level folder (nsis-<version>).
    Move-Item (Get-ChildItem $partial -Directory | Select-Object -First 1).FullName $nsisDir
    Remove-Item -Recurse -Force $partial
    Write-Host "NSIS baixado de $nsisUrl (sha256 conferido)"
}
$nsisFound = "$(& $makensis /VERSION)".Trim()
if ($nsisFound -ne "v$nsisVersion") { Fail 3 "$makensis diz $nsisFound, esperado v$nsisVersion; apague $nsisDir" }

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
# Installer: Program Files, Start menu shortcut, uninstaller, app icon.
& $makensis /V2 "/DAPP_NAME=NMR5 RTU BitByte (Rust)" "/DAPP_SLUG=nmr5-rtu-bitbyte-rust" "/DAPP_VERSION=$version" `
    "/DAPP_EXE_SRC=$built" "/DAPP_ICON=$(Join-Path $PSScriptRoot 'assets\app.ico')" "/DAPP_DOCS=$PSScriptRoot" `
    "/DOUT_FILE=$(Join-Path $stage "$name-installer.exe")" (Join-Path $PSScriptRoot "scripts\installer.nsi")
if ($LASTEXITCODE -ne 0) { Fail 1 "makensis falhou" }
Remove-Item -Recurse -Force $appDir
$sums = Get-ChildItem $stage -File | ForEach-Object {
    "{0}  {1}" -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Name
}
Set-Content -Path (Join-Path $stage "SHA256SUMS.txt") -Value $sums -Encoding ascii
$out = Join-Path $PSScriptRoot "dist\w11\amd64"
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null
Move-Item $stage $out
Get-ChildItem $out | ForEach-Object {
    "{0}  {1,12:N0}  {2}" -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Length, $_.FullName
}
Write-Host "Source: $source"
exit 0
