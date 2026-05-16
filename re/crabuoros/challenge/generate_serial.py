#!/usr/bin/env python3
"""
generate_serial.py  —  crabuoros CTF serial generator (author tool, don't ship)

Usage: python generate_serial.py "BtS{your_flag}"

Design:
  - One op_N per flag *position* (same char at different positions = different ops)
  - Each op reads a chained token (runtime global) from __main__, computes a
    flag byte via: byte = ((tok ^ A) * B ^ C + D) & 0xFF, appends to flag
  - The byte depends on the runtime token value, so the compiler cannot
    constant-fold the computation
  - Token chain enforces execution order (getattr / setattr)
  - fin() checks sha256(bytes(flag)) == HARDCODED_HASH
  - Decoy ops also look chained but never appear in the serial

Outputs:
  1. Plain + base64 serial (correct call sequence)
  2. Python op implementations (to adapt into Rust #[pyfunction]s)
  3. Expected hash for fin()
  4. KEEP SECRET: flag, char->op mapping
"""

import sys
import base64
import hashlib
import random

MOD = 2**64
INIT_TOKEN = 0xCAFEBABE_DEADC0DE
DECOY_COUNT = 15

# ── helpers ───────────────────────────────────────────────────────────────────


def _rng(seed: int) -> random.Random:
    return random.Random(seed ^ 0xC0FFEE_DEADBEEF)


def make_constants(op_idx: int, char_ord: int, tok: int):
    """
    Deterministic constants for op_idx encoding char_ord, given runtime tok.

    byte = ((tok ^ A) * B ^ C + D) & 0xFF == char_ord
    A, B, C are random; D's low byte is derived to hit the target.
    E is for token chain propagation: next_tok = tok ^ E.
    """
    r = _rng(op_idx)
    const_a = r.randint(1, MOD - 1)
    const_b = r.randint(1, MOD - 1) | 1  # odd for visual complexity
    const_c = r.randint(0, MOD - 1)
    # Derive D so that ((tok ^ A) * B ^ C + D) & 0xFF == char_ord
    partial = (((tok ^ const_a) * const_b) % MOD) ^ const_c
    d_low = (char_ord - partial) & 0xFF
    const_d = (r.randint(0, (1 << 56) - 1) << 8) | d_low
    # Token chain mutation constant
    const_e = r.randint(0, MOD - 1)
    # Verify
    result = (partial + const_d) % MOD
    assert result & 0xFF == char_ord, f"bug: got {result & 0xFF} expected {char_ord}"
    return const_a, const_b, const_c, const_d, const_e


def make_decoy_constants(op_idx: int):
    """Constants for decoy ops (no meaningful character encoding)."""
    r = _rng(op_idx ^ 0xDEAD_FACE)
    const_a = r.randint(1, MOD - 1)
    const_b = r.randint(1, MOD - 1) | 1
    const_c = r.randint(0, MOD - 1)
    const_d = r.randint(0, MOD - 1)
    const_e = r.randint(0, MOD - 1)
    return const_a, const_b, const_c, const_d, const_e


def token_name(seed: int) -> str:
    """Obfuscated global name for a chain token."""
    r = _rng(seed + 0xABCDEF_012345)
    return f"_x{r.randint(0x10000, 0xFFFFFFF):07x}"


def compute_byte(tok: int, const_a: int, const_b: int, const_c: int, const_d: int) -> int:
    return (((((tok ^ const_a) * const_b) % MOD) ^ const_c) + const_d) % MOD & 0xFF


def flag_to_hash(flag: str) -> str:
    return hashlib.sha256(flag.encode()).hexdigest()


# ── serial generation ─────────────────────────────────────────────────────────


def generate_serial(flag: str, pos_to_op: list[int]) -> str:
    lines = ["import drm", "drm.init()"]
    for pos in range(len(flag)):
        lines.append(f"drm.op_{pos_to_op[pos]}()")
    lines.append("result = drm.fin()")
    return "\n".join(lines)


# ── Python op implementations (to be adapted to Rust) ────────────────────────


