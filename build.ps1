param([string]$Sdl, [switch]$Test)
$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    New-Item -ItemType Directory -Force build | Out-Null
    $linker=Join-Path (rustc --print sysroot) 'lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
    if (!(Test-Path -LiteralPath $linker)) {throw 'Rust x64 MSVC required'}
    function Build-Library($source,$output,$options) {
        rustc --edition 2021 --crate-type cdylib $source -C "linker=$linker" -C linker-flavor=lld-link -C panic=abort -C opt-level=2 -C link-arg=/NODEFAULTLIB @options -o "build/$output"
        if ($LASTEXITCODE) {throw "Build failed for $source"}
    }
    $exports = foreach ($match in [regex]::Matches((Get-Content src/input/input.rs -Raw), 'fn G29_(SDL_\w+)\(')) {
        $name = $match.Groups[1].Value
        "-Clink-arg=/export:$name=G29_$name"
    }
    Build-Library src/input/input.rs SDL3.dll ($exports + '-Clink-arg=/NOENTRY')
    Build-Library src/menu/menu.rs G29Menu.asi @('-Clto=fat','-Clink-arg=/ENTRY:DllMain')
    if ($Test) {
        Build-Library tests/test_model.rs test_model.dll @('-Clto=fat','-Clink-arg=/NOENTRY')
        python -B tests/test_model.py
        if ($LASTEXITCODE) {throw 'Transmission tests failed'}
        if ($Sdl) {
            Copy-Item -LiteralPath $Sdl -Destination build/G29SdlRuntime_3_4_22.dll -Force
            python -B tests/test_input.py
            if ($LASTEXITCODE) {throw 'Input tests failed'}
        } else { Write-Warning 'SDL tests skipped. Pass -Sdl with a trusted SDL3 3.4.22 DLL.' }
    }
} finally { Pop-Location }
