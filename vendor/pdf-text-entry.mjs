import { getDocument } from 'pdfjs-dist/build/pdf.mjs';
import { WorkerMessageHandler } from 'pdfjs-dist/build/pdf.worker.mjs';

// Register the local worker implementation for offline file:// and WebView access.
globalThis.pdfjsWorker = { WorkerMessageHandler };

globalThis.flowDeskPdfText = async function (bytes, limit) {
  const task = getDocument({
    data: bytes.slice(),
    disableWorkerRendering: true,
    enableXfa: false,
    isEvalSupported: false,
    useWasm: false,
    verbosity: 0,
  });
  try {
    const pdf = await task.promise;
    const pages = [];
    let remaining = limit;
    for (let number = 1; number <= pdf.numPages && number <= 150 && remaining > 0; number++) {
      const page = await pdf.getPage(number);
      const content = await page.getTextContent();
      const text = content.items.map((item) => (item.str || '') + (item.hasEOL ? '\n' : '')).join('').trim();
      pages.push(text.slice(0, remaining));
      remaining -= text.length + 2;
      page.cleanup();
    }
    return pages.filter(Boolean).join('\n\n');
  } finally {
    await task.destroy();
  }
};
