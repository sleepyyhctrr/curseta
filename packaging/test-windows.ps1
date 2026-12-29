#requires -Version 7.0
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Packs,
    [Parameter(Mandatory)][string]$Dist,
    [Parameter(Mandatory)][ValidateSet('portable', 'setup')][string]$Kind
)

$ErrorActionPreference = 'Stop'
# Instala de verdad en la cuenta actual: solo en una máquina desechable.
if ($Kind -eq 'setup' -and $env:GITHUB_ACTIONS -ne 'true') {
    throw 'La prueba del instalador solo se ejecuta en GitHub Actions'
}

function Get-Sums([string]$Folder) {
    $root = (Resolve-Path -LiteralPath $Folder).Path
    Get-ChildItem -LiteralPath $root -File -Force -Recurse | ForEach-Object {
        '{0} {1}' -f [IO.Path]::GetRelativePath($root, $_.FullName), (Get-FileHash -LiteralPath $_.FullName).Hash
    }
}

function Test-Copy([string]$Folder) {
    $changes = Compare-Object @(Get-Sums $Packs) @(Get-Sums "$Folder/packs")
    if ($changes) { throw "Los packs no coinciden:`n$($changes | Out-String)" }

    $path = $env:PATH
    $data = $env:LOCALAPPDATA
    $home_ = Join-Path ([IO.Path]::GetTempPath()) "punterola-test-$([guid]::NewGuid().ToString('N'))"
    New-Item -ItemType Directory -Path $home_ | Out-Null
    $app = $null
    try {
        # Sin herramientas de desarrollo en PATH, que podrían prestar una DLL que falta.
        $env:PATH = "$env:SystemRoot\System32;$env:SystemRoot"
        $env:LOCALAPPDATA = $home_
        & "$Folder/punterola.exe" --help | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "punterola.exe falló ($LASTEXITCODE)" }
        $app = Start-Process -FilePath "$Folder/punterola-app.exe" -PassThru
        $limit = [DateTime]::UtcNow.AddSeconds(30)
        do {
            Start-Sleep -Milliseconds 500
            $app.Refresh()
            if ($app.HasExited) { throw "La aplicación se cerró sola ($($app.ExitCode))" }
        } until ($app.MainWindowTitle -eq 'Punterola' -or [DateTime]::UtcNow -gt $limit)
        if ($app.MainWindowTitle -ne 'Punterola') { throw 'La ventana no apareció en 30 segundos' }
        # El aviso de error lleva el mismo título, pero sale antes de crear el historial.
        if (-not (Test-Path -LiteralPath "$home_/Punterola/history" -PathType Container)) {
            throw 'La aplicación no terminó de arrancar'
        }
        Start-Sleep -Seconds 5
        $app.Refresh()
        if ($app.HasExited) { throw "La aplicación se cerró sola ($($app.ExitCode))" }
    } finally {
        $env:PATH = $path
        $env:LOCALAPPDATA = $data
        if ($app -and -not $app.HasExited) {
            $app.Kill()
            $app.WaitForExit()
        }
        Remove-Item -LiteralPath $home_ -Recurse -Force
    }
}

$pattern = if ($Kind -eq 'setup') { 'Punterola-*-windows-x64-setup.exe' } else { 'Punterola-*-windows-x64-portable.zip' }
$package = @(Get-ChildItem -Path $Dist -Filter $pattern -File)
if ($package.Count -ne 1) { throw "Se esperaba un solo $pattern" }

if ($Kind -eq 'portable') {
    $folder = Join-Path ([IO.Path]::GetTempPath()) "punterola-portable-$([guid]::NewGuid().ToString('N'))"
    try {
        [IO.Compression.ZipFile]::ExtractToDirectory($package[0].FullName, $folder)
        Test-Copy $folder
    } finally {
        if (Test-Path -LiteralPath $folder) { Remove-Item -LiteralPath $folder -Recurse -Force }
    }
} else {
    $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Punterola'
    $shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Punterola.lnk'
    $folder = "$env:LOCALAPPDATA\Programs\Punterola"

    $setup = Start-Process -FilePath $package[0].FullName -ArgumentList '/S' -Wait -PassThru
    if ($setup.ExitCode -ne 0) { throw "El instalador falló ($($setup.ExitCode))" }
    if (-not (Test-Path -LiteralPath $shortcut)) { throw 'Falta el acceso directo' }
    $entry = Get-ItemProperty -LiteralPath $key
    if ($entry.InstallLocation -ne $folder) { throw "Carpeta inesperada: $($entry.InstallLocation)" }
    if ($package[0].Name -ne "Punterola-$($entry.DisplayVersion)-windows-x64-setup.exe") {
        throw "Versión inesperada: $($entry.DisplayVersion)"
    }
    Test-Copy $folder

    # El desinstalador sigue desde una copia temporal: su salida no indica que haya terminado.
    Start-Process -FilePath "$folder\Uninstall.exe" -ArgumentList '/S' -Wait
    $limit = [DateTime]::UtcNow.AddSeconds(60)
    do {
        Start-Sleep -Milliseconds 500
        $left = @($folder, $key, $shortcut | Where-Object { Test-Path -LiteralPath $_ })
    } until ($left.Count -eq 0 -or [DateTime]::UtcNow -gt $limit)
    if ($left.Count -ne 0) { throw "Quedan restos al desinstalar: $($left -join ', ')" }
}
Write-Output "Correcto: $Kind"
