<#
.SYNOPSIS
    Dispatches sharded tests, cross-target checks, Criterion benchmarks, and soak suites
    across the 6-node remote Linux test cluster over passwordless root SSH.
.DESCRIPTION
    Cluster roles (see AGENTS.md / GDD.md):
      192.168.1.32 : Crate shard A (hollow_core, hollow_combat, hollow_classes, hollow_destruction) + fmt/clippy
      192.168.1.33 : Crate shard B (hollow_world, hollow_ai, hollow_quests, hollow_ui, hollow_app)
      192.168.1.58 : Cross-target checks (wasm32-unknown-unknown, aarch64-linux-android)
      192.168.1.59 : Isolated Criterion benchmarks (cargo bench --workspace)
      192.168.1.60 : Parallel soak suite A (soak_headless / chunk streaming / debris)
      192.168.1.61 : Parallel soak suite B (soak_dungeon / boss squads)
#>
param(
    [ValidateSet("status", "sync", "test", "bench", "soak", "all")]
    [string]$Mode = "status",
    [string]$RemoteDir = "/opt/hollow-city-ci"
)

$ErrorActionPreference = "Stop"

$ClusterHosts = @(
    "192.168.1.32",
    "192.168.1.33",
    "192.168.1.58",
    "192.168.1.59",
    "192.168.1.60",
    "192.168.1.61"
)

function Invoke-RemoteSsh {
    param([string]$HostIp, [string]$Command)
    Write-Host "[$HostIp] $Command" -ForegroundColor Cyan
    ssh -o BatchMode=yes -o ConnectTimeout=5 "root@$HostIp" $Command
}

function Sync-RepoToNode {
    param([string]$HostIp)
    Write-Host "[$HostIp] Syncing workspace to $RemoteDir ..." -ForegroundColor Yellow
    Invoke-RemoteSsh -HostIp $HostIp -Command "mkdir -p $RemoteDir"
    tar --exclude=target --exclude=dist --exclude=.git -cf - . |
        ssh -o BatchMode=yes "root@$HostIp" "tar -xf - -C $RemoteDir"
}

if ($Mode -eq "status") {
    foreach ($node in $ClusterHosts) {
        Invoke-RemoteSsh -HostIp $node -Command "hostname && uname -m && (rustc --version 2>/dev/null || echo 'rustc missing')"
    }
    exit 0
}

if ($Mode -in @("sync", "test", "bench", "soak", "all")) {
    foreach ($node in $ClusterHosts) {
        Sync-RepoToNode -HostIp $node
    }
}

if ($Mode -in @("test", "all")) {
    $jobs = @(
        Start-Job -ScriptBlock { param($d) ssh -o BatchMode=yes root@192.168.1.32 "cd $d && timeout 600 cargo test -p hollow_core -p hollow_combat -p hollow_classes -p hollow_destruction && timeout 600 cargo clippy --workspace --all-targets -- -D warnings" } -ArgumentList $RemoteDir
        Start-Job -ScriptBlock { param($d) ssh -o BatchMode=yes root@192.168.1.33 "cd $d && timeout 600 cargo test -p hollow_world -p hollow_ai -p hollow_quests -p hollow_ui -p hollow_app" } -ArgumentList $RemoteDir
        Start-Job -ScriptBlock { param($d) ssh -o BatchMode=yes root@192.168.1.58 "cd $d && timeout 600 cargo check --target wasm32-unknown-unknown -p hollow_app" } -ArgumentList $RemoteDir
    )
    $jobs | Wait-Job | Receive-Job
    $jobs | Remove-Job
}

if ($Mode -in @("bench", "all")) {
    Invoke-RemoteSsh -HostIp "192.168.1.59" -Command "cd $RemoteDir && timeout 1200 cargo bench --workspace"
}

if ($Mode -in @("soak", "all")) {
    $soakJobs = @(
        Start-Job -ScriptBlock { param($d) ssh -o BatchMode=yes root@192.168.1.60 "cd $d && timeout 1800 cargo test --workspace --release -- --ignored soak_" } -ArgumentList $RemoteDir
        Start-Job -ScriptBlock { param($d) ssh -o BatchMode=yes root@192.168.1.61 "cd $d && timeout 1800 cargo test --workspace --release -- --ignored soak_" } -ArgumentList $RemoteDir
    )
    $soakJobs | Wait-Job | Receive-Job
    $soakJobs | Remove-Job
}
