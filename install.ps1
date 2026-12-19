$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$Destinations = @(
    (Join-Path $HOME ".gemini\config\skills"),
    (Join-Path $HOME ".agents\skills")
)

foreach ($Dest in $Destinations) {
    New-Item -ItemType Directory -Force -Path $Dest | Out-Null
    Get-ChildItem -Path (Join-Path $RepoRoot "skills") -Directory | ForEach-Object {
        $Target = Join-Path $Dest $_.Name
        Copy-Item -Path $_.FullName -Destination $Target -Recurse -Force
    }
    Write-Host "[OK] Installed 10 Pioneer skills into $Dest"
}
