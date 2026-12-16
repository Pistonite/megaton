cmake_minimum_required(VERSION 4.3)
project(RuntimeTests LANGUAGES C CXX)

file(GLOB_RECURSE RUNTIME_SOURCES CONFIGURE_DEPENDS
    "${CMAKE_CURRENT_SOURCE_DIR}/src/*.cpp"
)
file(GLOB_RECURSE RUNTIME_HEADERS CONFIGURE_DEPENDS
    "${CMAKE_CURRENT_SOURCE_DIR}/include/*.h"
    "${CMAKE_CURRENT_SOURCE_DIR}/nnsdk/include/*.h"
    "${CMAKE_CURRENT_SOURCE_DIR}/nnsdk/lib/gfx/include/*.h"
    )

# Compile as objects, since hermit is pre-linked into the Cargo-produced
# static lib, to localize symbols from Rust and hermit ABI to avoid conflicts.
# Packing a staticlib here just means we have to unpack it later
add_library(tests_runtime STATIC ${RUNTIME_SOURCES})
target_compile_options(tests_runtime PRIVATE ${MEGATON_LIB_GENERATED_CXX_FLAGS} -fPIE)
target_include_directories(tests_runtime PRIVATE
    "${MEGATON_PUBLIC_INCLUDE}"
    "${MEGATON_PRIVATE_INCLUDE}"
    "${CMAKE_CURRENT_SOURCE_DIR}/include"
    "${CMAKE_CURRENT_SOURCE_DIR}/nnsdk/include"
    "${CMAKE_CURRENT_SOURCE_DIR}/nnsdk/lib/gfx/include"
    "${CMAKE_CURRENT_SOURCE_DIR}/nnsdk/lib/nvn/include"
    "${CMAKE_CURRENT_SOURCE_DIR}/nnsdk/lib/nvn/src"
)

target_sources(tests_runtime PRIVATE
    FILE_SET HEADERS
    BASE_DIRS ./
    FILES ${RUNTIME_HEADERS}
)
set_target_properties(tests_runtime PROPERTIES VERIFY_PRIVATE_HEADER_SETS ON)

set(NN_SDK 7.3.2)
add_subdirectory(nnsdk)
target_link_libraries(tests_runtime PRIVATE nnSdk)