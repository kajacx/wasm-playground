#[unsafe(no_mangle)]
pub extern "C" fn first_export_b(value: i32) -> i32 {
    println!("_LIB2_D_ > first_export_b called with {value}");
    return unsafe { invoke_on_host(1, value + 1) };
}

#[unsafe(no_mangle)]
pub extern "C" fn second_export_b(mut value: i32) -> i32 {
    println!("_LIB2_E_ > second_export_b called with {value} BEFORE");
    if value > 75 && value < 85 {
        value = unsafe { interrupt_me(value) };
    }
    let result = unsafe { invoke_on_host(0, value + 1) };
    println!("_LIB2_F_ > second_export_b AFTER: {result}");
    return result;
}

#[link(wasm_import_module = "wasmi_reenter")]
unsafe extern "C" {
    pub fn invoke_on_host(identifier: i32, value: i32) -> i32;
    pub fn interrupt_me(value: i32) -> i32;
}
