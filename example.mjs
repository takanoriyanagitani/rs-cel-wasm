import { CelWasmEvaluator } from "./core.mjs";
import assert from "node:assert";

async function runTests() {
  console.log("Initializing CEL WASM Evaluator...");
  const evaluator = await CelWasmEvaluator.init();
  console.log("Initialization complete.");

  // --- Test Suite ---
  console.log("\n--- Running Standard Tests ---");
  const testCases = [
    { name: "Simple GT", context: { a: 10 }, expr: "a > 5", expected: true },
    {
      name: "String startsWith",
      context: { b: "hello world" },
      expr: 'b.startsWith("hello")',
      expected: true,
    },
  ];

  if (evaluator.isRegexEnabled()) {
    console.log("Regex support detected, adding regex test.");
    testCases.push(
      {
        name: "Regex matches",
        context: { b: "hello world" },
        expr: "b.matches('^h.*d$')",
        expected: true,
      },
    );
  } else {
    console.log("Regex support not detected, skipping regex test.");
  }

  let failed = 0;
  for (const test of testCases) {
    let program;
    try {
      program = evaluator.compile(test.expr);
      const result = evaluator.run(program, test.context);
      assert.deepStrictEqual(
        result,
        test.expected,
        `Test '${test.name}' failed`,
      );
      console.log(`  [PASS] Test '${test.name}' passed.`);
    } catch (e) {
      console.error(
        `  [FAIL] Test '${test.name}' failed with error: ${e.message}`,
      );
      failed++;
    } finally {
      if (program) {
        program.unregister();
      }
    }
  }

  // --- Program Reuse Test ---
  console.log("\n--- Running Program Reuse Test ---");
  const reuseExpr = "item.price > 100";
  const reuseContexts = [
    { context: { item: { price: 150 } }, expected: true },
    { context: { item: { price: 50 } }, expected: false },
    { context: { item: { price: 200 } }, expected: true },
  ];
  let reuseProgram;
  try {
    console.log(`Compiling expression <${reuseExpr}> once...`);
    reuseProgram = evaluator.compile(reuseExpr);
    for (const test of reuseContexts) {
      const result = evaluator.run(reuseProgram, test.context);
      assert.deepStrictEqual(
        result,
        test.expected,
        `Reuse test with context ${JSON.stringify(test.context)} failed`,
      );
      console.log(
        `  [PASS] Re-used program with context ${
          JSON.stringify(test.context)
        }. Got: ${result}`,
      );
    }
  } catch (e) {
    console.error(
      `  [FAIL] Program reuse test failed with error: ${e.message}`,
    );
    failed++;
  } finally {
    if (reuseProgram) {
      reuseProgram.unregister();
    }
  }

  console.log(`\nTests complete. Failures: ${failed}.`);
  if (failed > 0) {
    process.exit(1);
  }
}

runTests().catch((e) => {
  console.error(e);
  process.exit(1);
});
