# fix-x64-stub-cet-compat

## Why

The standalone generator's x64 MASM stubs (`syscalls-standalone/src/emit_asm_x64.rs`) implement Return-Address Spoofing by overwriting `[rsp]` with an ntdll `ret` gadget just before `jmp r11` into an ntdll `syscall; ret` gadget. The CPU shadow stack (SSP) is not updated to match, so the first `ret` inside the ntdll gadget sees `normal_top = ntdll_gadget`, `shadow_top = real_user_ret` and traps with FAST_FAIL (code `0xc0000409`, subcode `0x39` = `FAST_FAIL_CONTROL_INVALID_RETURN_ADDRESS`).

This breaks every consumer linked with `/CETCOMPAT` on a CPU that implements Intel CET-SS (AMD Zen 3+/Intel Tiger Lake+). Reported by E-NxT downstream on AMD Ryzen 9 9950X3D / Windows 10.0.26300; ~10 xipc/xshm test binaries crash on the first syscall through our stub.

The Rust runtime in `lib.rs` is unaffected — it never rewrites the on-stack return address, it just `jmp r11`s into the ntdll gadget which rets directly to the user caller. Shadow stack stays in sync.

## What Changes

- Drop return-address rewriting from the generator's x64 stub, matching the Rust runtime's shape:
  - no `sub rsp, 8`, no `mov [rsp], X_NtdllRetGadget`, no stack-arg shift.
  - `jmp r11` into the ntdll `syscall; ret` gadget still runs; `ret` there returns directly to the original caller.
  - `jumper_randomized` (random choice among ntdll `syscall; ret` gadgets) is preserved.
- Remove the `X_NtdllRetGadget` symbol from the generated `syscalls.c` and `EXTERN` from the generated `syscallsstubs.x64.asm` — no longer referenced.
- Prepend `endbr64` to every generated PROC so stubs remain valid indirect-call targets under CET-IBT when a consumer also enables `/CETCOMPAT`'s IBT policy.
- Update the generator's comment block to describe the new flow and drop the "Return-Address Spoofing" language.

Scope: generator only. `lib.rs` is unchanged. Downstream consumers (xhook bundle) regenerate from the generator.

Tradeoff: loses one anti-forensic layer (kernel-side stack walker during syscall saw `[rsp] = ntdll_gadget`; now sees `[rsp] = real_user_ret`). The `syscall` instruction still runs inside ntdll (via `jmp r11`), so `rip`-based stack walks still see ntdll as the leaf. Alternative schemes considered in design.md.

## Impact

- Affected specs: `syscall-generator` (x64 stub layout requirement; new CET-compat requirement).
- Affected code:
  - `syscalls-standalone/src/emit_asm_x64.rs` — stub codegen.
  - `syscalls-standalone/src/emit_c.rs` — drop `X_NtdllRetGadget` global and its initialization in `X_PopulateSyscallList`.
- Downstream (not in this repo): `D:\GitHub\VsProjects\xhook\syscalls\` regenerated with `cargo run -p syscalls-standalone -- --out <path>`; E-NxT tests re-run to confirm `0xc0000409` is gone.
