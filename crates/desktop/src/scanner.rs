use crate::locale::Language;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use zaytuna_core::{CSV_HEADER, Snapshot};

pub fn report(s: &Snapshot, lang: Language) -> String {
    let t = |key| lang.text(key);
    let unknown = || t("unknown").to_owned();
    let value = |key| s.first(key).map(str::to_owned).unwrap_or_else(unknown);
    let number = |key, unit: &str| {
        s.number(key)
            .map(|n| format!("{n:.0} {unit}"))
            .unwrap_or_else(unknown)
    };
    let health = s
        .health()
        .map(|n| format!("{n:.1}%"))
        .unwrap_or_else(unknown);
    let ram = s
        .number("ram_kib")
        .zip(s.number("free_kib"))
        .map(|(total, free)| {
            format!(
                "{:.1} / {:.1} GiB",
                (total - free).max(0.0) / 1048576.0,
                total / 1048576.0
            )
        })
        .unwrap_or_else(unknown);
    let online = match s.first("online") {
        Some("1") => t("online"),
        Some("0") => t("offline"),
        _ => t("unknown"),
    };
    let clock = format!(
        "{} {}  ·  {} {}  ·  {} {} / {}",
        t("cores"),
        value("cores"),
        t("threads"),
        value("threads"),
        t("clock"),
        number("mhz", "MHz"),
        number("max_mhz", "MHz")
    );
    let watts = |key| {
        s.number(key)
            .map(|mw| format!("{:.1} W", mw / 1000.0))
            .unwrap_or_else(unknown)
    };
    let gpu = s
        .fields
        .get("gpu")
        .map(|v| v.join("\r\n    "))
        .unwrap_or_else(unknown);
    let processes = s
        .fields
        .get("process")
        .map(|v| v.join("\r\n    "))
        .unwrap_or_else(unknown);
    let startup = s
        .fields
        .get("startup")
        .map(|v| v.join("\r\n    "))
        .unwrap_or_else(unknown);
    let tasks = s
        .fields
        .get("startup_task")
        .map(|v| v.join("\r\n    "))
        .unwrap_or_else(unknown);
    let history = history_chart().unwrap_or_else(unknown);
    let plan_details = format!(
        "{} {} / {}  ·  {} {} / {} s ({} / {})",
        t("cpu_max"),
        number("cpu_max_ac", "%"),
        number("cpu_max_dc", "%"),
        t("screen_timeout"),
        number("screen_timeout_ac", "s"),
        number("screen_timeout_dc", "s"),
        t("ac"),
        t("dc")
    );
    let refresh = s
        .first("refresh_options")
        .map(|v| format!("{v} Hz"))
        .unwrap_or_else(|| number("refresh", "Hz"));
    let plan_id = format!("{}\r\n    {plan_details}", value("plan"));
    format!(
        "{cpu}\r\n    {cpu_name}\r\n    {clock}\r\n\r\n{gpu_title}\r\n    {gpu}\r\n\r\n{ram_title}\r\n    {ram}\r\n\r\n{battery}\r\n    {pct}  ·  {online}\r\n    {health_title}  {health}\r\n    {charge}  {charge_w}  ·  {discharge}  {discharge_w}\r\n    {cycles}  {cycle_count}\r\n    {wall}  {unknown}\r\n\r\n{history_title}\r\n    {history}\r\n\r\n{display}\r\n    {brightness}  {bright}  ·  {hz}  {refresh}\r\n\r\n{plan}\r\n    {plan_id}\r\n\r\n{process}\r\n    {processes}\r\n\r\n{startup}\r\n    {startup_items}\r\n\r\n{tasks_title}\r\n    {tasks}\r\n",
        cpu = t("cpu"),
        cpu_name = value("cpu"),
        gpu_title = t("gpu"),
        ram_title = t("ram"),
        battery = t("battery"),
        pct = number("battery_pct", "%"),
        health_title = t("health"),
        charge = t("charge"),
        charge_w = watts("charge_mw"),
        discharge = t("discharge"),
        discharge_w = watts("discharge_mw"),
        cycles = t("cycles"),
        cycle_count = value("cycles"),
        wall = t("wall"),
        unknown = t("unknown"),
        display = t("display"),
        brightness = t("brightness"),
        bright = number("brightness", "%"),
        hz = t("hz"),
        refresh = refresh,
        plan = t("plan"),
        plan_id = plan_id,
        process = t("process"),
        startup = t("startup"),
        startup_items = startup,
        history_title = t("history"),
        tasks_title = t("tasks"),
    )
}

fn history_chart() -> Option<String> {
    let path = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("ZaytunaPower")
        .join("battery-history.csv");
    let mut file = fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let offset = len.saturating_sub(65536);
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut tail = String::new();
    file.read_to_string(&mut tail).ok()?;
    let levels: Vec<_> = tail
        .lines()
        .skip(usize::from(offset > 0))
        .filter_map(|line| line.split(',').nth(1)?.parse::<u8>().ok())
        .filter(|n| *n <= 100)
        .collect();
    let recent = &levels[levels.len().saturating_sub(24)..];
    let bars: Vec<_> = recent
        .iter()
        .map(|n| ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"][usize::from(*n) * 7 / 100])
        .collect();
    (!bars.is_empty()).then(|| bars.concat())
}

pub fn scan() -> Snapshot {
    let mut snapshot = query(include_str!("scan.ps1"));
    if let Some((current, rates)) = crate::display::primary_rates() {
        snapshot
            .fields
            .insert("refresh".into(), vec![current.to_string()]);
        if !rates.is_empty() {
            snapshot.fields.insert(
                "refresh_options".into(),
                vec![
                    rates
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(" / "),
                ],
            );
        }
    }
    snapshot
}

pub fn battery_sample() -> Snapshot {
    query(include_str!("battery.ps1"))
}

fn query(script: &str) -> Snapshot {
    // Run the bundled, read-only Windows queries without opening a console.
    let result = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(0x0800_0000)
        .output();
    match result {
        Ok(output) => Snapshot::parse(&String::from_utf8_lossy(&output.stdout)),
        Err(_) => Snapshot::default(),
    }
}

fn data_dir() -> io::Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA"))?;
    let path = PathBuf::from(base).join("ZaytunaPower");
    fs::create_dir_all(&path)?;
    Ok(path)
}

pub fn record(snapshot: &Snapshot) -> io::Result<PathBuf> {
    let path = data_dir()?.join("battery-history.csv");
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    if file.metadata()?.len() == 0 {
        file.write_all(CSV_HEADER.as_bytes())?;
    }
    // UTC Unix seconds, independent of the user's display language and timezone.
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_secs();
    file.write_all(snapshot.csv_row(&format!("unix:{seconds}")).as_bytes())?;
    Ok(path)
}

pub fn export() -> io::Result<PathBuf> {
    let dir = data_dir()?;
    let source = dir.join("battery-history.csv");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let target = dir.join(format!("battery-export-{stamp}.csv"));
    fs::copy(source, &target)?;
    Ok(target)
}
