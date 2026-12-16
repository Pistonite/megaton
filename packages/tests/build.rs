fn main() {
    cxx_build::bridge("src/lib.rs")
        .file("runtime/src/tests.cpp")
        .compile("runtime");

    println!("cargo:rerun-if-changed=runtime/src/tests.cpp");
    println!("cargo:rerun-if-changed=runtime/include/tests.h");
}