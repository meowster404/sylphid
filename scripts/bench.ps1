param(
    [int]$MaxColdStartMs = 1500,
    [double]$MaxMemoryMb = 450.0,
    [string]$BinaryPath = "target\release\sylphid.exe"
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $BinaryPath)) {
    Write-Host "Release binary not found at $BinaryPath; building..."
    . .\.dev\env.ps1
    cargo build --release -p sylphid
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$tmpOut = [System.IO.Path]::GetTempFileName()
$tmpErr = [System.IO.Path]::GetTempFileName()

$proc = Start-Process -FilePath $BinaryPath -ArgumentList "--private", "https://example.com" -PassThru -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr
Start-Sleep -Seconds 4

$totalWorkingSetMb = 0.0
$procs = Get-CimInstance Win32_Process -Filter "ProcessId = $($proc.Id) OR ParentProcessId = $($proc.Id)"
foreach ($p in $procs) {
    $totalWorkingSetMb += ($p.WorkingSetSize / 1MB)
}

if (-not $proc.HasExited) {
    $proc.Kill()
    $proc.WaitForExit()
}

$stderr = Get-Content $tmpErr -Raw
Remove-Item $tmpOut, $tmpErr -Force -ErrorAction SilentlyContinue

$coldStartMs = $null
if ($stderr -match "context_initialized_ms=(\d+)") {
    $coldStartMs = [int]$Matches[1]
}

Write-Host ("Cold start: {0} ms (threshold <= {1} ms)" -f $coldStartMs, $MaxColdStartMs)
Write-Host ("Working set: {0:N1} MB (threshold <= {1:N1} MB)" -f $totalWorkingSetMb, $MaxMemoryMb)

if ($null -eq $coldStartMs -or $coldStartMs -gt $MaxColdStartMs) {
    Write-Error "Cold start regression or missing metric!"
    exit 1
}
if ($totalWorkingSetMb -gt $MaxMemoryMb) {
    Write-Error "Memory usage regression!"
    exit 1
}
