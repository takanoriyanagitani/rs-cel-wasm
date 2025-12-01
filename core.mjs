import { readFileSync } from "node:fs";

const wasmPath = "./rs_cel_wasm.wasm";

class ProgramHandle {
  constructor(id, evaluator) {
    this.id = id;
    this.evaluator = evaluator;
  }

  unregister() {
    this.evaluator.unregister(this);
  }
}

export class CelWasmEvaluator {
  constructor(wasmInstance) {
    this.exports = wasmInstance.exports;
    this.memory = this.exports.memory;
    this.enc = new TextEncoder();
    this.dec = new TextDecoder();
  }

  static async init() {
    const wasm = await WebAssembly.instantiate(readFileSync(wasmPath));
    return new CelWasmEvaluator(wasm.instance);
  }

  isRegexEnabled() {
    return this.exports.is_regex_enabled();
  }

  _setContext(context) {
    const json = this.enc.encode(JSON.stringify(context));
    const mem = new Uint8Array(this.memory.buffer);
    const iPtr = this.exports.i_ptr();

    mem.set(json, iPtr);
    this.exports.set_input_len(BigInt(json.length));

    const parseResult = this.exports.parse_input();
    if (!parseResult) {
      throw new Error("Failed to parse context in WASM.");
    }
  }

  compile(expression) {
    const iPtr = this.exports.i_ptr();
    const mem = new Uint8Array(this.memory.buffer);
    const expr = this.enc.encode(expression);
    mem.set(expr, iPtr);

    const programId = this.exports.compile_expr(BigInt(expr.length));
    if (programId === 0) {
      throw new Error(`Failed to compile expression: ${expression}`);
    }
    return new ProgramHandle(programId, this);
  }

  run(programHandle, context) {
    this._setContext(context);

    const evalResultLen = this.exports.eval_compiled(programHandle.id);
    if (evalResultLen < 0) {
      throw new Error("CEL evaluation failed in WASM.");
    }

    const oPtr = this.exports.o_ptr();
    const freshMem = new Uint8Array(this.memory.buffer);
    const evalResultBytes = freshMem.subarray(
      oPtr,
      oPtr + Number(evalResultLen),
    );
    const evalResultStr = this.dec.decode(evalResultBytes);
    return JSON.parse(evalResultStr);
  }

  unregister(programHandle) {
    this.exports.unregister_program(programHandle.id);
  }
}
