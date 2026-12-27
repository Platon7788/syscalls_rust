# Заметки и наблюдения syscalls-rust

- [2026-12-01] Rust 1.100.1 закреплён; минимальная поддерживаемая версия остаётся 1.100.0. Все четыре registry-пакета `syscalls-standalone` уже на последних стабильных версиях: `syn` 3.0.10, `quote` 1.0.47, `proc-macro2` 1.0.107 и `unicode-ident` 1.0.27. У `syscalls` по-прежнему нет внешних зависимостей.

- [2026-10-09] По решению владельца проверки выполняются только локально: `./tests/verify-quality.ps1 -Offline`. GitHub Actions workflow не публикуется. Скрипт проверяет генератор и заголовок; он не подтверждает корректность runtime/syscall ABI.

- [2026-10-08] Authoritative init contract теперь в ARCHITECTURE/PROGRESS: terminal Failed, single-writer UnsafeCell и nonempty/nonfull publication. Исторические записи ниже про static-mut race не описывают текущую реализацию. Сам зависший native call всё ещё непрерываем; SDK budgets ограничивают caller wait.
- [2026-10-08] xhook ранее вручную усилил generated cap guard. При регенерации проверять source diff, не заменять local safety fixes вслепую; guard перенесён в emitter. Это проверка source parity, не downstream deployment.
- [2026-10-08] Различать normal xhook static build и optional /WX/install configurations: vendor HDE warning C4701 и export-set install issue не относятся к исправлению native init и не объявляются исправленными.

- [2026-10-06] Rust 1.99.0 закреплён; единственная registry-зависимость генератора — regex 1.13.1. Runtime syscalls не требует registry-пакетов.


## Архитектура
- [2026-02-07] lib.rs ~57K строк -- автогенерирован из SysWhispers3, не предназначен для ручного редактирования
- [2026-02-07] Каждая из 513 функций содержит inline ASM с уникальной хеш-константой
- [2026-02-07] c-bindings/build.rs парсит lib.rs регулярками -- хрупкий подход, но работает

## Безопасность
- [2026-02-07] JUMPER_RANDOMIZED -- самый продвинутый режим, подменяет return address
- [2026-02-07] Хеш-seed `0xB8A54425` -- менять только если нужна новая уникальная сборка
- [2026-02-07] `static mut SW3_SYSCALL_LIST` -- единственная mutable static, потенциальная data race при первом вызове

## Качество кода
- [2026-02-07] 0 TODO/FIXME/HACK -- чистая кодовая база
- [2026-02-07] error.rs -- единственный модуль с unit тестами (3 теста)
- [2026-02-07] Комментарии на английском, хорошо документированы

## WoW64 поддержка
- [2026-03-14] Полная WoW64 поддержка реализована для всех 513 x86 syscall функций
- [2026-03-14] Runtime-определение WoW64 через `fs:[0xC0]` (Wow64SystemServiceCall)
- [2026-03-14] Критичный момент: dummy return address (push 0) обязателен перед аргументами при вызове WoW64 gate
  - Без dummy: аргументы смещены на 4 байта, вызывает STATUS_ACCESS_VIOLATION
  - ntdll stub делает `call edx`, что само создаёт return addr на стеке -- при прямом вызове gate надо эмулировать это
- [2026-03-14] Две стратегии передачи параметров:
  - ≤4 params: прямые `push {pN}` через `in(reg)` операнды
  - >4 params: массив параметров на стеке, push через `[params_ptr + offset]`
- [2026-03-14] Используется `inlateout("eax")` для закрепления номера syscall в eax (предотвращает конфликт регистров)
- [2026-03-14] ntdll stubs формат: `B8 xx xx xx xx BA yy yy yy yy FF D2 C2 zz 00` (mov eax, SSN; mov edx, addr; call edx; ret N)

## Инфраструктура
- [2026-02-07] Git-репозиторий инициализирован, .gitignore создан
- [2026-02-07] Собранные артефакты (dll, lib, a, exe) исключены через .gitignore
- [2026-02-07] Rust stable -- не требует nightly
- [2026-07-02] `.gitattributes` добавлен: LF в repo, native checkout, .bat/.cmd/.ps1 остаются CRLF -- убирает шум CRLF-warning'ов

