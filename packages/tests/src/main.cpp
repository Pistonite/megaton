#include "tests.h"
// #include <fstream>
// extern "C" {
// #include <switch.h>
// }

extern "C" {
void __megaton_rs_main();
// void tests::run_test(const char *test_name, void (*code)());
}

// empty module that just writes a file to prove the mod builds and works
extern "C" void megaton_main() {
  // woo000
  // fsdevMountSdmc();
  // {
  //     std::ofstream file("sdmc:/megaton/modtest-empty/logs/test.txt");
  //     if (file) {
  //         file << "Hello, modtest-empty\n";
  //     }
  // }
  // megaton::rust_main();
  // fsdevUnmountAll();
  __megaton_rs_main();  
}

void write_file() {}
