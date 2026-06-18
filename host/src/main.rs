use wasmi::*;
use wasmi_wasi::{WasiCtx, WasiCtxBuilder};

const BYTES_A: &[u8] = include_bytes!("../../guest-a/target/wasm32-wasip1/debug/guest_a.wasm");
const BYTES_B: &[u8] = include_bytes!("../../guest-b/target/wasm32-wasip1/debug/guest_b.wasm");

struct StoreData {
    exports: Vec<TypedFunc<i32, i32>>,
    ctx: WasiCtx,
}

fn main() {
    let ctx = WasiCtxBuilder::new()
        .inherit_stdout()
        .inherit_stderr()
        .build();

    let store_data = StoreData {
        exports: vec![],
        ctx,
    };

    let mut store = Store::new(&Engine::default(), store_data);

    let module_a =
        Module::new(store.engine(), BYTES_A).expect("TODO: Failed to create module a from bytes");

    let module_b =
        Module::new(store.engine(), BYTES_B).expect("TODO: Failed to create module b from bytes");

    let mut linker = Linker::<StoreData>::new(&store.engine());

    wasmi_wasi::add_to_linker(&mut linker, |store_data: &mut StoreData| {
        &mut store_data.ctx
    })
    .expect("TODO: Failed to add WASI to linker");

    linker
        .func_wrap(
            "wasmi_reenter",
            "invoke_on_host",
            |caller: Caller<StoreData>, identifier: i32, value: i32| {
                println!("_HOST_G_ > Calling wasmi_reenter, id: {identifier}, val: {value}");
                let func: TypedFunc<i32, i32> = caller.data().exports[identifier as usize].clone();
                Ok(call_with_retries(caller, func, value))
            },
        )
        .expect("Add invoke_on_host");

    linker
        .func_wrap(
            "wasmi_reenter",
            "interrupt_me",
            |_caller: Caller<StoreData>, value: i32| {
                println!("_HOST_H_ > Calling interrupt_me, id: val: {value}");
                return Err::<i32, _>(wasmi::Error::new("interrupt_me called"));
            },
        )
        .expect("Add invoke_on_host");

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

    store.data_mut().exports.push(first_export_a);
    store.data_mut().exports.push(second_export_a);
    store.data_mut().exports.push(first_export_b);
    store.data_mut().exports.push(second_export_b);

    let result = first_export_a.call_resumable(&mut store, 67);
    println!("_HOST_I_ The result is: {result:?}!");
}

fn call_with_retries(mut store: impl AsContextMut, func: TypedFunc<i32, i32>, arg: i32) -> i32 {
    let mut result = func.call_resumable(&mut store, arg);
    loop {
        // println!("The result is: {result:?}!");
        match result {
            Ok(TypedResumableCall::Finished(res)) => {
                println!("_HOST_J_ Resumable");
                return res;
            }
            Ok(TypedResumableCall::HostTrap(trap)) => {
                println!("_HOST_K_ Calling trap resume");
                result = trap.resume(&mut store, &[Val::from(arg)]);
                println!("_HOST_L_ Called trap resume");
            }
            Ok(TypedResumableCall::OutOfFuel(_fuel)) => panic!("Fuel"),
            Err(err) => panic!("Error: {err:?}"),
        }
    }
}
