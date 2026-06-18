use std::sync::Mutex;

static TIMES_ENTERED: Mutex<i32> = Mutex::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn first_export_a(value: i32) -> i32 {
    println!("_LIB1_A_ > first_export_a called with {value}");

    let mut lock = TIMES_ENTERED.try_lock().unwrap();
    *lock += 1;
    println!("_LIB1_B_ > Entered {} times", *lock);
    drop(lock);

    if value >= 100 {
        return value;
    }
    return unsafe { invoke_on_host(2, value + 1) };
}

#[unsafe(no_mangle)]
pub extern "C" fn second_export_a(value: i32) -> i32 {
    println!("_LIB1_C_ > second_export_a called with {value}");
    return unsafe { invoke_on_host(3, value + 1) };
}

#[link(wasm_import_module = "wasmi_reenter")]
unsafe extern "C" {
    pub fn invoke_on_host(identifier: i32, value: i32) -> i32;
    pub fn interrupt_me(value: i32) -> i32;
}
