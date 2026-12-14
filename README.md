# FlowDesk 个人工作台

**[下载 FlowDesk v2.7.2（Windows x64 安装包）](https://github.com/bjm2291/FlowDesk/releases/download/v2.7.2/FlowDesk-v2.7.2-x64-setup.exe)** · **[在线体验](https://bjm2291.github.io/FlowDesk/)** · **[下载 v2.7.2（本地 Web 版 ZIP）](https://github.com/bjm2291/FlowDesk/archive/refs/tags/v2.7.2.zip)**

FlowDesk 是离线优先的个人工作台，包含任务、日程、番茄钟、习惯、复盘和报告中心。v2.7.2 提供 Windows 独立窗口，支持文档解析、本地或云端大模型，以及用模板生成周报、月报和年终总结。

## 安装 Windows 桌面版

1. 在 Windows 10 或 11（64 位）下载并双击 [FlowDesk-v2.7.2-x64-setup.exe](https://github.com/bjm2291/FlowDesk/releases/download/v2.7.2/FlowDesk-v2.7.2-x64-setup.exe)，按提示安装。安装包未签名，Windows 可能显示「未知发布者」。
2. 安装完成时打开 FlowDesk，之后可从开始菜单启动。工作台会在独立窗口打开，无需打开浏览器或启动 PocketBase。
3. 首次启动是空白工作台。如果电脑缺少 WebView2，安装器会引导联网安装该运行时。工作台的本地功能可离线使用，模型功能需要能访问配置的模型服务。

## Windows 桌面版选择数据保存目录

默认保存到 `%LOCALAPPDATA%\io.flowdesk.workbench\workspace\flowdesk-data.json`。

1. 打开左侧「设置与数据」，找到「数据保存位置」。
2. 点击「选择保存目录」，在 Windows 对话框选择任意可写文件夹，例如其他磁盘上的 FlowDesk 数据文件夹。
3. 选择空目录后，FlowDesk 会创建 `flowdesk-data.json`，之后自动保存。目录里已有同名工作台文件时，应用会先询问是否读取。「使用默认目录」可切回默认位置。

从浏览器版迁移时，先在原工作台导出 JSON 备份，再在桌面版使用「设置与数据 → 导入 JSON 恢复」。可在「设置与数据 → 大模型」填写接口地址、模型 ID 和 API Key。API Key 仅在当前会话使用，不写入工作台数据或备份。

## 打开本地 Web 版

1. 下载 [v2.7.2 源码 ZIP](https://github.com/bjm2291/FlowDesk/archive/refs/tags/v2.7.2.zip)，把整个压缩包解压到一个文件夹。
2. 用 Edge 或 Chrome 打开解压后的 `flowdesk.html`，并将 `vendor` 文件夹留在网页旁边。PDF 文字提取所需的组件已随 ZIP 提供，可以离线运行。

GitHub Pages 在线体验使用虚构数据，供试用。导入自己的有道文件夹请使用桌面版或本地 Web 版。[旧版 v2.6.0 浏览器离线 ZIP](https://github.com/bjm2291/FlowDesk/releases/download/v2.6.0/FlowDesk-v2.6.0.zip)

### 浏览器版选择数据保存目录

默认使用当前浏览器的存储。若希望把数据保存在指定文件夹，请用 Edge 或 Chrome 打开解压后的 `flowdesk.html`。

1. 点击左侧「设置与数据」，找到「数据保存位置」。
2. 点击「选择保存目录」，选中任意可写文件夹并确认浏览器的访问授权。
3. 选择空目录后，工作台会在里面创建 `flowdesk-data.json`，后续修改会自动保存。若选中的目录已有同名文件，工作台会先询问是否读取。

浏览器提示需要授权时，可回到「数据保存位置」点击「重新授权／重试」。详见[使用说明](使用说明.txt)和[设计文档](个人工作平台.md)。

## 有道云笔记导入与导出

| 操作 | Windows 桌面版 | 本地 Web 版 |
| --- | --- | --- |
| 导入有道文件夹 | 打开「设置与数据 → 有道云笔记导入与导出」，点击「选择有道导出文件夹」。在 Windows 对话框中选中整个导出目录，预览后点击「确认导入」。 | 在解压后的网页打开同一入口，点击「选择有道导出文件夹」，允许浏览器读取选中的目录，预览后点击「确认导入」。 |
| 导出单份原件 | 在「收集箱与笔记」找到笔记，点击「保存原件」，在 Windows「另存为」对话框选择位置。 | 在同一位置点「保存原件」，文件通过浏览器下载。 |
| 批量导出原件 | 在「收集箱与笔记」或「设置与数据」点击「导出原件 ZIP」，在保存对话框选择位置。 | 点击同一按钮，浏览器会下载 ZIP。ZIP 内保留原件的相对目录层级。 |

也可以选择 ZIP，或单选 PDF、MINDMAP 等文件。PDF 会提取可读取的文字，MINDMAP 会转成可编辑大纲。文字提取不到时，仍可导入 PDF 原件。需要在不同工作台之间迁移时，使用「导出 JSON 备份」和「导入 JSON 恢复」，可同时保留笔记正文、原件和工作台其他数据。

## 连接自建模型

以下说明适用于 main 分支的 v2.7.3。Web 版可下载 [main 源码 ZIP](https://github.com/bjm2291/FlowDesk/archive/refs/heads/main.zip) 后完整解压。Windows 桌面版可按[构建说明](个人工作平台.md#桌面版构建)从源码打包。

1. 打开「设置与数据 → 大模型 → 模型配置」，输入完整的 /v1/chat/completions 地址或 /v1 基础地址，再填服务端提供的模型 ID 和 API Key。
2. 自建的非回环 HTTP 接口需要鉴权时，勾选「允许向此地址通过 HTTP 发送 API Key」。这个选项只对本次会话和当前地址生效。HTTP 会明文传输 Key 和请求内容。
3. 点击「测试连接」，成功后点击「保存设置」。浏览器直连需要服务端允许跨域。若浏览器拦截了 HTTP 或跨域请求，可用桌面版，或用本仓库的启动脚本启动本机 PocketBase 后，从本机页面连接。填写模型实际处理请求的最终 API 地址。

## 演示截图

### 工作台首页

![浅色工作台首页，显示月历、日程时间轴、番茄钟和今日任务](docs/screenshots/dashboard.png)

### 整站换肤

![深色青绿主题应用到侧边栏、顶栏和工作区，右上角显示外观设置](docs/screenshots/dark-theme.png)

### 报告中心

![用虚构任务和日程生成的周报预览，左侧显示周期和模板选项](docs/screenshots/reports.png)

## 可选 PocketBase 本机服务

从 [PocketBase Releases](https://github.com/pocketbase/pocketbase/releases) 下载适合当前系统的可执行文件，放入 `flowdesk-server`。Windows 使用 `启动.bat`，macOS 和 Linux 使用 `启动.sh`。默认访问 `http://127.0.0.1:8090`。

仓库包含源码、数据库结构迁移和文档。PocketBase 数据库和个人备份由各自的本机环境保存。内置的 PocketBase 集合面向本机使用。已有本机服务可用新版文件重启，应用支持笔记原件的新容量迁移。
