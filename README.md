# FlowDesk 个人工作台

FlowDesk 是离线优先的个人工作台，包含任务、日程、番茄钟、习惯、复盘和报告中心。当前版本为 v2.6.0。

## 开始使用

1. 下载仓库并双击 `flowdesk.html`。
2. 在「设置与数据」选择数据保存目录，或继续使用浏览器存储。
3. 在「报告中心」选择周期，生成周报、月报或年终总结。可上传 DOCX、Markdown 或 TXT 模板。

首次打开使用空白工作台。设置页提供虚构的演示数据。详见[使用说明](使用说明.txt)和[设计文档](个人工作平台.md)。

## 可选 PocketBase 本机服务

从 [PocketBase Releases](https://github.com/pocketbase/pocketbase/releases) 下载适合当前系统的可执行文件，放入 `flowdesk-server`。Windows 使用 `启动.bat`，macOS 和 Linux 使用 `启动.sh`。默认访问 `http://127.0.0.1:8090`。

数据库、浏览器缓存和个人备份保存在本机。仓库只包含页面、启动脚本、数据库结构迁移和文档。内置的 PocketBase 集合面向本机使用。
