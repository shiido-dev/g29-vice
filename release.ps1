$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    .\build.ps1 -Test
    $stage = "build/stage-$([guid]::NewGuid())"
    New-Item -ItemType Directory -Force "$stage/G29-Vice/runtime","$stage/vodka-win64/mods",dist | Out-Null
    Copy-Item package/Jogar-G29-F3.cmd "$stage/G29-Vice/"
    Copy-Item build/SDL3.dll "$stage/G29-Vice/runtime/"
    Copy-Item build/G29Menu.asi "$stage/vodka-win64/mods/"
    Copy-Item README.md,NOTICE.md "$stage/"
    $zip='dist/G29-Vice-windows-x64.zip'
    Compress-Archive -Path "$stage/*" -DestinationPath $zip -Force
    $hash=(Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  G29-Vice-windows-x64.zip" | Set-Content -Encoding ASCII "$zip.sha256"
} finally { Pop-Location }
