// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Megaton contributors
// * * * * *
// This file was taken from the exlaunch project and modified.
// See original license information below
//
// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (c) shadowninja

// crt0.s - C Runtime
// I don't think this is needed, but just here to 
// make sure everything works first.
// Should be trimmed with the elf/reloc stuff if not needed

.section ".text.crt0","ax"

.global __module_start
__module_start:
    .word 0 //  __crt_phase_user_mode_exception
    .word __nx_mod0 - __module_start

    .align 4
    .ascii "~~exlaunch uwu~~"

.section ".text.crt0","ax"
.global _main
.global _init
_init:
b _main

.section ".rodata.mod0","a"

// .hidden __megaton_nx_module_runtime 


.align 2
__nx_mod0:
    .ascii "MOD0"
    // These symbols are defined in the linker script
    .word  __dynamic_start__         - __nx_mod0
    .word  __bss_start__             - __nx_mod0
    .word  __bss_end__               - __nx_mod0
    .word  __eh_frame_hdr_start__    - __nx_mod0
    .word  __eh_frame_hdr_end__      - __nx_mod0
    // Defined below, in bss, just some spaces for RTLD to write metadata into
    .word  _ZN2nn5rocrt10g_RoModuleE - __nx_mod0

    .section ".bss"
    .balign 0x8   // alignof(nn::ro::detail::RoModule)
_ZN2nn5rocrt10g_RoModuleE:
    .skip   0x200 // sizeof(nn::ro::detail::RoModule) = 0xd0, give some extra space
