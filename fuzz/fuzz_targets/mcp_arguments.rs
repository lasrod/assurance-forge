#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let _ = af_fuzz::mcp_arguments(data);
});
