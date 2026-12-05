#![no_main]

use libfuzzer_sys::fuzz_target;

// Connection cards arrive from other machines (pasted or in chat), so the
// decoder must reject arbitrary text without panicking.
fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = hatboo_roaming::ConnectionCard::decode(text);
    }
});
