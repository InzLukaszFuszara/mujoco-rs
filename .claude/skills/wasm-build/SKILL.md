---
name: wasm-build
description: Build MuJoCo as a WebAssembly static library and run an example under Node.js via Emscripten. Use this when asked to build for WebAssembly / WASM / Emscripten, or to run examples in Node.js.
---

# WebAssembly Build (Emscripten)

Build the official MuJoCo source as a static WebAssembly library, link it with mujoco-rs, and run `examples/basic.rs` under Node.js.

## Prerequisites

- emsdk at `/home/davidhozic/repo/emsdk`.
- `rustup target add wasm32-unknown-emscripten` already done.

---

## Step 1 -- Set up environment

```bash
source /home/davidhozic/repo/emsdk/emsdk_env.sh --no-check
```

The source is a clone of the official MuJoCo repository in `mujoco-wasm/`. Its tag must match
`+mj-X.Y.Z` in `Cargo.toml`. The `mujoco/` submodule holds an older version, so do not use it.

> **Note:** `git clone` is a networked operation. If `mujoco-wasm/` does not exist, ask the user to
> run `git clone https://github.com/google-deepmind/mujoco.git --branch X.Y.Z --depth 1 mujoco-wasm`.

---

## Step 2 -- Configure MuJoCo for WebAssembly

```bash
emcmake cmake -S mujoco-wasm -B mujoco-wasm/build/wasm
```

---

## Step 3 -- Build MuJoCo

MuJoCo's `CMakeLists.txt` adds `-fexceptions` for Emscripten, which uses JS-based
sjlj and generates `emscripten_longjmp` (JS-only). `EMCC_CFLAGS` appends flags to
every emcc invocation after all cmake-managed flags, so `-fwasm-exceptions` overrides
`-fexceptions` (last flag wins) and switches to wasm-native sjlj (`__wasm_longjmp`,
present in the static sysroot).

```bash
EMCC_CFLAGS="-fwasm-exceptions" cmake --build mujoco-wasm/build/wasm --target mujoco --parallel 8
```

`rustc` ignores `+whole-archive` with `emcc`. Merge the archive into one object file, or the linker
removes the OBJ, STL, MSH and MJZ decoders:

```bash
cd mujoco-wasm/build/wasm/lib
EMCC_CFLAGS="-fwasm-exceptions" emcc -r -Wl,--whole-archive libmujoco.a -Wl,--no-whole-archive -o mujoco.o
rm libmujoco.a
emar rcs libmujoco.a mujoco.o
cd -
```

---

## Step 4 -- Build and run the Rust example

```bash
LIB_DIR=$(realpath mujoco-wasm/build/wasm/lib)
EMCC_CFLAGS="-fwasm-exceptions" MUJOCO_STATIC_LINK_DIR="$LIB_DIR" \
    cargo build --example basic --target wasm32-unknown-emscripten

NODE_BIN="$(command -v node 2>/dev/null || echo '/home/davidhozic/repo/emsdk/node/22.16.0_64bit/bin/node')"
"$NODE_BIN" target/wasm32-unknown-emscripten/debug/examples/basic.js
```

Expected output: `Step 0` through `Step 999`.

### Memory growth for complex models

The Emscripten WASM heap defaults to 16 MB. Headless examples that programmatically build
complex models (many geoms, tendons, or connected bodies) can exceed this limit during
`mj_compile()` and panic with `"Could not allocate memory"`. Pass
`-sALLOW_MEMORY_GROWTH=1` together with `-sMAXIMUM_MEMORY=512MB` (to cap unbounded
heap growth) as linker arguments via `RUSTFLAGS`:

```bash
EMCC_CFLAGS="-fwasm-exceptions" MUJOCO_STATIC_LINK_DIR="$LIB_DIR" \
    RUSTFLAGS="-C link-arg=-sALLOW_MEMORY_GROWTH=1 -C link-arg=-sMAXIMUM_MEMORY=512MB" \
    cargo build --example <your_example> --target wasm32-unknown-emscripten
```

---

## Step 5 -- Serve examples in the browser (optional)

`assets/wasm_examples.html` provides a simple browser UI for running WASM examples.
First copy it next to the compiled `.js`/`.wasm` files:

```bash
EXAMPLES_DIR="target/wasm32-unknown-emscripten/debug/examples"
cp assets/wasm_examples.html "$EXAMPLES_DIR/index.html"
```

Then start the HTTP server using the `Bash` tool
(see the `launch-terminal` skill for details):

```bash
python3 -m http.server 8080 --bind 127.0.0.1 \
    --directory target/wasm32-unknown-emscripten/debug/examples
```

Open **http://127.0.0.1:8080/** and click **> Run basic**.
Reload the page (F5) between runs to reset the Emscripten globals cleanly.

To stop the server: `kill <PID>`.

---

## Running natively (without WASM)

Check `Cargo.toml` for the current MuJoCo version (`+mj-X.Y.Z`) and replace `X.Y.Z` below:

```bash
LIB_PATH=$(realpath mujoco-X.Y.Z/lib)
MUJOCO_DYNAMIC_LINK_DIR="$LIB_PATH" LD_LIBRARY_PATH="$LIB_PATH" \
    cargo run --example basic
```
