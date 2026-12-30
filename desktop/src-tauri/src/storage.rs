use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tempfile::NamedTempFile;

const WORKSPACE_FILE: &str = "flowdesk-data.json";
const MAX_WORKSPACE: u64 = 32 * 1024 * 1024;

struct Folders {
    by_id: HashMap<String, PathBuf>,
    next: u64,
}

pub struct DesktopStorage {
    data_dir: PathBuf,
    folders: Mutex<Folders>,
    writes: Mutex<()>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    id: String,
    name: String,
    path: String,
    is_default: bool,
}

#[derive(Serialize)]
pub struct Link {
    folder: Folder,
    base: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct SavedLink {
    directory: PathBuf,
    base: Option<String>,
}

impl DesktopStorage {
    pub fn new(data_dir: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&data_dir)?;
        let data_dir = data_dir.canonicalize()?;
        Ok(Self {
            data_dir,
            folders: Mutex::new(Folders {
                by_id: HashMap::new(),
                next: 0,
            }),
            writes: Mutex::new(()),
        })
    }

    fn default_path(&self) -> PathBuf {
        self.data_dir.join("workspace")
    }

    fn link_path(&self) -> PathBuf {
        self.data_dir.join("workspace-location.json")
    }

    fn folder(&self, path: PathBuf) -> Result<Folder, String> {
        let is_default = path == self.default_path();
        let mut folders = self.folders.lock().map_err(|_| storage_error())?;
        let id = if let Some((id, _)) = folders.by_id.iter().find(|(_, saved)| **saved == path) {
            id.clone()
        } else {
            folders.next += 1;
            let id = folders.next.to_string();
            folders.by_id.insert(id.clone(), path.clone());
            id
        };
        let shown_path = path.to_string_lossy();
        let display = if let Some(rest) = shown_path.strip_prefix(r"\\?\UNC\") {
            format!("\\\\{rest}")
        } else {
            shown_path.strip_prefix(r"\\?\").unwrap_or(&shown_path).to_owned()
        };
        Ok(Folder {
            id,
            name: path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned(),
            path: display,
            is_default,
        })
    }

    fn authorized_directory(&self, id: &str) -> Result<PathBuf, String> {
        self.folders
            .lock()
            .map_err(|_| storage_error())?
            .by_id
            .get(id)
            .cloned()
            .ok_or_else(|| "请重新选择保存目录".to_owned())
    }
}

fn storage_error() -> String {
    "无法访问桌面存储".to_owned()
}

fn signature(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read_regular(path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !metadata.file_type().is_file() || metadata.len() > limit {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid storage file"));
    }
    let mut data = Vec::new();
    File::open(path)?.take(limit + 1).read_to_end(&mut data)?;
    if data.len() as u64 > limit {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "storage file too large"));
    }
    Ok(Some(data))
}

fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut file = NamedTempFile::new_in(parent)?;
    file.write_all(data)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[tauri::command]
pub fn desktop_get_link(state: State<'_, DesktopStorage>) -> Result<Link, String> {
    let saved = read_regular(&state.link_path(), 32 * 1024).map_err(|_| storage_error())?;
    if let Some(raw) = saved {
        let link: SavedLink = serde_json::from_slice(&raw).map_err(|_| storage_error())?;
        return Ok(Link {
            folder: state.folder(link.directory)?,
            base: link.base,
        });
    }
    Ok(Link { folder: desktop_default_folder(state)?, base: None })
}

#[tauri::command]
pub fn desktop_default_folder(state: State<'_, DesktopStorage>) -> Result<Folder, String> {
    let folder = state.default_path();
    fs::create_dir_all(&folder).map_err(|_| storage_error())?;
    state.folder(folder)
}

#[tauri::command]
pub async fn desktop_pick_folder(app: AppHandle, state: State<'_, DesktopStorage>) -> Result<Option<Folder>, String> {
    let default = state.default_path();
    let selection = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("选择 FlowDesk 数据保存目录")
            .set_directory(default)
            .blocking_pick_folder()
    })
    .await
    .map_err(|_| "无法打开文件夹选择器".to_owned())?;
    selection
        .map(|path| {
            let directory = path.into_path().map_err(|_| "请选择本机可访问的文件夹".to_owned())?;
            state.folder(directory.canonicalize().map_err(|_| storage_error())?)
        })
        .transpose()
}

