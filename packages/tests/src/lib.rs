use std::ffi::c_char;

#[cxx::bridge(namespace = "tests")]
mod ffi {
    unsafe extern "C++" {
        include!("tests/runtime/include/tests.h");
        // unsafe fn run_test(
        //     test_name: *const u8,
        //     code: fn()
        // );
        unsafe fn assert_eq(
            file_name: *const c_char,
            func_name: *const c_char,
            line: i32,
            msg: *const c_char,
            a: i32,
            b: i32,
        );
    }
}

#[cxx::bridge]
mod ffi2 {
    unsafe extern "C++" {
        fn init_tests();
    }
}
/*
void (*)(const          char*, const          char*, int, const          char*, int, int)
void (*)(const unsigned char*, const unsigned char*, int, const unsigned char*, int, int)
*/

#[megaton::main]
fn rust_entry() {
    ffi2::init_tests();
    // unsafe {
    //     run_test("test_name :3".as_ptr(), || {
    //         ffi::assert_eq(
    //             "test.rs".as_ptr(),
    //             "main".as_ptr(),
    //             1,
    //             "test".as_ptr(),
    //             1,
    //             1,
    //         );
    //     });
    // }
}