## Edition 2024 миграция (2026-07-02)
- [2026-07-02] Оба крейта переведены на edition 2024, MSRV `1.96`. Всё собирается на stable.
- [2026-07-02] Основной риск был -- 83 warning'а от `unsafe_op_in_unsafe_fn` (новый default lint в edition 2024). Решено crate-level `#![allow(...)]` -- см. ADR-13.
- [2026-07-02] `#[unsafe(no_mangle)]` заменил `#[no_mangle]` в 519 генерируемых C wrappers. Изменение в `c-bindings/build.rs` codegen.
- [2026-07-02] `#[unsafe(naked)]`, `#[unsafe(link_section)]` уже использовались с 2026-03. С edition 2024 стали "родными" (без warning'ов).
- [2026-07-02] Downstream verify: IMGUI_NXT, IMGUI_SPF, Auth-Workspace/client-sdk-windows -- собираются чисто. NX_DRV-MOD, PE-Protect, Vex0r -- pre-existing dear-imgui-sys конфликты, к нашим изменениям не относится.

## Экосистема (2026-07-02)
- [2026-07-02] `useful-lib` возвращён на syscalls-rust (был кратко на RSC/SysCalls). Единственная нетривиальность миграции -- snake_case vs PascalCase имён (rsc-runtime использовал `NtClose`, syscalls-rust -- `nt_close`). Решено через алиасы `use syscalls::{nt_close as NtClose, ...}` в `ntsys.rs` модулях -- call-sites в `core.rs` не тронуты.
- [2026-07-02] Другие потребители (IMGUI_NXT, IMGUI_SPF, NX_DRV-MOD, PE-Protect, Vex0r, Auth-Workspace) никогда с syscalls-rust не переезжали.
- [2026-07-02] Сиблинг-репо SysCalls (RSC) удалён локально. git-история на github.com/Platon7788/SysCalls.

## Documentation debt закрыт (2026-07-02)
- [2026-07-02] README.md актуализирован: убран LEGACY-баннер, поправлен toolchain requirement (stable вместо nightly), включена WoW64=True в конфиг.
- [2026-07-02] CLAUDE.md обновлён: снят LEGACY, добавлены edition-2024 conventions, обновлён FFI section (`#[unsafe(no_mangle)]`).
- [2026-07-02] Все файлы в Docs/ приведены в соответствие: PROGRESS, CHANGELOG (v0.2.0), CURRENT_STATE, TODO, DECISIONS (ADR-12/13/14), NOTES (эта запись).

## Standalone C/H/MASM bundle (2026-07-28)
- [2026-07-28] Новый крейт `syscalls-standalone` в workspace -- генерит self-contained drop-in для MSVC-проектов (xhook и др.). Импортирует lib.rs, эмитит `syscalls.h`+`syscalls.c`+`syscallsstubs.x64.asm`+`syscallsstubs.x86.c`+`syscalls.props`+README.
- [2026-07-28] `X`-префикс на всех symbol'ах (`XNtAllocateVirtualMemory`, `X_HANDLE`, `X_NTSTATUS`) -- не конфликтует с `<windows.h>`.
- [2026-07-28] CRT-free: MSVC intrinsics inlined (`_InterlockedCompareExchange`, `__readgsqword`), BSS-only state, ноль CRT-вызовов. Проверено `cl /Zs` без CRT-подключений.
- [2026-07-28] `.props` верифицирован msbuild-прогоном по 4 конфигам (Debug/Release × Win32/x64): x86-стабы компилятся только на Win32, MASM ассемблируется только на x64, реальные syscalls отдают `STATUS_SUCCESS`.
- [2026-07-28] **RAS (Return-Address Spoofing) активирован на x64**: перед `jmp r11` стабы кладут `X_NtdllRetGadget` в `[rsp]`, реальный user_ret_addr сохраняется под ним. Double-ret через ntdll `ret` gadget возвращает управление user-коду. Kernel-side stack walk (ETW-Ti, PsSetCreateProcessNotifyRoutine) видит caller = ntdll, не xhook.dll.
- [2026-07-28] Критичный момент RAS: `sub rsp, 8` для gadget-слота сдвигает kernel-view args 5..N на 8 байт. Компенсируется per-stub копированием (генератор эмитит `mov r10, [rsp+src]; mov [rsp+dst], r10` для N-4 слотов). Использование R10 как scratch безопасно (перезаписывается на `mov r10, rcx` для NT ABI перед jmp).
- [2026-07-28] Init: sentinel `X_COUNT_FAILED (-1)` в Count -- fix для deadlock'а спинящихся losers при init-failure winner'а. Аналогичный фикс сделан и в Rust runtime lib.rs.

## Проверки диагностики и деклараций (2026-10-09)

- Актуальное восстановление: `cargo run -p syscalls-standalone -- --recover <out>`. `.syscalls-writer.lock` — постоянный файл OS-блокировки, `.syscalls-write-lock` — staging с manifest/snapshots. Не удалять lock во время writer/recovery. Предыдущие записи об исключительно ручном восстановлении относятся к старому формату; legacy staging новый recover сохраняет для ручной проверки.
- Полный локальный header gate: `tests/verify-header-layout.ps1` теперь строит Rust layout contracts обоих targets и компилирует заголовок как C11 и C++20. SDK покрывает 12 структур, Rust comparison — все 26 текущих экспортируемых структур.

- После AST-разбора выполняется отдельная проверка `validate.rs`. Неизвестные типы больше не превращаются в opaque pointers автоматически. Для custom --lib это намеренное ужесточение: требуется явный alias либо исправление опечатки. Макросы/внешние модули по-прежнему не раскрываются.

- Regex-парсер заменён syn AST (`syscalls-standalone/src/ast.rs`). Разбираются top-level объявления; макросы и внешние модули не раскрываются, разрешение типов компилятором не выполняется. Поддерживаемые константы: целые литералы, cast, ссылки на константы и скобки. Callback-типы сохраняют прежнее opaque C-представление.

- CLI/файловая публикация: правила входа, staging/rollback и восстановление после прерывания описаны в `syscalls-standalone/README.md`. Откат тестируется с внедрённой ошибкой; атомарность при падении процесса не гарантируется. Ошибки атрибутов теперь возвращаются через Result вместо panic.

- `tests/ntstatus-names.txt` фиксирует соответствия из Windows SDK 10.0.28000.0. Существующие canonical display aliases STATUS_SUCCESS и STATUS_ABANDONED сохранены.
- Проверка layout: `cargo run -p syscalls-standalone -- --out target/quality-bundle`, затем `./tests/verify-header-layout.ps1 -BundleDir target/quality-bundle -OutputDir target/quality-layout`.
- Проверка компилирует только C-заголовок с SDK для x64/x86. Она не подтверждает корректность syscall-обёрток и не запускает их.
- Парсер полей поддерживает только отсутствие атрибутов либо один `cfg(target_arch = "x86"/"x86_64")`; сложные cfg требуют отдельной реализации, а не удаления условия.

## Отложенные улучшения bundle (не в scope этой сессии)
- **Signature diversification** (~2ч): рандомизация NOP-sled'ов и перестановка `push`/`mov` порядка в стабах. Сейчас все 513 стабов -- один скелет с разными hash-константами, легко подписывается AV. Emit-time инъекция junk-instructions решает.
- **x86 RAS** (~4ч): на WoW64 gate уже проксирует через 64-битный gate (kernel-side видит гейт как caller), но native x86 caller виден. Сложнее из-за stdcall stack semantics.
- **HalosGate fallback** (~1ч): если ВСЕ `syscall;ret` gadgets в ntdll замочены -- падаем. Fallback на ntdll wrapper с walk±512 для восстановления syscall number.
- **CI regression tests** (~3ч): GH Actions -- регенерация bundle + compile+run smoke test при каждом изменении lib.rs.

Приоритет расписан на случай столкновения с конкретным EDR. Сейчас baseline достаточен для xhook как утилиты; при переходе в attack-tool режим -- дорисовать по приоритету.
