$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
function Emit($key, $value) {
    if ($null -ne $value -and "$value".Length -gt 0) {
        "$key`t$(("$value" -replace '[\r\n\t]', ' ').Trim())"
    }
}
try {
    $cpu = @(Get-CimInstance Win32_Processor -OperationTimeoutSec 8)
    foreach ($c in $cpu) {
        Emit cpu $c.Name
        Emit cores $c.NumberOfCores
        Emit threads $c.NumberOfLogicalProcessors
        Emit mhz $c.CurrentClockSpeed
        Emit max_mhz $c.MaxClockSpeed
    }
    foreach ($g in Get-CimInstance Win32_VideoController -OperationTimeoutSec 8) {
        Emit gpu $g.Name
        Emit refresh $g.CurrentRefreshRate
    }
    $os = Get-CimInstance Win32_OperatingSystem -OperationTimeoutSec 8
    if ($os) {
        Emit ram_kib $os.TotalVisibleMemorySize
        Emit free_kib $os.FreePhysicalMemory
    }
    foreach ($b in Get-CimInstance Win32_Battery -OperationTimeoutSec 8) {
        Emit battery_pct $b.EstimatedChargeRemaining
        if ($b.DesignCapacity -gt 0) { Emit design_mwh $b.DesignCapacity }
        if ($b.FullChargeCapacity -gt 0) { Emit full_mwh $b.FullChargeCapacity }
    }
    foreach ($b in Get-CimInstance -Namespace root\wmi -ClassName BatteryStatus -OperationTimeoutSec 8) {
        if ($b.Active) {
            Emit online ([int]$b.PowerOnline)
            if ($b.Charging -and $b.ChargeRate -gt 0 -and $b.ChargeRate -ne 4294967295) { Emit charge_mw $b.ChargeRate }
            if ($b.Discharging -and $b.DischargeRate -gt 0 -and $b.DischargeRate -ne 4294967295) { Emit discharge_mw $b.DischargeRate }
        }
    }
    foreach ($b in Get-CimInstance -Namespace root\wmi -ClassName BatteryFullChargedCapacity -OperationTimeoutSec 8) {
        if ($b.Active -and $b.FullChargedCapacity -gt 0) { Emit full_mwh $b.FullChargedCapacity }
    }
    foreach ($b in Get-CimInstance -Namespace root\wmi -ClassName BatteryStaticData -OperationTimeoutSec 8) {
        if ($b.Active -and $b.DesignedCapacity -gt 0) { Emit design_mwh $b.DesignedCapacity }
    }
    foreach ($b in Get-CimInstance -Namespace root\wmi -ClassName BatteryCycleCount -OperationTimeoutSec 8) {
        if ($b.Active -and $b.CycleCount -gt 0) { Emit cycles $b.CycleCount }
    }
    foreach ($b in Get-CimInstance -Namespace root\wmi -ClassName WmiMonitorBrightness -OperationTimeoutSec 8) {
        if ($b.Active) { Emit brightness $b.CurrentBrightness }
    }
    $plan = & "$env:SystemRoot\System32\powercfg.exe" /getactivescheme 2>$null
    if ($LASTEXITCODE -eq 0 -and $plan -match '([a-fA-F0-9]{8}-[a-fA-F0-9-]{27})') { Emit plan $Matches[1] }
    foreach ($setting in @(
        @{ key = 'cpu_max'; group = 'SUB_PROCESSOR'; name = 'PROCTHROTTLEMAX' },
        @{ key = 'screen_timeout'; group = 'SUB_VIDEO'; name = 'VIDEOIDLE' }
    )) {
        $lines = & "$env:SystemRoot\System32\powercfg.exe" /query SCHEME_CURRENT $setting.group $setting.name 2>$null
        $indices = @($lines | Select-String '0x[0-9a-fA-F]+' | ForEach-Object { $_.Matches.Value })
        if ($indices.Count -ge 2) {
            Emit "$($setting.key)_ac" ([Convert]::ToUInt32($indices[-2].Substring(2), 16))
            Emit "$($setting.key)_dc" ([Convert]::ToUInt32($indices[-1].Substring(2), 16))
        }
    }
    foreach ($p in Get-Process | Sort-Object WorkingSet64 -Descending | Select-Object -First 12) {
        Emit process "$($p.ProcessName) | $([math]::Round($p.WorkingSet64 / 1MB)) MiB"
    }
    foreach ($s in Get-CimInstance Win32_StartupCommand -OperationTimeoutSec 8) {
        Emit startup $s.Name
    }
    foreach ($task in Get-ScheduledTask -ErrorAction SilentlyContinue) {
        if ($task.Triggers | Where-Object { $_.CimClass.CimClassName -in 'MSFT_TaskBootTrigger','MSFT_TaskLogonTrigger' }) {
            Emit startup_task $task.TaskName
        }
    }
} catch {
    Emit scan_error 'partial'
}
Emit complete 1
