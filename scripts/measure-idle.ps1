# Execute no PowerShell de 64 bits do Windows, com o daemon release aberto.
param([int]$Seconds = 600, [int]$Warmup = 120)
$ErrorActionPreference = 'Stop'
if ($Seconds -lt 1 -or $Warmup -lt 0) { throw 'Duração inválida' }
$procs = @(Get-Process -Name 'onboardcore-daemon')
if ($procs.Count -ne 1) { throw 'Abra exatamente uma instância do daemon.' }
$daemon = $procs[0]
Start-Sleep -Seconds $Warmup
$daemon.Refresh()
$cpuStart = $daemon.TotalProcessorTime.TotalSeconds
$watch = [Diagnostics.Stopwatch]::StartNew()
$samples = [Collections.Generic.List[long]]::new()
do {
    $daemon.Refresh()
    if ($daemon.HasExited) { throw 'O daemon encerrou durante a medição.' }
    $samples.Add($daemon.WorkingSet64)
    Start-Sleep -Milliseconds 1000
} while ($watch.Elapsed.TotalSeconds -lt $Seconds)
$daemon.Refresh()
$cpuEnd = $daemon.TotalProcessorTime.TotalSeconds
$watch.Stop()
$worst = ($samples | Measure-Object -Maximum).Maximum
$cpu = 100.0 * ($cpuEnd - $cpuStart) / $watch.Elapsed.TotalSeconds
[pscustomobject]@{
    ProcessId = $daemon.Id
    Samples = $samples.Count
    Seconds = [math]::Round($watch.Elapsed.TotalSeconds,2)
    MaxSampledWorkingSetBytes = $worst
    AverageCpuPercentOneLogicalCore = [math]::Round($cpu,4)
    PassedRam = ($worst -lt 15000000)
    PassedCpu = ($cpu -lt 0.5)
}
