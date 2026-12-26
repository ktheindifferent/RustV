// SPDX-License-Identifier: GPL-3.0-only
// Run small inputs directly in core/seq/seq.rv. Large ordered groups use the
// compiled copy to avoid copying a growing list or map at every insertion.
function sequenceOperation(vm, name, args, scope, at) {
    if (name === "reserve") {
        // The browser charges storage on each append. Check the whole
        // request before allowing the first callback to run.
        if (args[0] > MAX_ITEMS) return none;
        if (Number(args[0]) * 8 > vm.space) throw new Diagnostic(at, "playground allocation limit reached");
        return some([]);
    }
    const items = args[0];
    if (name === "merge" && items.length + args[1].length > MAX_ITEMS)
        throw new Diagnostic(at, "collection is too large for the playground");
    const mode = name === "unique" || name === "unique_by" ? 0 :
        name === "count_by" ? 1 : name === "group_by" ? 2 : -1;
    if (mode < 0 || items.length < 64) return;

    // Call the checked callback exactly once per item, in source order.
    // A callback may itself use the SDK request buffer, so finish all
    // callbacks and comparisons before writing to WebAssembly memory.
    const key = scope.lookup("key")?.value;
    vm.tick(at, items.length * 2);
    vm.allocate(at, items.length * 32);
    const ordered = items.map((item, i) => {
        const value = key ? key(item) : item;
        checkOrdered(vm, value, at);
        return {value, i};
    });
    ordered.sort((a, b) => compare(vm, a.value, b.value, at));
    const labels = [], ranks = new Uint16Array(items.length);
    for (const {value, i} of ordered) {
        if (!labels.length || compare(vm, labels.at(-1), value, at)) labels.push(value);
        ranks[i] = labels.length - 1;
    }

    const wasm = vm.wasm;
    const ptr = wasm.sdk_request(ranks.byteLength);
    const input = new DataView(wasm.memory.buffer, ptr, ranks.byteLength);
    ranks.forEach((rank, i) => input.setUint16(2 * i, rank, true));
    const size = wasm.sequence_groups(mode);
    const expected = labels.length + (mode === 2 ? items.length : 0);
    if (size !== 2 * expected) throw new Diagnostic(at, "invalid sequence response");
    const out = new DataView(wasm.memory.buffer, wasm.sdk_response(), size);
    let offset = 0;
    const read = () => {
        const value = out.getUint16(offset, true);
        offset += 2;
        return value;
    };
    if (mode === 0) return vm.track(Array.from(labels, () => items[read()]), at);
    const groups = labels.map(label => {
        const n = read();
        if (mode === 1) return [label, BigInt(n)];
        const group = vm.track(new Array(n), at);
        for (let i = 0; i < n; i++) group[i] = items[read()];
        return [label, group];
    });
    return vm.track(new OrderedMap(groups), at);
}
