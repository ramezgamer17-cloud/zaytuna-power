// DEVMODEW, including the display member of its 16-byte union.
#[repr(C)]
struct DevMode {
    device_name: [u16; 32],
    spec_version: u16,
    driver_version: u16,
    size: u16,
    driver_extra: u16,
    fields: u32,
    display_union: [u32; 4],
    color: i16,
    duplex: i16,
    y_resolution: i16,
    tt_option: i16,
    collate: i16,
    form_name: [u16; 32],
    log_pixels: u16,
    bits_per_pixel: u32,
    width: u32,
    height: u32,
    display_flags: u32,
    frequency: u32,
    remaining: [u32; 8],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumDisplaySettingsW(device: *const u16, mode: u32, settings: *mut DevMode) -> i32;
}

fn mode(index: u32) -> Option<DevMode> {
    // SAFETY: DEVMODEW contains only integer fields and is initialized to zero.
    let mut value: DevMode = unsafe { std::mem::zeroed() };
    value.size = std::mem::size_of::<DevMode>() as u16;
    // SAFETY: Null selects the primary display and the buffer has the declared size.
    (unsafe { EnumDisplaySettingsW(std::ptr::null(), index, &mut value) } != 0).then_some(value)
}

pub fn primary_rates() -> Option<(u32, Vec<u32>)> {
    let current = mode(u32::MAX)?;
    let mut rates = Vec::new();
    for index in 0..4096 {
        let Some(candidate) = mode(index) else { break };
        if candidate.width == current.width
            && candidate.height == current.height
            && candidate.bits_per_pixel == current.bits_per_pixel
            && candidate.frequency > 1
        {
            rates.push(candidate.frequency);
        }
    }
    rates.sort_unstable();
    rates.dedup();
    Some((current.frequency, rates))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn devmode_matches_windows_layout() {
        assert_eq!(std::mem::size_of::<DevMode>(), 220);
        assert_eq!(std::mem::offset_of!(DevMode, frequency), 184);
    }
}
