param(
    [switch]$WithExternal,
    [switch]$ForceUpdateFirstParty
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path

$TargetRoots = @(
    (Join-Path $HOME ".gemini\config\skills"),
    (Join-Path $HOME ".agents\skills")
)
if (Test-Path (Join-Path $HOME ".claude")) {
    $TargetRoots += (Join-Path $HOME ".claude\skills")
}

foreach ($tr in $TargetRoots) {
    if (-not (Test-Path $tr)) {
        New-Item -ItemType Directory -Force -Path $tr | Out-Null
    }
}

Write-Host "=== [1/3] Installing 1st-Party MIT Skills (Pioneer Suite) ==="
Get-ChildItem -LiteralPath (Join-Path $RepoRoot "skills") -Directory | ForEach-Object {
    $skillName = $_.Name
    foreach ($tr in $TargetRoots) {
        $dest = Join-Path $tr $skillName
        if ((Test-Path (Join-Path $dest "SKILL.md")) -and (-not $ForceUpdateFirstParty)) {
            Write-Host "  [SKIP] $skillName already present in $tr (use -ForceUpdateFirstParty to overwrite)"
        } else {
            if (Test-Path $dest) { Remove-Item -LiteralPath $dest -Recurse -Force }
            Copy-Item -LiteralPath $_.FullName -Destination $dest -Recurse -Force
            Write-Host "  [OK] Installed $skillName -> $tr"
        }
    }
}

Write-Host "=== [2/3] Building & Installing Pure Rust MIT Engines (cargo install) ==="
Write-Host "  [NOTE] 'cartea' is an independent pure-Rust (stdlib only) knowledge-map engine inspired by Graphify (MIT); no Graphify code is included."
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    cargo install --path (Join-Path $RepoRoot "scanner") --force
    cargo install --path (Join-Path $RepoRoot "cartea\engine_rust") --force
    cargo install --path (Join-Path $RepoRoot "cartea\standalone_cli") --force
    Write-Host "  [OK] Installed pioneer-sec-audit, cartea, and cartea-standalone to ~/.cargo/bin"
} else {
    Write-Host "  [WARN] Rust 'cargo' not found on PATH. Install rustup from https://rustup.rs first."
}

if ($WithExternal) {
    Write-Host "=== [3/3] Checking 4 External Upstream Skills (Skip if already installed) ==="
    $PrimaryRoot = $TargetRoots[0]
    $TempCloneRoot = Join-Path ([System.IO.Path]::GetTempPath()) "pioneer_ext_skills_bootstrap"
    if (Test-Path $TempCloneRoot) { Remove-Item -LiteralPath $TempCloneRoot -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $TempCloneRoot | Out-Null

    $Externals = @(
        @{ Name = "humanizer"; Repo = "https://github.com/blader/humanizer.git"; Sub = "." ; License = "MIT" },
        @{ Name = "unslop"; Repo = "https://github.com/heydamir/unslop.git"; Sub = "." ; License = "CC-BY-4.0" },
        @{ Name = "rea-video"; Repo = "https://github.com/JuneYaooo/rea-video.git"; Sub = "skills/rea-video" ; License = "Apache-2.0" },
        @{ Name = "reverse-engineer-anything"; Repo = "https://github.com/morluto/rea.git"; Sub = "skills/reverse-engineer-anything" ; License = "MIT" }
    )

    foreach ($ext in $Externals) {
        $checkPath = Join-Path $PrimaryRoot (Join-Path $ext.Name "SKILL.md")
        if (Test-Path $checkPath) {
            Write-Host "  [SKIP] External skill '$($ext.Name)' ($($ext.License)) is ALREADY installed. Skipping duplicate download."
            continue
        }
        Write-Host "  [FETCH] Cloning $($ext.Name) ($($ext.License)) from $($ext.Repo) ..."
        $cloneDir = Join-Path $TempCloneRoot $ext.Name
        git clone --depth 1 $ext.Repo $cloneDir
        $srcDir = if ($ext.Sub -eq ".") { $cloneDir } else { Join-Path $cloneDir $ext.Sub }
        if (-not (Test-Path (Join-Path $srcDir "SKILL.md"))) {
            # Fallback search for SKILL.md inside cloned repo
            $found = Get-ChildItem -LiteralPath $cloneDir -Filter "SKILL.md" -Recurse | Select-Object -First 1
            if ($found) { $srcDir = $found.Directory.FullName }
        }
        if (Test-Path (Join-Path $srcDir "SKILL.md")) {
            foreach ($tr in $TargetRoots) {
                $dest = Join-Path $tr $ext.Name
                if (-not (Test-Path (Join-Path $dest "SKILL.md"))) {
                    New-Item -ItemType Directory -Force -Path $dest | Out-Null
                    Get-ChildItem -LiteralPath $srcDir -Force | Where-Object { $_.Name -ne ".git" } | ForEach-Object {
                        Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $dest $_.Name) -Recurse -Force
                    }
                    Write-Host "  [OK] Installed external skill '$($ext.Name)' -> $tr"
                }
            }
        }
    }
    if (Test-Path $TempCloneRoot) { Remove-Item -LiteralPath $TempCloneRoot -Recurse -Force }
} else {
    Write-Host "=== [3/3] External skills skipped (pass -WithExternal on a new PC to auto-fetch missing upstream skills) ==="
}

Write-Host "[DONE] Pioneer Suite setup complete."
