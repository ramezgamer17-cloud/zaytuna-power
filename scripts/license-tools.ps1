$ErrorActionPreference = 'Stop'
$tools = @{
    'cargo-deny' = @('0.22.3', '244ce1116e926a0c16dec32fffcaac92f6580c14768c8609c3be6861291d724c')
    'cargo-about' = @('0.9.3', '9e2942533ef1c592c4a70bdb384cae1550a3f5fc9ae40379b6662e3d2f16fe02')
}
foreach ($name in $tools.Keys) {
    $version, $digest = $tools[$name]
    $archive = "$name-$version-x86_64-pc-windows-msvc.tar.gz"
    $destination = Join-Path $env:RUNNER_TEMP $archive
    Invoke-WebRequest "https://github.com/EmbarkStudios/$name/releases/download/$version/$archive" -OutFile $destination
    if ((Get-FileHash $destination).Hash -ne $digest) { throw "Bad checksum for $name" }
    tar.exe -xzf $destination -C $env:RUNNER_TEMP
    if ($LASTEXITCODE) { throw "Cannot unpack $name" }
    $binary = Get-ChildItem $env:RUNNER_TEMP -Filter "$name.exe" -Recurse | Select-Object -First 1
    if (!$binary) { throw "$name missing" }
    $binary.DirectoryName | Out-File -FilePath $env:GITHUB_PATH -Encoding utf8 -Append
}
