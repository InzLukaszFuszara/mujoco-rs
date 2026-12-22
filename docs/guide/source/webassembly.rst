.. _webassembly_build:

=============================
WebAssembly (Emscripten)
=============================

MuJoCo-rs can be compiled to `WebAssembly <https://webassembly.org/>`_ via
`Emscripten <https://emscripten.org/>`_, allowing simulations to run under Node.js.
**Rendering and visualization are not currently supported --- only headless (physics-only) execution is available.**

.. note::

    Only the ``wasm32-unknown-emscripten`` Rust target is supported.
    Rendering and visualization features are **not** available for this target.


.. _wasm_prerequisites:

Additional prerequisites for MuJoCo-rs
========================================

In addition to the emsdk prerequisites described in MuJoCo's
`WebAssembly bindings README
<https://github.com/google-deepmind/mujoco/blob/4.2.0/wasm/README.md#prerequisites>`_,
which pins emsdk 4.0.10, you need:

1. **Rust wasm32-unknown-emscripten target**

   ::

       rustup target add wasm32-unknown-emscripten

2. **MuJoCo-rs repository** (see :ref:`static_linking`).

.. note::

    Emscripten's tools (``emcc``, ``emcmake``, ...) must be on your ``PATH`` before building.
    After installing emsdk, activate it in each shell session with
    ``source /path/to/emsdk/emsdk_env.sh`` (see the
    `emsdk documentation <https://emscripten.org/docs/getting_started/downloads.html>`_).
    Without this step the ``emcmake`` commands below fail with "command not found".


.. _wasm_building:

Building MuJoCo
=============================

Use a clone of the official MuJoCo |MUJOCO_VERSION| release as the source directory.
The official unmodified tag is sufficient for WASM --- the patch in ``patches/`` is only
required for native/C++ features.

To clone the official release:

::

    git clone https://github.com/google-deepmind/mujoco.git --branch 4.2.0 --depth 1 mujoco-wasm

Then build:

::

    emcmake cmake -S mujoco-wasm -B mujoco-wasm/build/wasm
    EMCC_CFLAGS="-fwasm-exceptions" cmake --build mujoco-wasm/build/wasm --target mujoco --parallel

``EMCC_CFLAGS="-fwasm-exceptions"`` is required because MuJoCo's ``CMakeLists.txt``
injects ``-fexceptions``, which generates JS-only ``emscripten_longjmp`` calls that are
incompatible with the Rust side.  ``-fwasm-exceptions`` overrides it (last flag wins)
and switches to native WebAssembly exception handling, keeping the ABI consistent with
the Rust crate.

The static archive is written to ``mujoco-wasm/build/wasm/lib/libmujoco.a``.

Then merge the archive into one object file:

::

    cd mujoco-wasm/build/wasm/lib
    EMCC_CFLAGS="-fwasm-exceptions" emcc -r -Wl,--whole-archive libmujoco.a -Wl,--no-whole-archive -o mujoco.o
    rm libmujoco.a
    emar rcs libmujoco.a mujoco.o
    cd -

Without this step the build succeeds, but MuJoCo cannot load OBJ, STL, MSH and MJZ files. Their
decoders register themselves at startup, and the linker removes them from a normal archive.


.. _wasm_rust_build:

Building the Rust crate
=============================

Point ``MUJOCO_STATIC_LINK_DIR`` at the ``lib/`` directory and build with the
Emscripten target.  ``EMCC_CFLAGS`` must match the flag used when building MuJoCo
(see :ref:`wasm_building` for the explanation):

::

    EMCC_CFLAGS="-fwasm-exceptions" \
        MUJOCO_STATIC_LINK_DIR=$(realpath mujoco-wasm/build/wasm/lib) \
        cargo build --example basic --target wasm32-unknown-emscripten

Cargo produces two output artifacts inside
``target/wasm32-unknown-emscripten/debug/examples/``:

- ``basic.js`` --- Emscripten JS glue / loader
- ``basic.wasm`` --- the compiled WebAssembly module


.. _wasm_memory:

Memory growth for complex models
=================================

The Emscripten WASM heap defaults to 16 MB.  Complex models (e.g. many geoms,
tendons, or connected bodies) can exceed this limit during ``mj_compile()``.  MuJoCo's
allocator then reports ``"Could not allocate memory"``, and its default error handler exits
the process; this is not a Rust panic, so it cannot be caught.  Add
``-sALLOW_MEMORY_GROWTH=1`` as a linker argument via ``RUSTFLAGS``:

::

    EMCC_CFLAGS="-fwasm-exceptions" \
        MUJOCO_STATIC_LINK_DIR=$(realpath mujoco-wasm/build/wasm/lib) \
        RUSTFLAGS="-C link-arg=-sALLOW_MEMORY_GROWTH=1" \
        cargo build --example <your_example> --target wasm32-unknown-emscripten


.. _wasm_running:

Running
=============================

Use the Node.js binary bundled with emsdk, or any compatible Node.js >= 16:

::

    NODE_BIN="$(command -v node 2>/dev/null \
        || echo '/path/to/emsdk/node/<version>/bin/node')"
    "$NODE_BIN" target/wasm32-unknown-emscripten/debug/examples/basic.js

Replace ``<version>`` with the directory name found under
``/path/to/emsdk/node/`` (e.g. ``22.16.0_64bit``).

Expected output: ``Step 0`` through ``Step 999``.


Running in a browser
=============================

The repository ships a small browser runner at ``assets/wasm_examples.html``. Copy it next to
the compiled artifacts as ``index.html``, then serve that directory:

::

    cp assets/wasm_examples.html \
        target/wasm32-unknown-emscripten/debug/examples/index.html
    python3 -m http.server 8080 --bind 127.0.0.1 \
        --directory target/wasm32-unknown-emscripten/debug/examples

Open http://127.0.0.1:8080/ and start the ``basic`` example from the page. Reload the page
between two runs, because the Emscripten globals keep the state of the previous run.


.. _wasm_limits:

Limits
=============================

- MuJoCo has no renderer and no user interface in WASM. The functions with the prefixes ``mjr_`` and
  ``mjui_`` are not available.
- The build has no threads, so
  :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>try_new` returns an error.
- :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_write_num_bytes` stops the program,
  because the MuJoCo function does not support 32-bit targets.
