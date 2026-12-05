# Measure CLI startup and rendering latency.
#
#   pwsh scripts/benchmark.ps1 [-Path target/release/hatboo.exe] [-Iterations 10]
#
# Each case runs the binary in a fresh process and reports the median of the
# wall-clock times. Use it to spot regressions in process startup or in the
# code that builds the help and completion output.
param(
    [string]$Path = "target/release/hatboo.exe",
    [int]$Iterations = 10
)

if (-not (Test-Path $Path)) {
    throw "binary not found: $Path (build it first: cargo build --release -p hatboo-cli --bin hatboo)"
}

$cases = @(
    @{ Name = "startup (--version)"; Args = @("--version") },
    @{ Name = "help"; Args = @("--help") },
    @{ Name = "completion bash"; Args = @("completion", "bash") },
    @{ Name = "completion nu"; Args = @("completion", "nu") }
)

$results = @()
foreach ($case in $cases) {
    $timings = @()
    for ($i = 0; $i -lt $Iterations; $i++) {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        & $Path @($case.Args) *> $null
        $sw.Stop()
        $timings += $sw.Elapsed.TotalMilliseconds
    }
    $sorted = $timings | Sort-Object
    $median = $sorted[[int][math]::Floor($sorted.Count / 2)]
    $results += [pscustomobject]@{
        Case = $case.Name
        MedianMs = [math]::Round($median, 1)
        MinMs = [math]::Round(($sorted | Select-Object -First 1), 1)
        MaxMs = [math]::Round(($sorted | Select-Object -Last 1), 1)
    }
}

$results | Format-Table -AutoSize
