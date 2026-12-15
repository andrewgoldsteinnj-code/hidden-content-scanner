//! WebAssembly entry points. No wasm-bindgen: plain exports and a byte buffer.
//! The only unsafe code is here, at the memory boundary with JavaScript.

use std::cell::RefCell;

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn set_out(s: String) -> usize {
    OUT.with(|o| {
        *o.borrow_mut() = s.into_bytes();
        o.borrow().len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut v: Vec<u8> = Vec::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr` and `len` must come from a previous `alloc(len)` call, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Scan `len` bytes at `ptr`. Kind codes: 0 text, 1 html, 2 svg, 3 pdf.
/// Returns the length of the JSON result; read it with `out_ptr`.
/// # Safety
/// `ptr` must point to `len` readable bytes from `alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scan(ptr: *const u8, len: usize, kind: u32) -> usize {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let json = match crate::Kind::from_code(kind) {
        None => "{\"error\":\"unknown kind\"}".to_string(),
        Some(k) => match crate::scan(bytes, k) {
            Ok(r) => r.to_json(),
            Err(e) => format!("{{\"error\":{}}}", crate::model::json_str(&e)),
        },
    };
    set_out(json)
}

/// JSON array of the built-in sample files: [{name, kind, text}].
#[unsafe(no_mangle)]
pub extern "C" fn samples() -> usize {
    let mut s = String::from("[");
    for (i, x) in crate::demo::samples().iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"name\":{},\"kind\":{},\"text\":{}}}",
            crate::model::json_str(x.name),
            x.kind as u32,
            crate::model::json_str(&x.text)
        ));
    }
    s.push(']');
    set_out(s)
}

#[unsafe(no_mangle)]
pub extern "C" fn out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}
