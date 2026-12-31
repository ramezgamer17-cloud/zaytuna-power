//! Standard Win32 DLGTEMPLATE, measured in font-relative dialog units.
//! Keep serialization separate from the small unsafe window procedure.
use crate::locale::Language;
#[cfg(test)]
use zaytuna_core::{BatteryLevel, Source};

pub const SWITCH: u16 = 100;
pub const CLOSE: u16 = 2; // IDCANCEL also handles Escape and the title-bar close button.
pub const REFRESH: u16 = 101;
pub const RECORD: u16 = 102;
pub const EXPORT: u16 = 103;
pub const REPORT: u16 = 104;
pub const STATUS: u16 = 105;
const STATIC: u16 = 0x82;
const BUTTON: u16 = 0x80;
const WS_EX_LAYOUTRTL: u32 = 0x0040_0000;
const WS_EX_RTLREADING: u32 = 0x0000_2000;
const WS_CHILD_VISIBLE: u32 = 0x5000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const SS_ETCHEDHORZ: u32 = 0x10;
#[cfg(test)]
const SS_RIGHT: u32 = 2;
const DS_MODALFRAME: u32 = 0x80;
const DS_CENTER: u32 = 0x800;
const DS_SETFONT: u32 = 0x40;
const WS_CAPTION_SYSMENU_POPUP: u32 = 0x80c8_0000;

#[derive(Default)]
struct Template(Vec<u16>);

impl Template {
    fn dword(&mut self, value: u32) {
        self.0.extend([value as u16, (value >> 16) as u16]);
    }

    fn text(&mut self, value: &str) {
        self.0.extend(value.encode_utf16());
        self.0.push(0);
    }

    fn control(&mut self, class: u16, id: u16, rect: [u16; 4], style: u32, ex: u32, text: &str) {
        if !self.0.len().is_multiple_of(2) {
            self.0.push(0);
        }
        self.dword(WS_CHILD_VISIBLE | style);
        self.dword(ex);
        self.0.extend(rect);
        self.0.extend([id, 0xffff, class]);
        self.text(text);
        self.0.push(0);
        self.0[4] += 1;
    }

    // DialogBoxIndirectParamW requires a DWORD-aligned buffer.
    fn finish(mut self) -> Vec<u32> {
        self.0.push(0);
        self.0
            .as_chunks::<2>()
            .0
            .iter()
            .map(|w| u32::from(w[0]) | (u32::from(w[1]) << 16))
            .collect()
    }
}

/// Native, keyboard-accessible report with a scrollable text area.
pub fn dashboard(lang: Language, report: &str, recording: bool, status: &str) -> Vec<u32> {
    let mut dialog = Template::default();
    let rtl = if lang.rtl() { WS_EX_RTLREADING } else { 0 };
    dialog.dword(WS_CAPTION_SYSMENU_POPUP | DS_SETFONT | DS_CENTER | DS_MODALFRAME);
    dialog.dword(if lang.rtl() { WS_EX_LAYOUTRTL | rtl } else { 0 });
    dialog.0.extend([0, 0, 0, 470, 300, 0, 0]);
    dialog.text(lang.text("title"));
    dialog.0.push(11);
    dialog.text("Segoe UI");
    dialog.control(
        STATIC,
        10,
        [16, 12, 438, 18],
        0,
        rtl,
        lang.text("dashboard"),
    );
    dialog.control(STATIC, 11, [16, 32, 438, 1], SS_ETCHEDHORZ, 0, "");
    dialog.control(
        STATIC,
        12,
        [16, 38, 438, 15],
        0,
        rtl,
        lang.text("read_only"),
    );
    // ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | WS_VSCROLL | WS_BORDER | WS_TABSTOP
    dialog.control(0x81, REPORT, [16, 56, 438, 193], 0x00a1_08c4, rtl, report);
    dialog.control(STATIC, STATUS, [16, 253, 438, 15], 0, rtl, status);
    for (id, x, label) in [
        (SWITCH, 16, lang.text("language")),
        (REFRESH, 104, lang.text("refresh")),
        (
            RECORD,
            192,
            lang.text(if recording { "stop" } else { "record" }),
        ),
        (EXPORT, 280, lang.text("export")),
        (CLOSE, 368, lang.text("close")),
    ] {
        dialog.control(BUTTON, id, [x, 272, 82, 20], WS_TABSTOP, rtl, label);
    }
    dialog.finish()
}

