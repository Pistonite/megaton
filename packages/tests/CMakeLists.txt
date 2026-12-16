cmake_minimum_required(VERSION 4.3)
include(../mega-cpp/etc/devkita64.cmake)
include(../mega-cpp/etc/flags.cmake)

project(megaton C CXX ASM)
# Clears paths CMake considers implicit for each language so they aren't
# silently filtered from compile_commands.json (needed for clangd/clang-tidy).
# These have to be here, since project() loads compiler include directories
set(CMAKE_CXX_IMPLICIT_INCLUDE_DIRECTORIES "")
set(CMAKE_C_IMPLICIT_INCLUDE_DIRECTORIES "")

file(GLOB_RECURSE MEGATON_PUBLIC_HEADERS CONFIGURE_DEPENDS
  "${CMAKE_CURRENT_SOURCE_DIR}/include/*.h"
)
file(GLOB_RECURSE MEGATON_PRIVATE_HEADERS CONFIGURE_DEPENDS
  "${CMAKE_CURRENT_SOURCE_DIR}/src/megacpp/include/*.h"
  "${CMAKE_CURRENT_SOURCE_DIR}/src/megacpp/include/*.hpp"
)

set(MEGATON_PUBLIC_INCLUDE "${CMAKE_CURRENT_SOURCE_DIR}/include")
set(MEGATON_PRIVATE_INCLUDE
    "${CMAKE_CURRENT_SOURCE_DIR}/src-cpp/include"
    "${CMAKE_CURRENT_SOURCE_DIR}/runtime/include"
)
add_executable(tests src-cpp/main.cpp)
target_compile_options(tests PRIVATE ${MEGATON_LIB_GENERATED_CXX_FLAGS})
target_link_libraries(tests PRIVATE tests_runtime)
target_include_directories(tests PRIVATE src-cpp/include)
target_include_directories(tests PRIVATE runtime/include)
add_subdirectory(runtime)