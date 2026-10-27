// Passes the ESP-IDF build settings (linker arguments, cfg flags) from esp-idf-sys to this crate.
fn main() {
    embuild::espidf::sysenv::output();
}
