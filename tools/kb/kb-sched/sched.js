// The practice scheduler (kb-sched built for WebAssembly), for the study
// site and for Node. `plan(input)` takes and returns the same JSON as
// `kb_sched::plan_json` (see src/lib.rs).
//
//   const scheduler = await loadScheduler(new URL("kb_sched.wasm", import.meta.url));
//   const plan = scheduler.plan({ today: "2026-12-13", items, units, events });

export async function loadScheduler(source) {
  const bytes = source instanceof ArrayBuffer || ArrayBuffer.isView(source) ? source : await (await fetch(source)).arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const { memory, kb_alloc, kb_plan, kb_free } = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  return {
    plan(input) {
      const data = encoder.encode(JSON.stringify(input));
      const pointer = kb_alloc(data.length);
      new Uint8Array(memory.buffer, pointer, data.length).set(data);
      const packed = kb_plan(pointer, data.length); // takes the input buffer back
      const address = Number(packed >> 32n);
      const length = Number(packed & 0xffffffffn);
      const text = decoder.decode(new Uint8Array(memory.buffer, address, length));
      kb_free(address, length);
      const result = JSON.parse(text);
      if (result.error) throw new Error(result.error);
      return result;
    },
  };
}
