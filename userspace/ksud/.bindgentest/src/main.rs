use std::mem;
use windows_sys::Win32::System::Diagnostics::ToolHelp::MODULEENTRY32;
fn main() {
    println!("is_loaded: {}", clang_sys::is_loaded());
    let r = clang_sys::load();
    println!("load result: {:?}", r.is_ok());
    unsafe {
        let snap = windows_sys::Win32::System::Diagnostics::ToolHelp::CreateToolhelp32Snapshot(0x00000004 | 0x00000008, std::process::id());
        let mut me: MODULEENTRY32 = mem::zeroed();
        me.dwSize = mem::size_of::<MODULEENTRY32>() as u32;
        let mut count = 0;
        if windows_sys::Win32::System::Diagnostics::ToolHelp::Module32First(snap, &mut me) != 0 {
            loop {
                let end = me.szModule.iter().position(|&c| c==0).unwrap_or(me.szModule.len());
                let name: String = me.szModule[..end].iter().map(|&c| c as u8).collect::<Vec<u8>>().iter().map(|&b| b as char).collect();
                println!("  [{count:02}] {name}");
                count += 1;
                if windows_sys::Win32::System::Diagnostics::ToolHelp::Module32Next(snap, &mut me) == 0 { break; }
            }
        }
        println!("  total: {count}");
    }
}