#[cfg(test)]
pub fn preview(lang: Language) -> Vec<u32> {
    let mut dialog = Template::default();
    let text = |key| lang.text(key);
    let level = BatteryLevel::new(72, Source::Example).expect("valid example");
    let value = text("value").replace("{percent}", &level.percent().to_string());
    let rtl = if lang.rtl() { WS_EX_RTLREADING } else { 0 };
    // In a mirrored Win32 static control, anchor neutral final punctuation
    // to the preceding Arabic run.
    let sentence = |id| {
        let mut line = text(id).to_owned();
        if lang.rtl() {
            line.push('\u{200f}');
        }
        line
    };
    dialog.dword(WS_CAPTION_SYSMENU_POPUP | DS_SETFONT | DS_CENTER | DS_MODALFRAME);
    dialog.dword(if lang.rtl() { WS_EX_LAYOUTRTL | rtl } else { 0 });
    dialog.0.extend([0, 0, 0, 268, 152, 0, 0]);
    dialog.text(&format!("{}  ·  {}", text("title"), text("tag")));
    dialog.0.push(11);
    dialog.text("Segoe UI");

    dialog.control(STATIC, 10, [14, 11, 240, 14], 0, rtl, text("heading"));
    dialog.control(STATIC, 11, [14, 30, 240, 1], SS_ETCHEDHORZ, 0, "");
    dialog.control(STATIC, 12, [14, 39, 150, 14], 0, rtl, text("level"));
    dialog.control(STATIC, 13, [170, 39, 84, 14], SS_RIGHT, 0, &value);
    dialog.control(STATIC, 14, [14, 56, 240, 14], 0, rtl, text("example"));
    dialog.control(STATIC, 15, [14, 72, 240, 22], 0, rtl, &sentence("detail"));
    dialog.control(STATIC, 16, [14, 94, 240, 16], 0, rtl, &sentence("note"));
    dialog.control(STATIC, 17, [14, 113, 240, 1], SS_ETCHEDHORZ, 0, "");
    dialog.control(
        BUTTON,
        SWITCH,
        [14, 122, 74, 19],
        WS_TABSTOP,
        0,
        text("language"),
    );
    dialog.control(
        BUTTON,
        CLOSE,
        [180, 122, 74, 19],
        WS_TABSTOP,
        rtl,
        text("close"),
    );
    dialog.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashboard_contains_report_and_actions_in_both_languages() {
        for lang in [Language::Arabic, Language::English] {
            let data = dashboard(lang, "REPORT_SAMPLE", true, "STATUS_SAMPLE");
            assert_eq!(data[2] & 0xffff, 10);
            assert_eq!(data[1] & WS_EX_LAYOUTRTL != 0, lang.rtl());
            let words: Vec<_> = data
                .iter()
                .flat_map(|v| [*v as u16, (v >> 16) as u16])
                .collect();
            for text in [
                "REPORT_SAMPLE",
                "STATUS_SAMPLE",
                lang.text("stop"),
                lang.text("refresh"),
                lang.text("export"),
            ] {
                let needle: Vec<_> = text.encode_utf16().collect();
                assert!(words.windows(needle.len()).any(|w| w == needle));
            }
        }
    }

    #[test]
    fn only_arabic_uses_a_mirrored_dialog() {
        for lang in [Language::Arabic, Language::English] {
            let data = preview(lang);
            assert_eq!(data[1] & WS_EX_LAYOUTRTL != 0, lang.rtl());
            assert_eq!(data[2] & 0xffff, 10);
            let words: Vec<_> = data
                .iter()
                .flat_map(|v| [*v as u16, (v >> 16) as u16])
                .collect();
            for text in [lang.text("heading"), lang.text("language"), "72%"] {
                let needle: Vec<_> = text.encode_utf16().collect();
                assert!(words.windows(needle.len()).any(|w| w == needle));
            }
            let ends = words.windows(3).filter(|w| *w == [46, 0x200f, 0]).count();
            assert_eq!(ends, if lang.rtl() { 2 } else { 0 });
        }
    }
}
