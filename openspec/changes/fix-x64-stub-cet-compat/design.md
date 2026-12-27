# Design

## Constraint

On a CPU with Intel CET-SS, in a process linked with `/CETCOMPAT` (Windows enforces shadow-stack checks):
- Every `ret` compares `[rsp]` with `*(SSP)`. On mismatch Windows raises `STATUS_STACK_BUFFER_OVERRUN` (`0xc0000409`) with `FAST_FAIL_CONTROL_INVALID_RETURN_ADDRESS` (subcode `0x39`).
- User-mode shadow-stack primitives are limited: `incsspq rN` advances SSP (pops N entries, no-op without CET), `rdsspq` reads SSP, `rstorssp`/`saveprevssp` swap stacks, `wrss` writes but requires MSR enablement that is normally off.
- The current stub rewrites `[rsp]` to an ntdll `ret` gadget, then `jmp`s to an ntdll `syscall; ret`. The `ret` after `syscall` sees the rewritten `[rsp]` vs an unchanged SSP → fault.

## Invariant that must hold

At every `ret` instruction reached by the stub (including the `ret` inside the ntdll `syscall; ret` gadget, and the subsequent `ret` in the ntdll `ret` gadget if any), the top of the normal stack must equal the top of the shadow stack.

## Options considered

### A. Drop return-address spoofing (chosen)

Match the Rust runtime (`lib.rs`): stub resolves the syscall number and the ntdll `syscall; ret` gadget, restores args, `mov r10, rcx`, `jmp r11`. The `ret` inside the gadget returns directly to the original caller; both stacks have the same user-ret on top.

- Correctness: identical in shape to `lib.rs`, which is proven CET-safe in production for every Rust consumer.
- Anti-forensic:
  - Preserved: `syscall` executes at an unpredictable address inside ntdll (jumper_randomized).
  - Lost: kernel-side stack walkers that read `[rsp]` during the syscall now see `real_user_ret` instead of `X_NtdllRetGadget`. The `rip`-based frame still anchors in ntdll, so `RtlCaptureStackBackTrace`-style walks from `rip` continue to show ntdll as the leaf; only walks that specifically read `[rsp]` recover the user caller.
- Complexity: strictly less than today.

### B. Inline-syscall + SSP manipulation

Replace `jmp r11` with an inline `syscall` in our stub. Save real return in a callee-saved reg, put the gadget in `[rsp]` (for kernel-side observers), `syscall`, pop the gadget, `incsspq 1` to discard SSP's user-ret entry, push the saved real return, `ret`.

- Correctness: requires precise SSP accounting. Clobbers a callee-saved reg (must save/restore). Any exception between the SSP advance and the subsequent push would leave the process with misaligned shadow stack — unrecoverable.
- Anti-forensic:
  - Preserved: `[rsp]` points at the ntdll gadget during the syscall.
  - Lost: `rip` is in our stub during the syscall (not inside ntdll), and jumper randomization no longer influences where `syscall` actually executes — we always execute it at the same address inside each stub.
- Complexity: higher. The saved-reg contract changes the stub's register usage and needs careful testing on both CET-on and CET-off hosts.

Net: B trades jumper randomization for a slightly stronger `[rsp]` property. Not a clear win, and higher risk.

### C. Shadow-stack swap via `rstorssp`

Allocate a scratch shadow stack per thread, swap into it before RAS, swap back after the double-ret. Too invasive for the anti-forensic gain; requires `MAP_SHADOW_STACK`-equivalent allocation and OS cooperation; rejected.

### D. Runtime branch on CET-SS state

Query `GetProcessMitigationPolicy(ProcessUserShadowStackPolicy)` once during init; pick scheme A or the current scheme accordingly. Keeps RAS on legacy hardware.

- Correctness: branch per stub (or per init) is cheap.
- Anti-forensic: full on legacy hardware, degraded on modern hardware.
- Complexity: a conditional branch per stub plus a runtime flag, two codepaths to keep green. The target consumer (E-NxT) runs exclusively on modern hardware, so the legacy branch would be unreachable there and only benefits other downstream.

Deferred — can be added later on top of A if a downstream needs legacy anti-forensic parity.

## Chosen: A

A unblocks the reported crash with the smallest, lowest-risk change, aligned with the Rust runtime's already-shipping behavior. The anti-forensic loss is bounded (jumper_randomized preserved, `rip` anchored in ntdll) and can be strengthened later via option D without reworking A.

## IBT defensiveness

Independently of SS, Intel CET's Indirect Branch Tracking (IBT) traps an indirect `call`/`jmp` to a target whose first byte is not `endbr64`. `/CETCOMPAT` currently binds SS only, but future Windows policies may enable IBT by default for CET-compatible binaries. The generated stubs are `call`ed indirectly by some consumers (e.g., through function pointers). Prefix each generated PROC with `endbr64` (4 bytes, no-op without IBT) — cheap insurance, no observable cost.

## Non-goals

- `lib.rs` runtime: already CET-safe, no changes.
- x86 / WoW64 stubs: no shadow stack on WoW64, no changes.
- Downstream regeneration: documented in tasks but performed by the consumer (xhook), not in this repo.
