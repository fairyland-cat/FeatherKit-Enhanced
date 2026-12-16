<#
.SYNOPSIS
    Sync this enhanced fork with upstream FeatherKit and push the result.

.DESCRIPTION
    Fetches upstream/master, merges it into the current branch, removes the
    upstream GitHub Actions workflows (this fork's PAT has no workflow scope),
    and pushes to origin/master.

.PARAMETER Rebase
    Rebase local commits on top of upstream instead of creating a merge commit.
    Use only when no one else depends on this branch; requires force-push.

.PARAMETER GithubToken
    Optional. Falls back to the GITHUB_TOKEN environment variable. If neither
    is provided, git's existing credential helper is used for the push.

.EXAMPLE
    $env:GITHUB_TOKEN = "ghp_xxx"
    .\scripts\sync-upstream.ps1

.EXAMPLE
    .\scripts\sync-upstream.ps1 -GithubToken "ghp_xxx" -Rebase
#>
[CmdletBinding()]
param(
    [switch]$Rebase,
    [string]$GithubToken,
    [string]$Remote = "origin",
    [string]$UpstreamRef = "upstream/master"
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path (Join-Path $repoRoot ".git"))) {
    throw "Cannot find the Git repository root next to this script."
}
Set-Location $repoRoot

if (-not (git remote get-url upstream 2>$null)) {
    git remote add upstream https://github.com/Mystic-Stars/FeatherKit.git
}

Write-Host "==> Fetching upstream" -ForegroundColor Cyan
git fetch upstream --tags
if ($LASTEXITCODE -ne 0) { throw "git fetch upstream failed." }

$incoming = [int](git rev-list --count "HEAD..$UpstreamRef")
if ($incoming -eq 0) {
    Write-Host "No new upstream commits; nothing to sync." -ForegroundColor Green
    exit 0
}
Write-Host "Found $incoming new upstream commit(s)." -ForegroundColor Yellow

if ($Rebase) {
    Write-Host "==> Rebasing onto upstream" -ForegroundColor Cyan
    git rebase $UpstreamRef
} else {
    Write-Host "==> Merging upstream" -ForegroundColor Cyan
    git merge --no-edit $UpstreamRef
}
if ($LASTEXITCODE -ne 0) {
    Write-Warning "Conflicts detected. Resolve them manually, then rerun this script."
    exit 1
}

# Current PAT has no workflow scope; drop upstream workflows to keep pushes valid.
if (Test-Path ".github/workflows") {
    Write-Host "==> Removing upstream GitHub Actions workflows" -ForegroundColor Cyan
    git rm -r --ignore-unmatch .github/workflows | Out-Null
    if (git status --porcelain) {
        git commit -m "chore: drop upstream workflows (PAT lacks workflow scope)"
        if ($LASTEXITCODE -ne 0) { throw "Commit after workflow removal failed." }
    }
}

$token = if ($GithubToken) { $GithubToken } else { $env:GITHUB_TOKEN }
$originUrl = git remote get-url $Remote

if ($token) {
    $authUrl = $originUrl -replace '^https://', "https://fairyland-cat:$token@"
    git remote set-url $Remote $authUrl
}

try {
    Write-Host "==> Pushing to $Remote/master" -ForegroundColor Cyan
    if ($Rebase) {
        git push --force-with-lease $Remote HEAD:master
    } else {
        git push $Remote HEAD:master
    }
    if ($LASTEXITCODE -ne 0) { throw "git push failed." }
} finally {
    if ($token) {
        git remote set-url $Remote $originUrl
    }
}

Write-Host "Sync complete: pushed to $Remote/master." -ForegroundColor Green
