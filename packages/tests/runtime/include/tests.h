#pragma once

#define run_test_(test) tests::run_test(#test, test)
#define assert_eq_(msg, a, b) tests::assert_eq(__FILE__, __func__, __LINE__, msg, a, b)

void init_tests();

namespace tests {
void run_test(const char* test_name, void (*code)());
// template <typename T>
void assert_eq(const char* file_name, const char* func_name, int line, const char* msg, int a, int b);
}