# Rust std Support for ESP32-S3 on NuttX

## Overview

This document describes the changes required to enable full Rust standard library (`std`) support on ESP32-S3 (Xtensa architecture) running NuttX RTOS.

### What Works

| Feature | Status |
|---------|--------|
| `Vec`, `String`, `Box`, `Arc`, `Rc` | Working |
| `HashMap`, `BTreeMap` | Working |
| `std::thread` (spawn, join) | Working |
| `std::time` (Instant, Duration) | Working |
| `std::io` (stdin, stdout, read_line) | Working |
| `std::sync` (Mutex, AtomicBool, etc.) | Working |
| Native `println!` macro | Working |

### Binary Size

| Build | Static Library | Flash Image |
|-------|----------------|-------------|
| Release (optimized) | ~536 KB | ~204 KB |

---

## Upstream Changes Required

### 1. Target Specification (New File)

**File:** `nuttx-apps/tools/xtensa-esp32s3-nuttx-elf.json`

```json
{
  "llvm-target": "xtensa-none-elf",
  "data-layout": "e-m:e-p:32:32-v1:8:8-i64:64-i128:128-n32",
  "arch": "xtensa",
  "target-pointer-width": "32",
  "target-endian": "little",
  "target-c-int-width": "32",
  "target-family": ["unix"],
  "os": "nuttx",
  "env": "",
  "vendor": "espressif",
  "linker-flavor": "gcc",
  "linker": "xtensa-esp32s3-elf-gcc",
  "executables": false,
  "cpu": "esp32s3",
  "max-atomic-width": 32,
  "atomic-cas": true,
  "panic-strategy": "abort",
  "relocation-model": "static",
  "emit-debug-gdb-scripts": false,
  "has-thread-local": false
}
```

#### Critical Settings Explained

| Setting | Value | Purpose |
|---------|-------|---------|
| `target-family` | `["unix"]` | **CRITICAL:** Enables `#[cfg(unix)]` in libc crate, which gates the NuttX bindings |
| `os` | `"nuttx"` | Selects NuttX-specific code paths in Rust std |
| `has-thread-local` | `false` | Disables native TLS (Xtensa/NuttX uses pthread-key TLS instead) |
| `panic-strategy` | `"abort"` | No unwinding support on embedded targets |

### 2. Build System Update

**File:** `nuttx-apps/tools/Rust.mk`

#### Change 1: Enable std for Xtensa

```makefile
# Before:
ifeq ($(CONFIG_ARCH_XTENSA),y)
  CARGO_CMD = cargo +esp
  RUST_BUILD_STD = -Zbuild-std=core,alloc
endif

# After:
ifeq ($(CONFIG_ARCH_XTENSA),y)
  CARGO_CMD = cargo +esp
  RUST_BUILD_STD = -Zbuild-std=std,panic_abort
endif
```

#### Change 2: Add target JSON selection

```makefile
define RUST_TARGET_TRIPLE
$(or \
  $(and $(CONFIG_ARCH_CHIP_ESP32S3), \
    $(APPDIR)/tools/xtensa-esp32s3-nuttx-elf.json \
  ), \
  ... existing target definitions ...
)
endef
```

### 3. Example Applications

Two example applications demonstrate Rust std on NuttX:

#### hello (Simple Demo)

**File:** `nuttx-apps/examples/rust/hello/src/lib.rs`

A minimal example showing basic std features:

```rust
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn hello_rust_cargo_main(_argc: i32, _argv: *const *const u8) -> i32 {
    println!("Hello from Rust std on NuttX!");

    let numbers: Vec<i32> = (1..=5).collect();
    println!("Vec: {:?}", numbers);

    let mut map = HashMap::new();
    map.insert("language", "Rust");
    println!("HashMap: {:?}", map);

    0
}
```

**Config:** `CONFIG_EXAMPLES_HELLO_RUST_CARGO`
**Command:** `hello_rust_cargo`

#### std_demo (Comprehensive Demo)

**File:** `nuttx-apps/examples/rust/std_demo/src/lib.rs`

A comprehensive demo with:
- Memory profiling of std features (Vec, String, HashMap, Arc, etc.)
- Interactive thread spawning/termination
- Heap statistics display

**Config:** `CONFIG_EXAMPLES_RUST_STD_DEMO`
**Command:** `rust_std_demo`
**Stack size:** 8192 bytes (required for threading)

**Note:** Only enable ONE of these examples at a time due to duplicate std symbol conflicts.

---

## NuttX Kernel Configuration

The following kernel options must be enabled:

```kconfig
# Required for libc type compatibility
CONFIG_SYSTEM_TIME64=y       # 64-bit time_t (libc expects i64)
CONFIG_FS_LARGEFILE=y        # 64-bit off_t (libc expects i64)

# Required for Rust TLS (Thread-Local Storage)
CONFIG_TLS_NELEM=8           # Number of TLS keys (Rust needs ~4-6)
CONFIG_TLS_NCLEANUP=4        # TLS destructor callbacks

# Required for HashMap random state
CONFIG_DEV_URANDOM=y         # Provides arc4random_buf()
```

### TLS Configuration Details

Rust std uses Thread-Local Storage for:
- `stdout` lock state
- HashMap random seed caching
- Thread-local panic state

If `TLS_NELEM` is too low (default is often 4), you may see:
- No output on first program run
- Hangs at `stdout.lock()`
- HashMap initialization failures

