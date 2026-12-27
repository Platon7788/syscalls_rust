//! Emit `syscallsstubs.x64.asm` — MASM (ml64) PROC per syscall, jumper_randomized.

use crate::parse::Function;
use std::fmt::Write as _;

pub fn emit(functions: &[Function]) -> String {
    let mut w = String::with_capacity(functions.len() * 300);

    w.push_str(HEADER);
    for f in functions {
        emit_stub(&mut w, f);
    }
    w.push_str("END\n");
    w
}

const HEADER: &str = r#";
; X-Syscalls -- MASM (x64) direct-syscall stubs (jumper_randomized)
;
; Auto-generated -- DO NOT EDIT MANUALLY.
;
; Per-stub flow:
;   1. Save arg registers (rcx/rdx/r8/r9) into the caller's shadow space.
;   2. Resolve a random ntdll `syscall; ret` gadget address -> r11.
;   3. Resolve the syscall number -> eax.
;   4. Restore args; `mov r10, rcx` (x64 syscall ABI).
;   5. `jmp r11` -- the gadget's `ret` returns directly to the original caller.
;
; CET: the stub never rewrites [rsp], so the normal stack and the shadow stack
; stay in sync. A consumer linked with /CETCOMPAT on a CPU with Intel CET-SS
; runs the stub without raising FAST_FAIL_CONTROL_INVALID_RETURN_ADDRESS.
; Each PROC starts with `endbr64` so the stub is a valid indirect-branch
; target when CET-IBT is active.

EXTERN X_GetSyscallNumber        : PROC
EXTERN X_GetRandomSyscallAddress : PROC

.code

"#;

fn emit_stub(w: &mut String, f: &Function) {
    let name = format!("X{}", f.pascal);
    let hash = format_hex(f.zw_hash);

    writeln!(w, "{} PROC", name).unwrap();
    // Valid indirect-call landing pad under CET-IBT; no-op without IBT.
    writeln!(w, "    endbr64").unwrap();

    // Save arg registers into caller-provided shadow space.
    writeln!(w, "    mov [rsp + 8],  rcx").unwrap();
    writeln!(w, "    mov [rsp + 10h], rdx").unwrap();
    writeln!(w, "    mov [rsp + 18h], r8").unwrap();
    writeln!(w, "    mov [rsp + 20h], r9").unwrap();

    // Allocate our own frame (shadow + retaddr slot for helpers).
    writeln!(w, "    sub rsp, 28h").unwrap();

    // Resolve syscall gadget -> r11 (jmp target).
    writeln!(w, "    mov ecx, {}", hash).unwrap();
    writeln!(w, "    call X_GetRandomSyscallAddress").unwrap();
    writeln!(w, "    mov r11, rax").unwrap();

    // Resolve syscall number -> eax.
    writeln!(w, "    mov ecx, {}", hash).unwrap();
    writeln!(w, "    call X_GetSyscallNumber").unwrap();

    // Unwind our frame; rsp now points at the caller's return address again.
    writeln!(w, "    add rsp, 28h").unwrap();

    // Restore args 1-4 from caller's shadow space.
    writeln!(w, "    mov rcx, [rsp + 8]").unwrap();
    writeln!(w, "    mov rdx, [rsp + 10h]").unwrap();
    writeln!(w, "    mov r8,  [rsp + 18h]").unwrap();
    writeln!(w, "    mov r9,  [rsp + 20h]").unwrap();

    // x64 syscall ABI: arg1 goes in r10 (rcx is clobbered by SYSCALL).
    writeln!(w, "    mov r10, rcx").unwrap();
    writeln!(w, "    jmp r11").unwrap();
    writeln!(w, "{} ENDP\n", name).unwrap();
}

/// MASM hex literal: `<hex>h`. Leading digit needed if starts with A-F.
fn format_hex(n: u32) -> String {
    let h = format!("{:X}", n);
    if h.chars().next().unwrap().is_ascii_digit() {
        format!("{}h", h)
    } else {
        format!("0{}h", h)
    }
}
