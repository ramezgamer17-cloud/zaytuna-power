$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$b = Get-CimInstance Win32_Battery -OperationTimeoutSec 8 | Select-Object -First 1
if ($null -ne $b.EstimatedChargeRemaining) { "battery_pct`t$($b.EstimatedChargeRemaining)" }
$s = Get-CimInstance -Namespace root\wmi -ClassName BatteryStatus -OperationTimeoutSec 8 | Where-Object Active | Select-Object -First 1
if ($s) {
    "online`t$([int]$s.PowerOnline)"
    if ($s.Charging -and $s.ChargeRate -gt 0 -and $s.ChargeRate -ne 4294967295) { "charge_mw`t$($s.ChargeRate)" }
    if ($s.Discharging -and $s.DischargeRate -gt 0 -and $s.DischargeRate -ne 4294967295) { "discharge_mw`t$($s.DischargeRate)" }
}
