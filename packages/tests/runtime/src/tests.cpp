#include "tests.h"
#include <nn/fs.h>
#include "nn/fs/fs_Mount.h"
#include <cstring>
static bool has_been_init = false;
static nn::fs::FileHandle file_handle;
static const char* file_path = "sd:/megaton_tests.txt";
static int position = 0;

static void append(const char* line)
{
    int len = strlen(line);
    // TODO: add more args
    nn::fs::WriteFile(
        file_handle, position, line, len, nn::fs::WriteOption::CreateOption(nn::fs::WriteOptionFlag_Flush));
    position += len;
}

void init_tests()
{
    has_been_init = true;
    nn::fs::MountSdCard("sd");
    nn::Result rc;
    rc = nn::fs::CreateFile(file_path, 0);
    // TODO: error handling

    // clear the file
    rc = nn::fs::OpenFile(&file_handle, file_path, nn::fs::OpenMode_Write);
    rc = nn::fs::WriteFile(file_handle, 0, "", 0, nn::fs::WriteOption::CreateOption(nn::fs::WriteOptionFlag_Flush));
    nn::fs::CloseFile(file_handle);

    // open the file for appending
    rc = nn::fs::OpenFile(&file_handle, file_path, nn::fs::OpenMode_Write);
}


void tests::run_test(const char* test_name, void (*code)())
{
    if (!has_been_init)
        init_tests();
    append("Starting test ");
    append(test_name);
    append("\n");
    code();
    append("Ending test ");
    append(test_name);
    append("\n");
}

void tests::assert_eq(const char* file_name, const char* func_name, int line, const char* msg, int a, int b)
{
    append(func_name);
    append("::"); // TODO: append line here
    append(msg);
    append(" ");
    if (a == b) {
        append("PASSED\n");
    } else {
        append("FAILED\n");
    }
}