**Recommendation:** Set `CONFIG_TLS_NELEM=8` or higher.

---

## Toolchain Dependencies

### Required Components

| Component | Version | Purpose |
|-----------|---------|---------|
| ESP Rust toolchain | `esp` channel | Xtensa LLVM backend |
| Rust nightly | `-Zbuild-std` | Build std from source |
| libc crate | >= 0.2.160 | Contains NuttX bindings |
| ESP-IDF | v5.x | Provides `xtensa-esp32s3-elf-gcc` |

### Installation

```bash
# Install ESP Rust toolchain
curl -LsSf https://raw.githubusercontent.com/esp-rs/espup/main/install.sh | sh
source ~/export-esp.sh

# Verify installation
rustup run esp rustc --version
cargo +esp --version

# Install ESP-IDF (for linker)
# Follow: https://docs.espressif.com/projects/esp-idf/en/latest/esp32s3/get-started/
```

### Manual Build Command

```bash
cd nuttx-apps/examples/rust/hello
cargo +esp build --release \
  -Zbuild-std=std,panic_abort \
  -Zbuild-std-features=panic_immediate_abort \
  --target /path/to/xtensa-esp32s3-nuttx-elf.json
```

---

## No Upstream Changes Required

These components already have the necessary support:

| Component | Status |
|-----------|--------|
| **rust-lang/libc** | NuttX bindings exist since v0.2.160 (`src/unix/nuttx/mod.rs`) |
| **NuttX kernel** | Uses existing POSIX APIs (pthread, malloc, etc.) |
| **esp-rs/rust** | Standard Xtensa toolchain works without modification |

---

## Architecture

```
+-------------------------------------------------------------+
|                    Rust Application                          |
|                  (examples/rust/hello)                       |
+-------------------------------------------------------------+
|                    Rust std Library                          |
|            (built from source via -Zbuild-std)               |
+-------------------------------------------------------------+
|                    rust-lang/libc 0.2.180                    |
|          (NuttX bindings in src/unix/nuttx/mod.rs)           |
+-------------------------------------------------------------+
|                      NuttX RTOS                              |
|    (pthread, malloc, file I/O, networking, arc4random)       |
+-------------------------------------------------------------+
|                    ESP32-S3 Hardware                         |
|                    (Xtensa LX7 CPU)                          |
+-------------------------------------------------------------+
```

---

## Known Limitations

### Only One Rust std Example at a Time

When linking multiple Rust static libraries that use std, you may encounter duplicate symbol errors like:

```
multiple definition of `std::panicking::EMPTY_PANIC'
```

This occurs because each Rust static library includes its own copy of std. **Only enable one Rust std example at a time** in the NuttX configuration.

For example, enable either `CONFIG_EXAMPLES_HELLO_RUST_CARGO` OR `CONFIG_EXAMPLES_RUST_STD_DEMO`, but not both simultaneously.

---

## Troubleshooting

### Error: "no `arc4random_buf` in the root"

**Cause:** `target-family` missing from target JSON.

**Fix:** Add `"target-family": ["unix"]` to the target JSON.

### Error: "undefined reference to `arc4random_buf`"

**Cause:** NuttX random device not enabled.

**Fix:** Enable `CONFIG_DEV_URANDOM=y` in NuttX config.

### Error: "undefined reference to `...@TPOFF`"

**Cause:** Native TLS enabled but not supported on Xtensa/NuttX.

**Fix:** Set `"has-thread-local": false` in target JSON.

### No output on first run / stdout hangs

**Cause:** Insufficient TLS keys configured.

**Fix:** Increase `CONFIG_TLS_NELEM` to 8 and `CONFIG_TLS_NCLEANUP` to 4.

### Error: "time_t size mismatch" or "off_t size mismatch"

**Cause:** NuttX type sizes don't match libc expectations.

**Fix:** Enable `CONFIG_SYSTEM_TIME64=y` and `CONFIG_FS_LARGEFILE=y`.

---

## PR Checklist

### apache/nuttx-apps

- [ ] Add `tools/xtensa-esp32s3-nuttx-elf.json`
- [ ] Update `tools/Rust.mk` for std support
- [ ] Update `examples/rust/hello/` - simple std demo
- [ ] Add `examples/rust/std_demo/` - comprehensive demo with memory profiling
- [ ] Add documentation (`RUST_STD_ESP32S3_IMPLEMENTATION.md`)

### apache/nuttx

- [ ] Update board defconfigs to include TLS settings
- [ ] Document Rust std requirements in board README

---

## References

- [NuttX Rust Documentation](https://nuttx.apache.org/docs/latest/guides/rust.html)
- [rust-lang/libc NuttX bindings](https://github.com/rust-lang/libc/blob/main/src/unix/nuttx/mod.rs)
- [esp-rs/rust](https://github.com/esp-rs/rust) - ESP Rust fork with Xtensa support
- [espup](https://github.com/esp-rs/espup) - ESP Rust toolchain installer

---

## Key Insight

The **critical discovery** enabling this work was that `"target-family": ["unix"]` must be present in the target JSON specification. Without this setting:

1. The libc crate's `#[cfg(unix)]` guards don't match
2. The NuttX bindings under `src/unix/nuttx/` are not compiled
3. Rust std fails to build with missing type errors

The NuttX bindings in upstream libc (v0.2.160+) are complete and require no modification. The only requirement is proper target configuration to activate them.
