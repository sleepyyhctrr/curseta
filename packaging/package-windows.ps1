#requires -Version 7.0
[CmdletBinding(DefaultParameterSetName = 'Revision')]
param(
    [Parameter(Mandatory)][string]$Packs,
    [Parameter(Mandatory)][string]$Output,
    [Parameter(Mandatory, ParameterSetName = 'Source')][string]$SourceTree,
    [Parameter(ParameterSetName = 'Revision')][string]$Revision = 'HEAD',
    # Carpeta con punterola-app.exe y punterola.exe ya compilados; sin ella se usa WSL.
    [string]$Binaries
)

$ErrorActionPreference = 'Stop'
if (-not (Test-Path -LiteralPath (Join-Path $Packs 'index.json') -PathType Leaf)) {
    throw "Falta packs/index.json: $Packs"
}
if (-not (Test-Path -LiteralPath (Join-Path $Packs 'licenses') -PathType Container)) {
    throw "Falta packs/licenses: $Packs"
}
$packPath = (Resolve-Path -LiteralPath $Packs).Path
$out = [IO.Path]::GetFullPath($Output, $PWD.Path)
$stage = Join-Path ([IO.Path]::GetTempPath()) "punterola-package-$([guid]::NewGuid().ToString('N'))"
$payload = Join-Path $stage 'payload'
$nsisHash = 'DB9A1038BBC0E53FEF24F423FD609979BD578E942F1BE1198DB186D1C42652A3'
$nsisUri = 'https://downloads.sourceforge.net/project/nsis/NSIS%203/3.13/nsis-3.13-setup.exe?viasf=1'

