#!/usr/bin/env pwsh
# Creates stacked feature branches for Cryo Browser PRs.
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)

$features = @(
    @{ num = "01"; name = "session-restore"; flag = "session-restore"; files = "src/config.rs, session fields in src/settings.rs, src/app.rs, src/main.rs" },
    @{ num = "02"; name = "bookmarks"; flag = "bookmarks"; files = "src/bookmarks.rs, src/pages.rs (bookmarks page), chrome bookmarks bar" },
    @{ num = "03"; name = "history"; flag = "history"; files = "src/history.rs, src/pages.rs (history page), autocomplete UI" },
    @{ num = "04"; name = "tab-ux"; flag = "tab-ux"; files = "src/chrome.rs (tab close/spinner), src/app.rs loading state" },
    @{ num = "05"; name = "global-shortcuts"; flag = "global-shortcuts"; files = "src/main.rs dispatch_shortcut" },
    @{ num = "06"; name = "find-in-page"; flag = "find-in-page"; files = "src/chrome.rs find bar, src/app.rs find handlers" },
    @{ num = "07"; name = "download-manager"; flag = "download-manager"; files = "src/downloads.rs, download panel UI" },
    @{ num = "08"; name = "privacy-mode"; flag = "privacy-mode"; files = "src/blocklist.rs, private tabs, blocked page" },
    @{ num = "09"; name = "devtools"; flag = "devtools"; files = "wry devtools feature, OpenDevTools command" },
    @{ num = "10"; name = "theming"; flag = "theming"; files = "src/settings.rs themes, src/homepage.rs quick links" }
)

function Set-DefaultFeatures($flags) {
    $toml = Get-Content Cargo.toml -Raw
    if ($flags.Count -eq 0) {
        $replacement = 'default = []'
    } else {
        $list = ($flags | ForEach-Object { "`"$_`"" }) -join ", "
        $replacement = "default = [$list]"
    }
    $toml = $toml -replace 'default = \[.*?\]', $replacement
    Set-Content Cargo.toml $toml -NoNewline
}

# Remove old python files from root
if (Test-Path CryoBrowser.py) { git rm -f CryoBrowser.py 2>$null }
if (Test-Path CyroBrowser.py) { git rm -f CyroBrowser.py 2>$null }
git add -u 2>$null
git add .gitignore Cargo.toml Cargo.lock FEATURES.md README.md legacy/ src/ scripts/

git commit -m @"
Rust rewrite: composable core browser (optional Cargo features)

Rewrites Cryo Browser in Rust (tao + wry). All 10 enhancements are optional
Cargo features — enable any subset without breaking others:

  cargo run --features session-restore,bookmarks
  cargo run --features full

Architecture: feature code lives behind #[cfg(feature = "...")] in shared
modules; each feature PR enables one flag for CI/review.

See FEATURES.md.
"@

$base = git rev-parse HEAD
Write-Host "Base commit: $base"

foreach ($f in $features) {
    git checkout -B "feature/$($f.num)-$($f.name)" $base
    Set-DefaultFeatures @($f.flag)
    git add Cargo.toml
    git commit -m "Enable feature: $($f.flag)"
    Write-Host "Branch feature/$($f.num)-$($f.name)"
}

git checkout -B feature/full $base
Set-DefaultFeatures @("full")
git add Cargo.toml
git commit -m "Enable all features (default = full)"

git checkout -B rust-rewrite $base
Write-Host "Finished. rust-rewrite = composable base (default features off)."
