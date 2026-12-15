const { copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } = require('node:fs');
const { resolve } = require('node:path');
const { version } = require('../package.json');

const desktop = resolve(__dirname, '..');
const source = readFileSync(resolve(desktop, '..', 'flowdesk.html'), 'utf8');
const demo = readFileSync(resolve(desktop, 'scripts', 'fictional-demo.js'), 'utf8').trim();
const start = source.indexOf('function buildSeed(){');
const end = source.indexOf('/* 4. 存储层 */', start);
const htmlTag = '<html lang="zh-CN" data-theme="light">';
if (start < 0 || end <= start || !source.includes(htmlTag) || !source.includes(`v${version}`)) {
  throw new Error(`找不到 FlowDesk v${version} 的桌面入口或演示数据定义`);
}

const page = (source.slice(0, start) + demo + '\n\n' + source.slice(end))
  .replace(htmlTag, '<html lang="zh-CN" data-theme="light" data-desktop="tauri">');
const privatePatterns = [
  /[a-z]:[\\/]users[\\/]/i,
  /[\w.+%-]+@[a-z0-9.-]+\.[a-z]{2,}/i,
  /(?:github_pat_|gh[pousr]_|sk-)[a-z0-9_-]{20,}/i,
  /-----BEGIN [A-Z ]*PRIVATE KEY-----/,
  /V100|Qwen|Tailscale|专利/,
];
if (privatePatterns.some((pattern) => pattern.test(page))) {
  throw new Error('桌面发布页面包含本机信息或未替换的演示内容');
}

const dist = resolve(desktop, 'dist');
mkdirSync(dist, { recursive: true });
if (readdirSync(dist).some((file) => !['index.html', 'vendor'].includes(file))) {
  throw new Error('桌面前端发布目录包含不在清单中的文件');
}
const vendorOutput = resolve(dist, 'vendor');
const vendorFiles = ['pdf-text.js', 'PDFJS-LICENSE.txt'];
mkdirSync(vendorOutput, { recursive: true });
if (readdirSync(vendorOutput).some((file) => !vendorFiles.includes(file))) {
  throw new Error('桌面前端的 PDF 资源目录包含不在清单中的文件');
}
for (const file of vendorFiles) {
  copyFileSync(resolve(desktop, '..', 'vendor', file), resolve(vendorOutput, file));
}
writeFileSync(resolve(dist, 'index.html'), page, 'utf8');