function ConvertTo-WslPath([string]$Path) {
    $linux = & wsl.exe -d FedoraLinux-45 -- wslpath -a ($Path.Replace('\', '/'))
    if ($LASTEXITCODE -ne 0) { throw "wslpath falló ($LASTEXITCODE): $Path" }
    return $linux.Trim()
}

function ConvertTo-NsisPath([string]$Root, [string]$Path) {
    return [IO.Path]::GetRelativePath($Root, $Path).Replace('$', '$$')
}

New-Item -ItemType Directory -Path $payload -Force | Out-Null
try {
    $packEntries = @(Get-Item -LiteralPath $packPath -Force) + @(Get-ChildItem -LiteralPath $packPath -Force -Recurse)
    foreach ($entry in $packEntries) {
        if ($entry.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)) {
            throw "packs/ debe contener archivos y directorios normales: $($entry.FullName)"
        }
    }
    Copy-Item -LiteralPath $packPath -Destination "$payload/packs" -Recurse -Force
    if (-not (Test-Path -LiteralPath "$payload/packs/index.json" -PathType Leaf)) {
        throw "Falta packs/index.json al copiar: $packPath"
    }
    if ($PSCmdlet.ParameterSetName -eq 'Revision') {
        $root = Split-Path -Parent $PSScriptRoot
        $commit = & git -C $root rev-parse --verify --end-of-options "$Revision^{commit}"
        if ($LASTEXITCODE -ne 0) { throw "No se pudo resolver la revisión: $Revision" }
        $sourcePath = Join-Path $stage 'source'
        New-Item -ItemType Directory -Path $sourcePath | Out-Null
        & git -C $root archive --format=tar "--output=$stage/source.tar" $commit
        if ($LASTEXITCODE -ne 0) { throw "git archive falló ($LASTEXITCODE): $Revision" }
        & "$env:SystemRoot\System32\tar.exe" -xf "$stage/source.tar" -C $sourcePath
        if ($LASTEXITCODE -ne 0) { throw "No se pudo extraer git archive ($LASTEXITCODE)" }
    } else {
        $sourcePath = (Resolve-Path -LiteralPath $SourceTree).Path
    }
    $manifest = Get-Content -LiteralPath "$sourcePath/Cargo.toml" -Raw
    $match = [regex]::Match($manifest, '(?m)^\[workspace\.package\]\s*\r?\n(?:[^\[\r\n][^\r\n]*\r?\n)*?version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"')
    if (-not $match.Success) { throw 'Versión inválida en Cargo.toml' }
    $version = $match.Groups[1].Value
    $stem = "Punterola-$version-windows-x64"
    if ($Binaries) {
        Copy-Item -LiteralPath "$Binaries/punterola-app.exe","$Binaries/punterola.exe" -Destination $payload
    } else {
        & wsl.exe -d FedoraLinux-45 -- bash (ConvertTo-WslPath "$PSScriptRoot/build-windows.sh") `
            (ConvertTo-WslPath $sourcePath) (ConvertTo-WslPath $payload)
        if ($LASTEXITCODE -ne 0) { throw "La compilación de Windows falló ($LASTEXITCODE)" }
    }

    Copy-Item -LiteralPath "$sourcePath/LICENSE","$sourcePath/THIRD_PARTY.md",`
        "$sourcePath/crates/cursor-ui/assets/RUST-LICENSES.md" -Destination $payload
    foreach ($notice in 'Fluent-LICENSE.txt', 'Fluent-NOTICE.txt', 'Selawik-LICENSE.txt') {
        Copy-Item -LiteralPath "$sourcePath/crates/cursor-ui/assets/$notice" -Destination $payload
    }
    Copy-Item -LiteralPath "$sourcePath/crates/cursor-ui/assets/punterola.ico","$PSScriptRoot/windows.nsi" -Destination $stage

    & curl.exe -fsSL --retry 3 --connect-timeout 15 --max-time 120 -A curl/8.0 -o "$stage/nsis.exe" $nsisUri
    if ($LASTEXITCODE -ne 0) { throw "No se pudo descargar NSIS 3.13 ($LASTEXITCODE)" }
    if ((Get-FileHash -LiteralPath "$stage/nsis.exe" -Algorithm SHA256).Hash -ne $nsisHash) {
        throw 'La suma SHA256 de NSIS 3.13 no coincide'
    }
    & 7z.exe x -y "-o$stage/nsis" "$stage/nsis.exe" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "7-Zip no pudo extraer NSIS ($LASTEXITCODE)" }

    $files = @(Get-ChildItem -LiteralPath $payload -File -Force -Recurse | Sort-Object FullName)
    $dirs = @(Get-ChildItem -LiteralPath $payload -Directory -Force -Recurse | Sort-Object FullName -Descending)
    $remove = foreach ($file in $files) {
        'Delete "$INSTDIR\{0}"' -f (ConvertTo-NsisPath $payload $file.FullName)
    }
    $remove += 'IfErrors remove_failed'
    $remove += foreach ($dir in $dirs) {
        'RMDir "$INSTDIR\{0}"' -f (ConvertTo-NsisPath $payload $dir.FullName)
    }
    $remove | Set-Content -LiteralPath "$stage/remove-files.nsh" -Encoding utf8BOM

    $checkDirs = foreach ($dir in $dirs) {
        '!insertmacro RejectReparse "$INSTDIR\{0}"' -f (ConvertTo-NsisPath $payload $dir.FullName)
    }
    $checkDirs | Set-Content -LiteralPath "$stage/check-dirs.nsh" -Encoding utf8BOM
    $checkFiles = foreach ($file in $files) {
        'IfFileExists "$INSTDIR\{0}" destination_in_use' -f (ConvertTo-NsisPath $payload $file.FullName)
    }
    $checkFiles | Set-Content -LiteralPath "$stage/check-files.nsh" -Encoding utf8BOM

    Push-Location $stage
    try {
        & "$stage/nsis/Bin/makensis.exe" /WX /INPUTCHARSET UTF8 "/DAPP_VERSION=$version" windows.nsi
        if ($LASTEXITCODE -ne 0) { throw "NSIS no pudo construir el instalador ($LASTEXITCODE)" }
    } finally { Pop-Location }

    $names = "$stem-setup.exe", "$stem-portable.zip"
    [IO.Compression.ZipFile]::CreateFromDirectory($payload, "$stage/$($names[1])")
    $names | ForEach-Object {
        $hash = (Get-FileHash -LiteralPath "$stage/$_" -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $_"
    } | Set-Content -LiteralPath "$stage/SHA256SUMS-windows-x64.txt" -Encoding ascii
    New-Item -ItemType Directory -Path $out -Force | Out-Null
    foreach ($name in $names + 'SHA256SUMS-windows-x64.txt') {
        Copy-Item -LiteralPath "$stage/$name" -Destination $out -Force
    }
} finally {
    # Comprueba la ruta temporal absoluta antes de borrar recursivamente.
    if ([IO.Path]::GetDirectoryName($stage) -eq [IO.Path]::GetTempPath().TrimEnd('\') -and
        [IO.Path]::GetFileName($stage) -match '^punterola-package-[a-f0-9]{32}$') {
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
}
