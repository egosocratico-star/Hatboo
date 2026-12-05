#![no_main]

use libfuzzer_sys::fuzz_target;

// Session imports accept JSON and JSONL from other agents; a panic here would
// abort the CLI.
fuzz_target!(|data: &[u8]| {
    if let Ok(content) = std::str::from_utf8(data) {
        let _ = hatboo::session::import_formats::detect_format(content);
        let _ = hatboo::session::import_formats::convert_to_goose_session_json(content);
    }
});
