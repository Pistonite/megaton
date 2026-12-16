#include <stdio.h>

#include "tests.h"

// #include <stdint.h>

// #define MEGART_NX_MODULE_NAME "nocrash"
// #define MEGART_NX_MODULE_NAME_LEN 7

// struct module_name_t {
//     int32_t unknown;
//     int32_t name_len;
//     char name[MEGART_NX_MODULE_NAME_LEN + 1];
// };
// /** module name needs to put at nx-module-name section according to the libnx linker script */
// __attribute__((section(".nx-module-name"))) __attribute__((used))
// const struct module_name_t S_NX_MODULE_NAME = {
//     .unknown = 0,
//     .name_len = MEGART_NX_MODULE_NAME_LEN,
//     .name = MEGART_NX_MODULE_NAME
// };


void test_add() {
    assert_eq_("basic add", 1 + 2, 3);
}

extern "C" void _main()
{
    run_test_(test_add);
}