#[tauri::command]
pub fn desktop_set_link(state: State<'_, DesktopStorage>, id: String, base: Option<String>) -> Result<(), String> {
    if let Some(value) = &base {
        if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("数据文件校验值不正确".to_owned());
        }
    }
    let directory = state.authorized_directory(&id)?;
    let data = serde_json::to_vec(&SavedLink { directory, base }).map_err(|_| storage_error())?;
    let _guard = state.writes.lock().map_err(|_| storage_error())?;
    write_atomic(&state.link_path(), &data).map_err(|_| "无法保存目录设置".to_owned())
}

#[tauri::command]
pub async fn desktop_read_workspace(state: State<'_, DesktopStorage>, id: String) -> Result<Option<String>, String> {
    let path = state.authorized_directory(&id)?.join(WORKSPACE_FILE);
    tauri::async_runtime::spawn_blocking(move || {
        if !path.parent().is_some_and(Path::is_dir) {
            return Err("保存目录不可用，请检查磁盘或重新选择目录".to_owned());
        }
        read_regular(&path, MAX_WORKSPACE)
            .map_err(|_| "无法读取工作台数据文件".to_owned())?
            .map(|raw| String::from_utf8(raw).map_err(|_| "工作台数据文件需要 UTF-8 编码".to_owned()))
            .transpose()
    })
    .await
    .map_err(|_| storage_error())?
}

#[tauri::command]
pub fn desktop_signature(raw: String) -> String {
    signature(raw.as_bytes())
}

#[tauri::command]
pub async fn desktop_write_workspace(
    app: AppHandle,
    state: State<'_, DesktopStorage>,
    id: String,
    raw: String,
    expected: Option<String>,
) -> Result<(), String> {
    let path = state.authorized_directory(&id)?.join(WORKSPACE_FILE);
    tauri::async_runtime::spawn_blocking(move || {
        if raw.len() as u64 > MAX_WORKSPACE {
            return Err("数据文件超过 32 MB，请先导出备份".to_owned());
        }
        let state = app.state::<DesktopStorage>();
        let _guard = state.writes.lock().map_err(|_| storage_error())?;
        let current = read_regular(&path, MAX_WORKSPACE).map_err(|_| storage_error())?;
        let actual = current.as_deref().map(signature);
        if actual != expected {
            return Err("workspace_conflict".to_owned());
        }
        write_atomic(&path, raw.as_bytes()).map_err(|_| "无法写入工作台数据文件".to_owned())
    })
    .await
    .map_err(|_| storage_error())?
}

#[tauri::command]
pub async fn desktop_export_file(app: AppHandle, name: String, contents: String) -> Result<bool, String> {
    let extension = Path::new(&name).extension().and_then(|value| value.to_str()).unwrap_or("").to_ascii_lowercase();
    if name.is_empty() || name.encode_utf16().count() > 255 || name.contains(['/', '\\', ':', '\0']) ||
        !["json", "md", "txt", "docx", "pdf", "mindmap", "zip", "csv", "svg", "png"].contains(&extension.as_str()) || contents.len() > (MAX_WORKSPACE * 2) as usize {
        return Err("导出文件超出支持范围".to_owned());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let bytes = STANDARD.decode(contents).map_err(|_| "无法读取待导出的文件".to_owned())?;
        if bytes.len() as u64 > MAX_WORKSPACE {
            return Err("导出文件超过 32 MB".to_owned());
        }
        let target = app
            .dialog()
            .file()
            .set_title("保存 FlowDesk 文件")
            .set_file_name(name)
            .add_filter("FlowDesk 文件", &[extension.as_str()])
            .blocking_save_file();
        if let Some(path) = target {
            let path = path.into_path().map_err(|_| "请选择有效的保存位置".to_owned())?;
            write_atomic(&path, &bytes).map_err(|_| "无法保存导出文件".to_owned())?;
            return Ok(true);
        }
        Ok(false)
    })
    .await
    .map_err(|_| storage_error())?
}
