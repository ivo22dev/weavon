// Runs one call of the WebAssembly module in a worker thread. A cancel in the
// main thread stops the call with `Worker.terminate()`, because the module
// cannot see a cancel while it runs.

import { parentPort, workerData } from "node:worker_threads";

import { ResultCode, createWeavon } from "../core.mjs";

const { module, operation, request } = workerData;
try {
  const client = await createWeavon(module);
  parentPort.postMessage({ result: client[operation](request) });
} catch (error) {
  parentPort.postMessage({
    error: { message: error?.message ?? String(error), code: error?.code ?? ResultCode.PANIC },
  });
}
