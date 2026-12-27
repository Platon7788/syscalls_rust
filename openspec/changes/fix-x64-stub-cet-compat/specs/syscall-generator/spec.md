## ADDED Requirements

### Requirement: Generated x64 stubs are CET shadow-stack compatible

The x64 MASM stubs emitted by `syscalls-standalone` SHALL NOT overwrite the on-stack return address at any point during stub execution, so that a consumer linked with `/CETCOMPAT` does not raise `FAST_FAIL_CONTROL_INVALID_RETURN_ADDRESS` (`0xc0000409` / subcode `0x39`) when the stub runs on a CPU that implements Intel CET shadow stack.

#### Scenario: CET-enabled consumer calls a stub

- **WHEN** a process linked with `/CETCOMPAT` on a CPU with Intel CET-SS enabled invokes any generated x64 stub
- **THEN** the stub transfers control to the ntdll `syscall; ret` gadget via `jmp r11` without modifying the slot at `[rsp]` on entry, and returns normally through the gadget's `ret` to the original caller

#### Scenario: CET-less host still runs the stub

- **WHEN** the same generated bundle runs on a CPU without CET-SS, or in a process without `/CETCOMPAT`
- **THEN** the stub produces the same NTSTATUS result as before and jumper_randomized still picks a random ntdll `syscall; ret` gadget per call

### Requirement: Generated x64 stubs are IBT-safe indirect-call targets

Every PROC emitted by `syscalls-standalone` into `syscallsstubs.x64.asm` SHALL begin with an `endbr64` instruction, so that the stub remains a valid indirect-branch target under Intel CET's Indirect Branch Tracking (IBT) when a consumer enables it.

#### Scenario: Indirect call to a stub under IBT

- **WHEN** a consumer calls a generated stub through a function pointer (or any indirect `call`/`jmp`) in a process with CET-IBT enforced
- **THEN** the CPU accepts the branch and the stub executes without raising a Control Protection fault
