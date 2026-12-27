// Use the Windows GUI subsystem so double-clicking the executable or using
// run.bat never opens an extra console window.
#![windows_subsystem = "windows"]

fn main() {
    rustypad::run();
}
