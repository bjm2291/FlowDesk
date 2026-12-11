# FlowDesk 个人工作台

**[下载 FlowDesk v2.7.1（Windows x64 安装包）](https://github.com/bjm2291/FlowDesk/releases/download/v2.7.1/FlowDesk-v2.7.1-x64-setup.exe)** · **[在线体验](https://bjm2291.github.io/FlowDesk/)** · **[下载 v2.6.0（浏览器离线 ZIP）](https://github.com/bjm2291/FlowDesk/releases/download/v2.6.0/FlowDesk-v2.6.0.zip)**

FlowDesk 是离线优先的个人工作台，包含任务、日程、番茄钟、习惯、复盘和报告中心。v2.7.1 提供 Windows 独立窗口，支持文档解析、本地或云端大模型，以及用模板生成周报、月报和年终总结。

## 安装 Windows 桌面版

1. 在 Windows 10 或 11（64 位）下载并双击 [FlowDesk-v2.7.1-x64-setup.exe](https://github.com/bjm2291/FlowDesk/releases/download/v2.7.1/FlowDesk-v2.7.1-x64-setup.exe)，按提示安装。安装包未签名，Windows 可能显示「未知发布者」。
2. 安装完成时打开 FlowDesk，之后可从开始菜单启动。工作台会在独立窗口打开，无需打开浏览器或启动 PocketBase。
3. 首次启动是空白工作台。如果电脑缺少 WebView2，安装器会引导联网安装该运行时。工作台的本地功能可离线使用，模型功能需要能访问配置的模型服务。

## Windows 桌面版选择数据保存目录

默认保存到 `%LOCALAPPDATA%\io.flowdesk.workbench\workspace\flowdesk-data.json`。

1. 打开左侧「设置与数据」，找到「数据保存位置」。
2. 点击「选择保存目录」，在 Windows 对话框选择任意可写文件夹，例如其他磁盘上的 FlowDesk 数据文件夹。
3. 选择空目录后，FlowDesk 会创建 `flowdesk-data.json`，之后自动保存。目录里已有同名工作台文件时，应用会先询问是否读取。「使用默认目录」可切回默认位置。

从浏览器版迁移时，先在原工作台导出 JSON 备份，再在桌面版使用「设置与数据 → 导入 JSON 恢复」。可在「设置与数据 → 大模型」填写接口地址、模型 ID 和 API Key。API Key 仅在当前会话使用，不写入工作台数据或备份。

## 在线演示与浏览器离线版

在线演示使用虚构示例，试用修改保留在当前标签页。浏览器 ZIP 下载链接对应 v2.6.0。

### 解压后离线打开

1. 下载上方的 ZIP，将整个压缩包解压到任意文件夹。
2. 双击解压后的 `flowdesk.html`，页面会在浏览器中打开。断网时也可以这样启动。

首次打开是空白工作台。可在「设置与数据」载入演示数据，或在「报告中心」生成周报、月报和年终总结。

### 浏览器版选择数据保存目录

默认使用当前浏览器的存储。若希望把数据保存在指定文件夹，请用 Edge 或 Chrome 打开解压后的 `flowdesk.html`。

1. 点击左侧「设置与数据」，找到「数据保存位置」。
2. 点击「选择保存目录」，选中任意可写文件夹并确认浏览器的访问授权。
3. 选择空目录后，工作台会在里面创建 `flowdesk-data.json`，后续修改会自动保存。若选中的目录已有同名文件，工作台会先询问是否读取。

浏览器提示需要授权时，可回到「数据保存位置」点击「重新授权／重试」。详见[使用说明](使用说明.txt)和[设计文档](个人工作平台.md)。

## 演示截图

### 工作台首页

![浅色工作台首页，显示月历、日程时间轴、番茄钟和今日任务](docs/screenshots/dashboard.png)

### 整站换肤

![深色青绿主题应用到侧边栏、顶栏和工作区，右上角显示外观设置](docs/screenshots/dark-theme.png)

### 报告中心

![用虚构任务和日程生成的周报预览，左侧显示周期和模板选项](docs/screenshots/reports.png)

## 可选 PocketBase 本机服务

从 [PocketBase Releases](https://github.com/pocketbase/pocketbase/releases) 下载适合当前系统的可执行文件，放入 `flowdesk-server`。Windows 使用 `启动.bat`，macOS 和 Linux 使用 `启动.sh`。默认访问 `http://127.0.0.1:8090`。

仓库包含源码、数据库结构迁移和文档。PocketBase 数据库和个人备份由各自的本机环境保存。内置的 PocketBase 集合面向本机使用。