def generate_op_code(
    flag: str, pos_to_op: list[int], decoy_indices: list[int], expected_hash: str
) -> str:
    chain_len = len(flag) + 1
    tok_names = [token_name(i * 0x31337 + 7) for i in range(chain_len)]

    lines = [
        "# ── Python op implementations ── adapt each to a Rust #[pyfunction] ──",
        "# Pattern: each op computes a flag byte from tok (runtime) + constants",
        "#   byte = ((tok ^ A) * B ^ C + D) & 0xFF",
        "",
        "MOD = 2**64",
        f"INIT_TOKEN = {hex(INIT_TOKEN)}",
        "",
    ]

    # init()
    lines.append(f"""def init():
    \"\"\"Reset state. Must be called first.\"\"\"
    import __main__ as m
    m.flag = []
    m.{tok_names[0]} = INIT_TOKEN
""")

    # Simulate token chain to derive constants correctly
    tok = INIT_TOKEN

    # Real ops — one per flag position
    for pos, ch in enumerate(flag):
        op_idx = pos_to_op[pos]
        a, b, c, d, e = make_constants(op_idx, ord(ch), tok)
        read_tok = tok_names[pos]
        write_tok = tok_names[pos + 1]
        lines.append(f"""def op_{op_idx}():
    \"\"\"Position {pos} in chain.\"\"\"
    import __main__ as m
    tok = getattr(m, '{read_tok}')          # prerequisite — AttributeError if out of order
    byte_val = (((tok ^ {hex(a)}) * {hex(b)} % MOD) ^ {hex(c)}) + {hex(d)}) % MOD & 0xFF
    m.flag.append(byte_val)
    setattr(m, '{write_tok}', tok ^ {hex(e)})
""")
        tok = (tok ^ e) % MOD

    # Decoy ops — plausible-looking chains that dead-end
    for i, op_idx in enumerate(decoy_indices):
        a, b, c, d, e = make_decoy_constants(op_idx)
        decoy_read = token_name(op_idx * 11 + 0xBEEF)
        decoy_write = token_name(op_idx * 11 + 0xFACE)
        lines.append(f"""def op_{op_idx}():
    import __main__ as m
    tok = getattr(m, '{decoy_read}')
    byte_val = (((tok ^ {hex(a)}) * {hex(b)} % MOD) ^ {hex(c)}) + {hex(d)}) % MOD & 0xFF
    m.flag.append(byte_val)
    setattr(m, '{decoy_write}', tok ^ {hex(e)})
""")

    # fin()
    lines.append(f"""def fin():
    import __main__ as m, hashlib
    h = hashlib.sha256(bytes(m.flag)).hexdigest()
    return h == "{expected_hash}"
""")

    return "\n".join(lines)


# ── Rust #[pyfunction] generation ────────────────────────────────────────────


def generate_rust_code(
    flag: str, pos_to_op: list[int], decoy_indices: list[int], expected_hash: str
) -> str:
    chain_len = len(flag) + 1
    tok_names = [token_name(i * 0x31337 + 7) for i in range(chain_len)]

    all_fn_names = ["init", "fin"] + [
        f"op_{pos_to_op[pos]}" for pos in range(len(flag))
    ]
    all_fn_names += [f"op_{idx}" for idx in decoy_indices]

    lines = [
        "// ── paste these functions outside the `mod crab { }` block ──",
        '// Cargo.toml: add  sha2 = "0.10"  under [dependencies]',
        "",
    ]

    # init()
    lines.append(
        f"#[pyfunction]\n"
        f"pub fn init(py: Python<'_>) -> PyResult<()> {{\n"
        f'    let main = PyModule::import(py, "__main__")?;\n'
        f"    let empty_list = pyo3::types::PyList::empty(py);\n"
        f'    main.setattr("flag", empty_list)?;\n'
        f'    main.setattr("{tok_names[0]}", {hex(INIT_TOKEN)}u64)?;\n'
        f"    Ok(())\n"
        f"}}\n"
    )

    # fin()
    lines.append(
        f"#[pyfunction]\n"
        f"pub fn fin(py: Python<'_>) -> PyResult<bool> {{\n"
        f"    use sha2::{{Sha256, Digest}};\n"
        f'    let main = PyModule::import(py, "__main__")?;\n'
        f'    let buf: Vec<u8> = main.getattr("flag")?.extract()?;\n'
        f'    let hash = format!("{{:x}}", Sha256::digest(&buf));\n'
        f'    Ok(hash == "{expected_hash}")\n'
        f"}}\n"
    )

    # Simulate token chain to derive constants correctly
    tok = INIT_TOKEN

    # Real op_N functions
    for pos, ch in enumerate(flag):
        op_idx = pos_to_op[pos]
        a, b, c, d, e = make_constants(op_idx, ord(ch), tok)
        read_tok = tok_names[pos]
        write_tok = tok_names[pos + 1]
        lines.append(
            f"#[pyfunction]\n"
            f"pub fn op_{op_idx}(py: Python<'_>) -> PyResult<()> {{\n"
            f'    let main = PyModule::import(py, "__main__")?;\n'
            f'    let tok: u64 = main.getattr("{read_tok}")?.extract()?;\n'
            f"    let byte_val: u64 = ((tok ^ {hex(a)}u64).wrapping_mul({hex(b)}u64) ^ {hex(c)}u64).wrapping_add({hex(d)}u64) & 0xFF;\n"
            f'    let buf = main.getattr("flag")?;\n'
            f'    buf.call_method1("append", (byte_val,))?;\n'
            f'    main.setattr("{write_tok}", tok ^ {hex(e)}u64)?;\n'
            f"    Ok(())\n"
            f"}}\n"
        )
        tok = (tok ^ e) % MOD

    # Decoy op_N functions
    for op_idx in decoy_indices:
        a, b, c, d, e = make_decoy_constants(op_idx)
        decoy_read = token_name(op_idx * 11 + 0xBEEF)
        decoy_write = token_name(op_idx * 11 + 0xFACE)
        lines.append(
            f"#[pyfunction]\n"
            f"pub fn op_{op_idx}(py: Python<'_>) -> PyResult<()> {{\n"
            f'    let main = PyModule::import(py, "__main__")?;\n'
            f'    let tok: u64 = main.getattr("{decoy_read}")?.extract()?;\n'
            f"    let byte_val: u64 = ((tok ^ {hex(a)}u64).wrapping_mul({hex(b)}u64) ^ {hex(c)}u64).wrapping_add({hex(d)}u64) & 0xFF;\n"
            f'    let buf = main.getattr("flag")?;\n'
            f'    buf.call_method1("append", (byte_val,))?;\n'
            f'    main.setattr("{decoy_write}", tok ^ {hex(e)}u64)?;\n'
            f"    Ok(())\n"
            f"}}\n"
        )

    # Registration block for check_serial_code()
    lines.append(
        "// ── replace the existing add_function calls in check_serial_code() with these ──"
    )
    for fn_name in all_fn_names:
        lines.append(
            f"drm_module.add_function(wrap_pyfunction!(super::{fn_name}, &drm_module)?)?;"
        )

    return "\n".join(lines)


