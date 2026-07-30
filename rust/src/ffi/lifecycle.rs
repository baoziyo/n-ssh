#[no_mangle]
pub extern "C" fn nssh_init_logging() {
    crate::logging::init_logging();
}
