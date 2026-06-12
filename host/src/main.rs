use std::sync::{Arc, RwLock};

use wasmi::*;
use wasmi_wasi::{WasiCtx, WasiCtxBuilder};

const BYTES_A: &[u8] = include_bytes!("../../guest-a/target/wasm32-wasip1/debug/guest_a.wasm");
const BYTES_B: &[u8] = include_bytes!("../../guest-b/target/wasm32-wasip1/debug/guest_b.wasm");

fn main() {
    let ctx = WasiCtxBuilder::new()
        .inherit_stdout()
        .inherit_stderr()
        .build();

    let mut store = Store::new(&Engine::default(), ctx);

    let module_a =
        Module::new(store.engine(), BYTES_A).expect("TODO: Failed to create module a from bytes");

    let module_b =
        Module::new(store.engine(), BYTES_B).expect("TODO: Failed to create module b from bytes");

    let mut linker = Linker::<WasiCtx>::new(&store.engine());

    wasmi_wasi::add_to_linker(&mut linker, |store: &mut WasiCtx| store)
        .expect("TODO: Failed to add WASI to linker");

    let first_export_a_delayed: Arc<
        RwLock<Option<Box<dyn Fn(Caller<WasiCtx>, i32) -> i32 + Send + Sync>>>,
    > = Arc::new(RwLock::new(None));
    let first_export_a_delayed_cloned = first_export_a_delayed.clone();

    let second_export_a_delayed: Arc<
        RwLock<Option<Box<dyn Fn(Caller<WasiCtx>, i32) -> i32 + Send + Sync>>>,
    > = Arc::new(RwLock::new(None));
    let second_export_a_delayed_cloned = second_export_a_delayed.clone();

    let first_export_b_delayed: Arc<
        RwLock<Option<Box<dyn Fn(Caller<WasiCtx>, i32) -> i32 + Send + Sync>>>,
    > = Arc::new(RwLock::new(None));
    let first_export_b_delayed_cloned = first_export_b_delayed.clone();

    let second_export_b_delayed: Arc<
        RwLock<Option<Box<dyn Fn(Caller<WasiCtx>, i32) -> i32 + Send + Sync>>>,
    > = Arc::new(RwLock::new(None));
    let second_export_b_delayed_cloned = second_export_b_delayed.clone();

    linker
        .func_wrap(
            "wasmi_reenter",
            "invoke_on_host",
            move |caller: Caller<WasiCtx>, identifier: i32, value: i32| {
                if identifier == 0 {
                    let lock = first_export_a_delayed_cloned.try_read().unwrap();
                    let func = lock.as_ref().unwrap();
                    return func(caller, value);
                }
                if identifier == 1 {
                    let lock = second_export_a_delayed_cloned.try_read().unwrap();
                    let func = lock.as_ref().unwrap();
                    return func(caller, value);
                }
                if identifier == 2 {
                    let lock = first_export_b_delayed_cloned.try_read().unwrap();
                    let func = lock.as_ref().unwrap();
                    return func(caller, value);
                }
                if identifier == 3 {
                    let lock = second_export_b_delayed_cloned.try_read().unwrap();
                    let func = lock.as_ref().unwrap();
                    return func(caller, value);
                }
                panic!("Invalid identifier: {identifier}");
            },
        )
        .expect("Add first_export_a");

    let instance_a = linker
        .instantiate_and_start(&mut store, &module_a)
        .expect("TODO: Failed to create instance from module a");

    let instance_b = linker
        .instantiate_and_start(&mut store, &module_b)
        .expect("TODO: Failed to create instance from module b");

    let first_export_a = instance_a
        .get_export(&mut store, "first_export_a")
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<i32, i32>(&mut store)
        .unwrap();

    let second_export_a = instance_a
        .get_export(&mut store, "second_export_a")
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<i32, i32>(&mut store)
        .unwrap();

    let first_export_b = instance_b
        .get_export(&mut store, "first_export_b")
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<i32, i32>(&mut store)
        .unwrap();

    let second_export_b = instance_b
        .get_export(&mut store, "second_export_b")
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<i32, i32>(&mut store)
        .unwrap();

    *first_export_a_delayed.try_write().unwrap() =
        Some(Box::new(move |mut caller: Caller<WasiCtx>, value: i32| {
            first_export_a.call(&mut caller, value).unwrap()
        }));

    *second_export_a_delayed.try_write().unwrap() =
        Some(Box::new(move |mut caller: Caller<WasiCtx>, value: i32| {
            second_export_a.call(&mut caller, value).unwrap()
        }));

    *first_export_b_delayed.try_write().unwrap() =
        Some(Box::new(move |mut caller: Caller<WasiCtx>, value: i32| {
            first_export_b.call(&mut caller, value).unwrap()
        }));

    *second_export_b_delayed.try_write().unwrap() =
        Some(Box::new(move |mut caller: Caller<WasiCtx>, value: i32| {
            second_export_b.call(&mut caller, value).unwrap()
        }));

    let first_export_a = instance_a
        .get_export(&mut store, "first_export_a")
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<i32, i32>(&mut store)
        .unwrap();

    let answer = first_export_a.call(&mut store, 67).unwrap();
    println!("The answer is: {answer}!");
}