# ── main ──────────────────────────────────────────────────────────────────────


def main():
    # if len(sys.argv) < 2:
    #     print(f'Usage: {sys.argv[0]} "BtS{{your_flag}}"', file=sys.stderr)
    #     sys.exit(1)

    flag = open("flag.txt").read()
    n_real = len(flag)
    n_total = n_real + DECOY_COUNT

    # Shuffle op indices: positions 0..n_real-1 get real ops, rest are decoys
    op_pool = list(range(1, n_total + 1))
    random.shuffle(op_pool)
    pos_to_op = op_pool[:n_real]  # one per flag position
    decoy_indices = op_pool[n_real:]

    # Compute expected hash (hash of the flag bytes directly)
    expected_hash = flag_to_hash(flag)

    # Outputs
    serial_plain = generate_serial(flag, pos_to_op)
    serial_b64 = base64.b64encode(serial_plain.encode()).decode()
    op_code = generate_op_code(flag, pos_to_op, decoy_indices, expected_hash)
    rust_code = generate_rust_code(flag, pos_to_op, decoy_indices, expected_hash)

    sep = "=" * 68
    print(f"{sep}\nPLAIN serial (what the correct input decodes to):\n{sep}")
    print(serial_plain)
    print(f"\n{sep}\nBASE64 serial (paste into the game as the serial code):\n{sep}")
    print(serial_b64)
    print(f"\n{sep}\nExpected hash — hardcode this in fin() in Rust:\n{sep}")
    print(expected_hash)
    print(f"\n{sep}\nPython op implementations (reference / testing):\n{sep}")
    print(op_code)
    print(f"\n{sep}\nRust #[pyfunction]s — paste into lib.rs:\n{sep}")
    print(rust_code)

    print(f"\n{sep}")
    print("KEEP SECRET — do not ship or commit the following:")
    print(sep)
    print(f"Flag: {flag}")
    print("Pos -> op mapping:")
    for pos, op_idx in enumerate(pos_to_op):
        print(f"  position {pos:3d}  char={repr(flag[pos])}  op_{op_idx}")

    print("\nFlag recovery formula for solvers:")
    print("  byte = ((tok ^ A) * B ^ C + D) & 0xFF  (per op, in chain order)")
    print("  tok chain: init_tok -> tok ^ E_0 -> tok ^ E_1 -> ...")


if __name__ == "__main__":
    main()
