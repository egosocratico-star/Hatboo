#![no_main]

use libfuzzer_sys::fuzz_target;

// Recipes are user-supplied Minijinja templates rendered into YAML, so both
// stages parse untrusted text.
fuzz_target!(|data: &[u8]| {
    if let Ok(content) = std::str::from_utf8(data) {
        let _ = hatboo::recipe::template_recipe::parse_recipe_content(content, None);
    }
});
