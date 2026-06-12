#[unsafe(no_mangle)]
pub extern "C" fn first_export_b(value: i32) -> i32 {
    println!("first_export_b called with {value}");
    return unsafe { invoke_on_host(1, value + 1) };
}

#[unsafe(no_mangle)]
pub extern "C" fn second_export_b(value: i32) -> i32 {
    println!("second_export_b called with {value}");
    return unsafe { invoke_on_host(0, value + 1) };
}

#[link(wasm_import_module = "wasmi_reenter")]
unsafe extern "C" {
    pub fn invoke_on_host(identifier: i32, value: i32) -> i32;
}
